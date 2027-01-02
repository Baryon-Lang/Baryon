//! `baryon build`: hands the compiled module to `clang`, which optimizes it, compiles it and links
//! it with the runtime into an executable (decisions 0020 and 0021).
//!
//! The runtime is the static library `libruntime.a`, found next to the `baryon` executable, where
//! `cargo build` puts both. The module is written to a scratch directory and removed after.
//!
//! The backend emits opaque pointers, which `clang` accepts from version 15 (decision 0020), so
//! [`find_clang`] looks for a `clang` that new: `clang` itself, then the versioned names Linux
//! distributions install side by side, such as `clang-15` on Ubuntu 22.04, whose plain `clang`
//! is 14.

use llvm_backend::without_masks;
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};
use std::{env, fs};

/// How long the two `clang` stages of [`link`] took, for `--timings`.
pub(crate) struct Linked {
    /// Optimizing the module and writing machine code into an object file.
    pub(crate) machine_code: Duration,
    /// Linking the object file with the runtime, and on macOS running `dsymutil`.
    pub(crate) link: Duration,
}

/// The machine code of each module compiled so far, by the module's text, which `baryon watch`
/// keeps between rebuilds so a module an edit did not change skips `clang` (roadmap 2.2.2).
///
/// Only the modules of the latest build are kept: about 2 MB of object code and 24 MB of text
/// for the 4,706-line program of roadmap 2.0, held in memory so nothing is left on disk when
/// the watch is stopped. A cache serves builds of one profile only, since the text does not
/// say how `clang` optimized it.
#[derive(Default)]
pub(crate) struct Objects {
    /// Each module's object file, by the module's text.
    built: HashMap<String, Vec<u8>>,
    /// How many modules the latest build had `clang` compile.
    compiled: usize,
    /// The `clang` the first build found, and the flag that links with `lld` where there is
    /// one: asked once per watch rather than at every rebuild, since each question starts a
    /// `clang`, about 25 ms.
    tools: Option<(Clang, Option<&'static str>)>,
}

impl Objects {
    /// How many modules the latest build had `clang` compile, and how many it had.
    pub(crate) fn compiled(&self) -> (usize, usize) {
        (self.compiled, self.built.len())
    }
}

/// The system libraries the runtime, a Rust static library, needs, as
/// `rustc --print native-static-libs` lists them for each system.
const SYSTEM_LIBRARIES: &[&str] = if cfg!(target_os = "macos") {
    &["-lSystem", "-lc", "-lm"]
} else {
    &[
        "-lgcc_s",
        "-lutil",
        "-lrt",
        "-lpthread",
        "-lm",
        "-ldl",
        "-lc",
    ]
};

/// The linker flag that drops every function and constant nothing reaches. The runtime is a
/// Rust static library with the whole standard library inside it, and most of it is never
/// called: dropping it takes a program that prints a number from 5.2 MB to 4.3 MB on Linux
/// (roadmap 1.12.4), and what is kept keeps its line tables.
const DROP_UNUSED: &str = if cfg!(target_os = "macos") {
    "-Wl,-dead_strip"
} else {
    "-Wl,--gc-sections"
};

/// What `clang` is asked for when it optimizes the module, beyond `-O2`.
///
/// `-force-ordered-reductions` lets the loop vectorizer vectorize a loop that sums floats, such
/// as `total += x[j] * w[j]`, while still adding the terms one at a time in index order, as
/// gfortran does. Without it LLVM leaves such a loop scalar, since reordering the additions would
/// change the result. Results are the same to the bit; the n-body benchmark kernel ran in 0.61 s
/// with it and 1.18 s without (roadmap 3.3). The option is LLVM's own, through `-mllvm`, and
/// every `clang` from 15, the oldest this driver accepts, knows it.
///
/// `-hints-allow-reordering=false` keeps that order in a loop the module asks to run eight
/// iterations to a step for its mathematical functions, such as `exp` or `atan2` (roadmap
/// 1.13.26). LLVM otherwise takes a loop's own width for leave to add its floats in any order,
/// which would change the result.
/// `clang` 15 knows this one too.
///
/// `-slp-threshold=3` packs neighbouring operations, such as the parts of a `Fixed` vector, into
/// one vector instruction only where LLVM expects to save more than three instructions by it. By
/// default it does so to save one, and its count leaves out that each value moved between vectors
/// is waited for: the three numbers of the Lorenz system's state went back and forth between a
/// pair and a single at every step, and `docs/examples/lorenz_rk4.byn` took 1.01 s for 40 million
/// steps where it takes 0.58 (roadmap 2.36). `special.jv` takes 0.80 times as long, and the other
/// programs of a release's speed check as long as before. Every `clang` from 15 knows it.
const OPTIMIZE: &[&str] = &[
    "-O2",
    "-mllvm",
    "-force-ordered-reductions=true",
    "-mllvm",
    "-hints-allow-reordering=false",
    "-mllvm",
    "-slp-threshold=3",
];

/// The option a module is compiled with again after `clang` failed on it: without the pass that
/// puts neighbouring operations of straight-line code into one instruction. LLVM has faults of its
/// own in and after that pass. Ubuntu's `clang` 15.0.7 reads memory it has freed on some of what
/// the pass makes of a sine and a cosine computed together, as in `LombScargle` (issue #2586,
/// roadmap 1.9.1446), and its 18.1.3 crashes on `erfa.ltpequ` packed by `-slp-threshold=3` (issue
/// #2944), so any program may meet one. Loops are still vectorized, and the results are the same
/// to the bit. `clang` ends with 1 for a crash as for a module it refuses, so either gets the
/// second try, and the first message is the one reported.
const WITHOUT_SLP: &str = "-fno-slp-vectorize";

/// Leaves out a pass of `clang` on x86-64 that follows each source variable through the registers
/// and the stack for a debugger (roadmap 2.80). Baryon names lines to `clang`, never variables, so
/// the pass writes nothing, but it reads each function several times to find that out: 3 to 4% of
/// the processor time of a large release build. The object files are the same to the byte
/// without it.
///
/// The option is LLVM's own and may go in any release, so only a `clang` in [`WITH_TRACES`] gets it.
const WITHOUT_TRACES: [&str; 2] = ["-mllvm", "-experimental-debug-variable-locations=false"];

/// The major versions of `clang` that were seen to take [`WITHOUT_TRACES`].
const WITH_TRACES: RangeInclusive<u32> = MINIMUM_CLANG..=20;

/// What `clang` is asked for in a debug build: no optimization, so the module becomes machine
/// code about five times sooner, and the program runs up to an order of magnitude slower
/// (decision 0048). A 4,706-line program's object file took 9.0 s at `-O2` and 1.8 s at `-O0`.
/// Results are the same to the bit: `-O0` never reorders arithmetic, and [`OPTIMIZE`] keeps
/// float sums in order.
///
/// `-fno-global-isel` keeps one instruction selector for every function. On an Arm CPU `-O0` has
/// two, and on macOS they pass a tuple's small values on the stack at different places, so a
/// function that the first cannot compile misreads its caller's (roadmap 1.9.2120).
const DEBUG: &[&str] = &["-O0", "-fno-global-isel"];

/// The C math library, linked before the runtime. LLVM calls `floor` and `trunc` for those
/// operations on CPUs without an instruction for them, and the runtime, a Rust static library,
/// carries portable versions under the same names. Naming the system library first makes the
/// linker take its versions, which pick the fastest instruction the CPU has: the Lennard-Jones
/// benchmark kernel ran in 6.1 s with them and 8.0 s with the runtime's (roadmap 3.3). Both are
/// exact, so results do not change.
const MATH_LIBRARY: &str = "-lm";

/// The libraries a program built with `--blas` is linked with, for `cblas_dgemm` and
/// `cblas_sgemm` (decision 0040): Accelerate, part of macOS, or `OpenBLAS` on Linux, which the
/// `libopenblas-dev` package installs on Debian and Ubuntu.
const BLAS_LIBRARIES: &[&str] = if cfg!(target_os = "macos") {
    &["-framework", "Accelerate"]
} else {
    &["-lopenblas"]
};

/// What a `--blas` build that cannot find `OpenBLAS` says, after the linker's own message.
const BLAS_MISSING: &str = "`--blas` links with OpenBLAS, which was not found: install it with \
     `sudo apt install libopenblas-dev` on Debian or Ubuntu, or `sudo dnf install openblas-devel` \
     on Fedora";

/// Compiles the LLVM modules `modules`, at `-O2` for a release build and `-O0` for a debug build
/// (`optimize`, decision 0048), and links them with the runtime into the executable `output`,
/// keeping the modules' line tables (`-g`) so debuggers and panic backtraces show `.byn` lines.
///
/// Each module is compiled to an object file in a scratch directory by a `clang` of its own,
/// all at once, so a program split into one module per core ([`Session::compile_parts`]) uses
/// every core (roadmap 2.6); then the objects are linked. On Linux the line tables are copied
/// into the executable. On macOS the linker leaves them in the object files and records where
/// they were, so `dsymutil` collects them into `output.dSYM` beside the executable before the
/// scratch directory, and the object files with it, is removed. `clang` runs `dsymutil` itself
/// only for source files it compiles, not for an LLVM module.
///
/// With `blas`, the program is linked with the system BLAS ([`BLAS_LIBRARIES`]); a Linux
/// machine without `OpenBLAS` gets an error saying how to install it.
///
/// `clang` is the one `search` found, or the one `kept` remembers.
///
/// With `kept`, a module whose text is there skips `clang`: its kept machine code is written
/// to the scratch directory instead. Afterwards `kept` holds the machine code of exactly this
/// build's modules.
///
/// Returns how long the object files and the link took ([`Linked`]); writing the modules to the
/// scratch directory counts toward the object files.
///
/// [`Session::compile_parts`]: driver::Session::compile_parts
pub(crate) fn link(
    modules: &[String],
    output: &Path,
    optimize: bool,
    blas: bool,
    kept: Option<&mut Objects>,
    search: Option<Search>,
) -> Result<Linked, String> {
    let runtime = runtime()?;
    let found = kept.as_ref().and_then(|kept| kept.tools.clone());
    let clang = match &found {
        Some((clang, _)) => clang.clone(),
        None => search.unwrap_or_else(Search::start).found()?,
    };
    let scratch = crate::scratch::create("build")?;
    let objects: Vec<PathBuf> = (0..modules.len())
        .map(|index| scratch.path().join(format!("module{index}.o")))
        .collect();
    let started = Instant::now();
    let mut compiled = started;
    let lld = match &found {
        Some(_) => Lld(None),
        None => Lld::look(&clang.name),
    };
    let mut lld_flag = found.and_then(|(_, linker)| linker);
    let result = compile_objects(
        &clang,
        scratch.path(),
        modules,
        &objects,
        optimize,
        kept.as_deref(),
    )
    .and_then(|count| {
        compiled = Instant::now();
        lld_flag = lld_flag.or_else(|| lld.flag());
        let mut command = Command::new(&clang.name);
        command
            .args(lld_flag)
            .arg("-g")
            .args(&objects)
            .arg(MATH_LIBRARY)
            .arg(&runtime)
            .args(if blas { BLAS_LIBRARIES } else { &[] })
            .args(SYSTEM_LIBRARIES)
            .arg(DROP_UNUSED)
            .arg("-o")
            .arg(output)
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let linking = command
            .spawn()
            .map_err(|error| format!("{}: {error}", clang.name))?;
        // The link only reads the object files, so the cache takes this build's machine code
        // while it runs: hashing every module's text again costs about 20 ms on the 4,706-line
        // program, which the link's 55 ms hides.
        let kept = kept.map_or(Ok(()), |kept| {
            kept.tools = Some((clang.clone(), lld_flag));
            keep(kept, modules, &objects, count)
        });
        let linked = linking
            .wait_with_output()
            .map_err(|error| format!("{}: {error}", clang.name))
            .and_then(|finished| {
                let missing = blas
                    && !finished.status.success()
                    && String::from_utf8_lossy(&finished.stderr).contains("openblas");
                if missing {
                    Err(format!(
                        "{}\n{BLAS_MISSING}",
                        String::from_utf8_lossy(&finished.stderr).trim_end()
                    ))
                } else {
                    clang_failure(&clang.name, &finished)
                }
            });
        linked.and(kept)
    })
    .and_then(|()| {
        if cfg!(target_os = "macos") {
            dsymutil(output)
        } else {
            Ok(())
        }
    });
    let linked = Instant::now();
    drop(scratch);
    result.map(|()| Linked {
        machine_code: compiled - started,
        link: linked - compiled,
    })
}

/// The search for `clang` ([`find_clang`]), on a thread of its own: starting one to ask for its
/// version takes about 13 ms, which pass while the package compiles (roadmap 2.42).
pub(crate) struct Search(std::thread::JoinHandle<Result<Clang, String>>);

impl Search {
    /// Starts looking.
    pub(crate) fn start() -> Self {
        Self(std::thread::spawn(find_clang))
    }

    /// Waits for the answer.
    ///
    /// # Errors
    ///
    /// Fails as [`find_clang`] does.
    fn found(self) -> Result<Clang, String> {
        self.0
            .join()
            .unwrap_or_else(|_| Err("the search for `clang` failed".to_owned()))
    }
}

/// The search for LLVM's linker, `lld`, which links on Linux in about half the time of the
/// system's default `ld`: the 4,706-line program of roadmap 2.0 linked in 57 ms instead of
/// 122 ms (roadmap 2.3). It is used when it is installed and never required, so a system with
/// only `clang` links as before. On macOS the system linker is already as fast, and is kept.
///
/// `clang --print-prog-name=ld.lld` prints the path of the `lld` that `clang -fuse-ld=lld` would
/// run, found beside `clang` or on the search path, or the bare name when there is none. The
/// question costs a `clang` start, about 20 ms, so it runs while the object files are compiled
/// and its answer is read only when the link starts.
struct Lld(Option<std::process::Child>);

impl Lld {
    /// Starts asking `clang` where `lld` is, on Linux; does nothing on macOS, or when the
    /// question cannot be started.
    fn look(clang: &str) -> Self {
        if cfg!(target_os = "macos") {
            return Self(None);
        }
        let child = Command::new(clang)
            .arg("--print-prog-name=ld.lld")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok();
        Self(child)
    }

    /// The flag that makes `clang` link with `lld` when the answer names one that exists, and
    /// none otherwise.
    fn flag(self) -> Option<&'static str> {
        let finished = self.0?.wait_with_output().ok()?;
        let answer = String::from_utf8_lossy(&finished.stdout);
        let path = Path::new(answer.trim());
        (finished.status.success() && path.is_absolute() && path.is_file())
            .then_some("-fuse-ld=lld")
    }
}

/// Writes each of `modules` into `scratch` and compiles it into the object file at the same
/// position in `objects`, one `clang` per module, all running at once, and waits for every one.
/// A module whose text `kept` holds gets its kept machine code written instead. Returns how
/// many modules `clang` compiled.
///
/// # Errors
///
/// Fails with a message when a module or object file cannot be written or read, a `clang`
/// cannot be started, or one fails; the first failure in module order is the one reported.
fn compile_objects(
    clang: &Clang,
    scratch: &Path,
    modules: &[String],
    objects: &[PathBuf],
    optimize: bool,
    kept: Option<&Objects>,
) -> Result<usize, String> {
    let Clang {
        name: clang,
        masks,
        traces,
    } = clang;
    let written = |path: &Path, bytes: &[u8]| {
        fs::write(path, bytes).map_err(|error| format!("{}: {error}", path.display()))
    };
    let mut running = Vec::new();
    for (index, (module, object)) in modules.iter().zip(objects).enumerate() {
        if let Some(bytes) = kept.and_then(|kept| kept.built.get(module)) {
            written(object, bytes)?;
            continue;
        }
        let source = scratch.join(format!("module{index}.ll"));
        if *masks {
            written(&source, module.as_bytes())?;
        } else {
            written(&source, without_masks(module).as_bytes())?;
        }
        let mut command = Command::new(clang);
        command
            .args(if optimize { OPTIMIZE } else { DEBUG })
            .args(WITHOUT_TRACES.iter().filter(|_| optimize && *traces))
            .args(["-g", "-Wno-override-module", "-fno-crash-diagnostics", "-c"])
            .arg(&source)
            .arg("-o")
            .arg(object)
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let child = command.spawn().map_err(|error| format!("{clang}: {error}"));
        running.push((command, child));
    }
    let count = running.len();
    // Every started `clang` is waited for, even after one fails, so none outlives the scratch
    // directory it writes into.
    let finished: Vec<Result<(), String>> = running
        .into_iter()
        .map(|(mut command, child)| {
            let finished = child?
                .wait_with_output()
                .map_err(|error| format!("{clang}: {error}"))?;
            if optimize && !finished.status.success() {
                let again = command.arg(WITHOUT_SLP).output();
                if again.is_ok_and(|again| again.status.success()) {
                    return Ok(());
                }
            }
            clang_failure(clang, &finished)
        })
        .collect();
    finished.into_iter().collect::<Result<(), String>>()?;
    Ok(count)
}

/// Makes `kept` hold the machine code of exactly `modules`, whose object files are at the same
/// positions in `objects`, `compiled` of which `clang` compiled this build: a module `kept`
/// already held keeps its bytes, and the others are read from their object files.
///
/// # Errors
///
/// Fails with a message when an object file cannot be read.
fn keep(
    kept: &mut Objects,
    modules: &[String],
    objects: &[PathBuf],
    compiled: usize,
) -> Result<(), String> {
    let mut built = HashMap::with_capacity(modules.len());
    for (module, object) in modules.iter().zip(objects) {
        let bytes = match kept.built.remove(module) {
            Some(bytes) => bytes,
            None => fs::read(object).map_err(|error| format!("{}: {error}", object.display()))?,
        };
        built.insert(module.clone(), bytes);
    }
    kept.built = built;
    kept.compiled = compiled;
    Ok(())
}

/// The oldest `clang` major version that accepts the LLVM text the backend emits: opaque
/// pointers became the default in LLVM 15 (decision 0020).
pub(crate) const MINIMUM_CLANG: u32 = 15;

/// The oldest `clang` that runs a call shared by eight iterations of a loop only for those that
/// need it; an older one is given modules [`without_masks`] (roadmap 1.13.30).
const CLANG_WITH_MASKS: u32 = 17;

/// The newest versioned name, `clang-<n>`, that [`find_clang`] tries. Names past it are not
/// looked for; plain `clang` still finds any newer release.
pub(crate) const NEWEST_CLANG: u32 = 30;

/// How to install a new enough `clang`, the end of every message about a missing or old one.
const INSTALL_CLANG: &str = "Install it with `xcode-select --install` on macOS, or the `clang` \
     package on Linux; where that is older than 15, such as on Ubuntu 22.04, install `clang-15` \
     or newer";

/// A `clang` found on this machine.
#[derive(Clone)]
struct Clang {
    /// The name it is run by, such as `clang` or `clang-15`.
    name: String,
    /// Whether it is at least version [`CLANG_WITH_MASKS`].
    masks: bool,
    /// Whether it takes [`WITHOUT_TRACES`] and would run that pass.
    traces: bool,
}

/// The `clang` to compile and link with: the first of `clang`, then `clang-30` down to
/// `clang-15`, whose version is [`MINIMUM_CLANG`] or newer.
///
/// Each name tried runs `<name> --version` once, a few milliseconds; a name that is not
/// installed costs only the failed start. A `clang` whose version cannot be read is taken as
/// new enough, so an unusual build is tried rather than refused.
///
/// # Errors
///
/// Fails with a message saying how to install `clang` when none is found, and naming the
/// version found when every `clang` installed is older than 15.
fn find_clang() -> Result<Clang, String> {
    let names = std::iter::once("clang".to_owned()).chain(
        (MINIMUM_CLANG..=NEWEST_CLANG)
            .rev()
            .map(|major| format!("clang-{major}")),
    );
    let mut too_old = None;
    for name in names {
        let Ok(finished) = Command::new(&name).arg("--version").output() else {
            continue;
        };
        match major_version(&String::from_utf8_lossy(&finished.stdout)) {
            Some(major) if major < MINIMUM_CLANG => {
                too_old.get_or_insert((name, major));
            }
            major => {
                let masks = major.is_none_or(|major| major >= CLANG_WITH_MASKS);
                let traces = cfg!(target_arch = "x86_64")
                    && major.is_some_and(|major| WITH_TRACES.contains(&major));
                return Ok(Clang {
                    name,
                    masks,
                    traces,
                });
            }
        }
    }
    Err(match too_old {
        Some((name, major)) => format!(
            "`{name}` is version {major}, and `baryon build` needs clang {MINIMUM_CLANG} or \
             newer. {INSTALL_CLANG}"
        ),
        None => format!(
            "`clang` was not found; `baryon build` uses it to compile and link. {INSTALL_CLANG}"
        ),
    })
}

/// The major version in the first line `clang --version` prints, such as 18 from
/// `Ubuntu clang version 18.1.3 (1ubuntu1)` or 15 from `Apple clang version 15.0.0`, or `None`
/// when the line has no `clang version` followed by a number.
///
/// Apple numbers its `clang` releases its own way, but from Apple clang 15 on they accept opaque
/// pointers as LLVM 15 does, so the same minimum applies.
fn major_version(version: &str) -> Option<u32> {
    let first_line = version.lines().next()?;
    let (_, rest) = first_line.split_once("clang version ")?;
    rest.split(|character: char| !character.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

/// Nothing when the `clang` named `clang` that ended with `finished` succeeded, and otherwise
/// the message saying it failed, with what it printed to standard error.
fn clang_failure(clang: &str, finished: &Output) -> Result<(), String> {
    if finished.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{clang} could not compile the program, which is a bug in baryon:\n{}",
            String::from_utf8_lossy(&finished.stderr)
        ))
    }
}

/// Collects the line tables of the executable `output` into `output.dSYM`, on macOS.
fn dsymutil(output: &Path) -> Result<(), String> {
    match Command::new("dsymutil").arg(output).output() {
        Ok(finished) if finished.status.success() => Ok(()),
        Ok(finished) => Err(format!(
            "dsymutil could not collect the debug information, which is a bug in baryon:\n{}",
            String::from_utf8_lossy(&finished.stderr)
        )),
        Err(error) => Err(format!(
            "dsymutil: {error}; it comes with the command line tools, `xcode-select --install`"
        )),
    }
}

/// The runtime archive next to the running `baryon`.
fn runtime() -> Result<PathBuf, String> {
    let executable = env::current_exe().map_err(|error| format!("baryon: {error}"))?;
    let archive = executable.with_file_name("libruntime.a");
    if !archive.is_file() {
        return Err(missing_runtime(&archive));
    }
    Ok(archive)
}

/// What to do when the runtime `archive` is missing, for a download and for a source build.
fn missing_runtime(archive: &Path) -> String {
    format!(
        "the runtime library `{}` is missing; it must sit beside `baryon`. From a download, \
         unpack the whole archive and keep its files together; from a source build, run \
         `cargo build --package runtime`",
        archive.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    #[test]
    fn major_versions_are_read_from_each_vendor() {
        let ubuntu = "Ubuntu clang version 18.1.3 (1ubuntu1)\nTarget: x86_64-pc-linux-gnu\n";
        assert_eq!(major_version(ubuntu), Some(18));
        assert_eq!(
            major_version("Ubuntu clang version 14.0.0-1ubuntu1.1\n"),
            Some(14)
        );
        let apple = "Apple clang version 15.0.0 (clang-1500.3.9.4)\nTarget: arm64-apple-darwin23\n";
        assert_eq!(major_version(apple), Some(15));
        assert_eq!(major_version("Homebrew clang version 19.1.7\n"), Some(19));
        assert_eq!(major_version("clang version 21.0.0git\n"), Some(21));
    }

    #[test]
    fn unreadable_versions_are_none() {
        assert_eq!(major_version(""), None);
        assert_eq!(major_version("gcc (Ubuntu 13.2.0) 13.2.0\n"), None);
    }

    /// The object file of `module`, compiled by `clang` with `options`.
    fn object(module: &str, options: &[&str]) -> Vec<u8> {
        let mut clang = Command::new(find_clang().unwrap().name)
            .args(OPTIMIZE)
            .args(options)
            .args([
                "-g",
                "-Wno-override-module",
                "-c",
                "-x",
                "ir",
                "-",
                "-o",
                "-",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = clang.stdin.take().unwrap();
        input.write_all(module.as_bytes()).unwrap();
        drop(input);
        let output = clang.wait_with_output().unwrap();
        assert!(output.status.success());
        output.stdout
    }

    /// Without the pass that follows variables for debuggers the machine code and the line tables
    /// are the same.
    #[test]
    fn leaving_out_the_traces_of_variables_changes_no_byte() {
        if !find_clang().unwrap().traces {
            return;
        }
        let example = include_str!("../../../docs/examples/lorenz_rk4.byn");
        let mut session = crate::Session::new();
        session.add_file("main.byn", example).unwrap();
        let module = session.compile(None, crate::Profile::Release).unwrap();
        let with = object(&module, &[]);
        assert!(!with.is_empty());
        assert_eq!(with, object(&module, &WITHOUT_TRACES));
    }

    /// The steps of a system of three numbers work on one number at a time: packing two of them
    /// into a vector saves an instruction here and there and makes each step wait for the moves.
    #[test]
    fn a_state_of_three_numbers_is_not_packed_in_pairs() {
        let example = include_str!("../../../docs/examples/lorenz_rk4.byn");
        let mut session = crate::Session::new();
        session.add_file("main.byn", example).unwrap();
        let module = session.compile(None, crate::Profile::Release).unwrap();
        let mut clang = Command::new(find_clang().unwrap().name)
            .args(OPTIMIZE)
            .args([
                "-Wno-override-module",
                "-S",
                "-emit-llvm",
                "-x",
                "ir",
                "-",
                "-o",
                "-",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        clang
            .stdin
            .take()
            .unwrap()
            .write_all(module.as_bytes())
            .unwrap();
        let output = clang.wait_with_output().unwrap();
        let code = String::from_utf8(output.stdout).unwrap();
        assert!(code.contains("fmul double"), "{code}");
        assert!(!code.contains("fmul <2 x double>"), "{code}");
    }
}
