//! `baryon`, the compiler's command line.
//!
//! ```text
//! baryon check <directory>
//! baryon build [--release [--remarks]] [--blas] [--timings] [-W error] <directory> <output>
//! baryon run [--release] [--blas] [--timings] [-W <filter>] <directory> [-- <argument>...]
//! baryon test [--release] [--blas] [--timings] [-W <filter>] [-k <text>] <directory>
//! baryon watch [--release] [--blas] [--run] <directory> <output>
//! baryon doc <directory> <output>
//! baryon lsp
//! baryon --version
//! baryon --help
//! ```
//!
//! `baryon --version` (or `-V`) prints `baryon` and the release, such as `baryon 0.2.0`, and
//! `baryon --help` (or `-h`, or `help`) prints every command and option ([`usage`]); both to
//! standard output, with exit status 0. Any other arguments print what is wrong and how to call
//! the command to standard error, with status 2.
//!
//! `baryon check` loads every `.byn` file under the directory as one package, checks it, and prints
//! each problem to standard error. Today checking means module naming, syntax, the constructs
//! the language supports, names that refer to nothing, and type errors; each new stage adds its
//! diagnostics here. The exit status is 0 when there are no errors, 1 when there are, and 2 when
//! the command itself is wrong or a file cannot be read.
//!
//! `baryon build` checks the package the same way, compiles it, and links the executable `output`
//! with `clang` and the runtime ([`link`]). Running it runs the package's one `main` function;
//! a failed check in it prints a panic with its location and exits with status 101. A package
//! that does not check, or uses what the compiler cannot build yet, gets its errors printed and
//! the exit status 1. The executable carries line tables, so `gdb` and `lldb` stop at and show
//! `.byn` lines. This is a prototype (roadmap 1.11.3); a generic function is compiled once per
//! type it is called at (roadmap 1.9.5).
//!
//! `build`, `run` and `test` make a debug build unless given `--release`, anywhere after the
//! command. A debug build compiles fast and runs unoptimized (`clang -O0`); a release build is
//! optimized (`clang -O2`) (decision 0048). Both carry line tables; in a debug build, integer
//! arithmetic that overflows panics, and in a release build it wraps around ([`Profile`],
//! decision 0030).
//!
//! `--blas`, also anywhere after `build`, `run`, `test` or `watch`, makes `@` of two `f32` or
//! `f64` matrices call the system BLAS, `OpenBLAS` on Linux and Accelerate on macOS, and links
//! the program with it (decision 0040). It is faster on large matrices, but the
//! products are added in BLAS's order, so the last bits can differ from a build without it.
//!
//! `--timings`, also anywhere after `build`, `run` or `test`, prints to standard error how long
//! each stage of the build took, once the executable is linked ([`Timings`]). It is how a
//! compile-speed change measures its gain (roadmap 2.0).
//!
//! `--remarks`, also anywhere after `build` and only with `--release`, prints to standard error how
//! each loop of the package's own files runs and why it does not run faster ([`optimized`],
//! roadmap 3.7).
//!
//! `-W error` after `build` makes every compiler warning, such as a call of a `@deprecated`
//! function, stop the build as an error does, with the warnings printed and the exit status 1.
//!
//! `-W <filter>`, after `run` or `test` and given as often as needed, adds a warnings filter
//! for the program's run, in the syntax of Python's `-W`, such as `-W error::RuntimeWarning`
//! (decision 0082). The filters go to the program in its `BARYON_WARNINGS` environment
//! variable, after any it already holds, so the last one given wins, as in Python.
//!
//! `baryon run` ([`run`]) builds the package the same way into a scratch directory, runs the
//! program with the terminal's standard input and output, and keeps a copy that the next run starts
//! at once if nothing has changed ([`kept`]). It exits with the program's own exit status: 0 when
//! it ran to its end, 101 when a check failed. A package that does not build exits as `baryon
//! build` does, with nothing run. Everything after the first `--` goes to the program as its
//! `sys.argv[1:]`, untouched, so `baryon run tool -- --release` gives the program `--release`
//! (roadmap 1.7.86).
//!
//! `baryon test` builds the package the same way, but as a test program ([`runner`]): it runs
//! every top-level function decorated `@test`, each in its own process so a failed check ends
//! only its own test, and reports each as `ok` or `FAILED`, with a failed test's output after
//! the list. The package needs no `main`. The exit status is 0 when every test passed, 1 when
//! one failed or the package does not build. This is a prototype (roadmap 1.11.6).
//!
//! `baryon watch` builds the package as `build` does, then keeps it loaded and rebuilds it each
//! time a file is saved, running it after each build with `--run` ([`watch`], decision 0050).
//! `salsa` reuses what the edit did not reach, so a rebuild skips parsing and checking the files
//! that did not change. It runs until stopped.
//!
//! `baryon doc` loads the package the same way and writes its documentation as Markdown into the
//! output directory, creating it if needed: one page per module, named after the module, such
//! as `physics.nbody.md`, and an `index.md` listing them. A package with syntax or module naming
//! errors gets no pages; its errors are printed and the exit status is 1.
//!
//! `baryon lsp` runs the language server, which an editor starts and talks to over standard input
//! and output ([`lsp`], decision 0019). It reports the same diagnostics as `baryon check`, as the
//! user types.

mod arguments;
mod kept;
mod link;
mod lsp;
mod optimized;
mod package;
mod run;
mod runner;
mod scratch;
mod timings;
mod usage;
mod users;
mod watch;

use arguments::{take_build_errors, take_filter, take_flag, take_program_arguments, take_warnings};
use diagnostics::{Diagnostic, Severity};
use driver::{Profile, Session};
use std::io::{self, Write as _};
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};
use std::{env, fs};
use timings::Timings;

/// The flag that makes `build`, `run` and `test` compile a release build.
const RELEASE: &str = "--release";

/// The flag that makes `build`, `run`, `test` and `watch` build `@` of matrices through the
/// system BLAS (decision 0040).
const BLAS: &str = "--blas";

/// The flag that makes `build`, `run` and `test` print how long each stage of the build took.
const TIMINGS: &str = "--timings";

/// The flag that makes `build` say how each loop of the program runs, and why.
const REMARKS: &str = "--remarks";

/// The flag that makes `watch` run the program after each build.
const RUN: &str = "--run";

fn main() -> ExitCode {
    let mut arguments: Vec<String> = env::args().skip(1).collect();
    // Before the options, so none is taken from what belongs to the program.
    let program_arguments = take_program_arguments(&mut arguments);
    let builds = arguments
        .first()
        .is_some_and(|command| ["build", "run", "test", "watch"].contains(&command.as_str()));
    let profile = if take_flag(&mut arguments, builds, RELEASE) {
        Profile::Release
    } else {
        Profile::Debug
    };
    let blas = take_flag(&mut arguments, builds, BLAS);
    let timings = take_flag(&mut arguments, builds, TIMINGS);
    let warnings_are_errors = take_build_errors(&mut arguments);
    let building = arguments.first().is_some_and(|command| command == "build");
    let remarks = take_flag(&mut arguments, building, REMARKS);
    let options = BuildOptions {
        profile,
        blas,
        timings,
        warnings_are_errors,
    };
    let warnings = take_warnings(&mut arguments);
    let filter = take_filter(&mut arguments);
    let watching = arguments.first().is_some_and(|command| command == "watch");
    let run_each = take_flag(&mut arguments, watching, RUN);
    let outcome = match arguments.as_slice() {
        [command, flag] if let Some(help) = usage::help_of(command, flag) => {
            println_to_stdout(&help)
        }
        [command, directory] if command == "check" => check(Path::new(directory)),
        [command, _, _] if command == "build" && remarks && profile == Profile::Debug => {
            Err(usage::remarks_need_release())
        }
        [command, directory, output] if command == "build" => {
            build(Path::new(directory), Path::new(output), options, remarks)
        }
        [command, directory] if command == "run" => {
            let given = (program_arguments.as_slice(), warnings.as_deref());
            run::run(Path::new(directory), options, given)
        }
        [command, directory, output] if command == "watch" && !timings => {
            watch::watch(Path::new(directory), Path::new(output), options, run_each)
        }
        [command, directory, output] if command == "doc" => {
            document(Path::new(directory), Path::new(output))
        }
        [command, directory] if command == "test" => test(
            Path::new(directory),
            options,
            filter.as_deref(),
            warnings.as_deref(),
        ),
        [flag] if flag == "--version" || flag == "-V" => {
            // A tester's bug report starts with this line.
            println_to_stdout(&format!("baryon {}", env!("CARGO_PKG_VERSION")))
        }
        [flag] if flag == "--help" || flag == "-h" || flag == "help" => {
            println_to_stdout(&usage::help())
        }
        [command] if command == "lsp" => lsp::serve(io::stdin().lock(), io::stdout().lock())
            .map(ExitCode::from)
            .map_err(|error| format!("lsp: {error}")),
        _ => Err(usage::wrong(&arguments)),
    };
    match outcome {
        Ok(code) => code,
        Err(message) => {
            // Nothing more can be reported if standard error itself fails.
            let _ = writeln!(io::stderr(), "baryon: {}", diagnostics::printable(&message));
            ExitCode::from(2)
        }
    }
}

/// Prints `line` to standard output, for `--version` and `--help`, and succeeds.
///
/// # Errors
///
/// Fails with a message when standard output cannot be written, such as a closed pipe.
fn println_to_stdout(line: &str) -> Result<ExitCode, String> {
    writeln!(io::stdout(), "{line}").map_err(|error| error.to_string())?;
    Ok(ExitCode::SUCCESS)
}

/// The text of a package's LLVM modules and the names of its tests, or its errors.
type Compiled = Result<(Vec<String>, Vec<String>), Vec<Diagnostic>>;

/// How a command that builds was asked to build: the flags `build`, `run`, `test` and `watch`
/// share.
#[derive(Clone, Copy)]
pub(crate) struct BuildOptions {
    /// Debug or release ([`Profile`]).
    pub(crate) profile: Profile,
    /// Whether `@` of matrices goes through the system BLAS, `--blas`.
    pub(crate) blas: bool,
    /// Whether to print how long each stage took, `--timings`.
    pub(crate) timings: bool,
    /// Whether a compiler warning stops the build as an error does, `-W error` on `build`.
    pub(crate) warnings_are_errors: bool,
}

/// Loads the package rooted at `root` into a new session, and returns it with the number of
/// files loaded and the number of lines in them.
///
/// # Errors
///
/// Fails with a message when a file cannot be read or is too large.
fn load(root: &Path) -> Result<(Session, usize, usize), String> {
    session(package::read_all(root)?)
}

/// A new session of `files`, each a name in the package and its text, with the number of files and
/// the number of lines in them.
///
/// # Errors
///
/// Fails with a message when a file is too large.
fn session(files: Vec<(String, String)>) -> Result<(Session, usize, usize), String> {
    let mut session = Session::new();
    let (count, mut lines) = (files.len(), 0);
    for (name, text) in files {
        lines += text.lines().count();
        session
            .add_file(name, text)
            .map_err(|error| error.to_string())?;
    }
    Ok((session, count, lines))
}

/// Runs `baryon check` on the package rooted at `root`.
///
/// # Errors
///
/// Fails with a message when a file cannot be read or is too large.
fn check(root: &Path) -> Result<ExitCode, String> {
    let (session, files, _) = load(root)?;
    let problems = session.check();
    let errors = problems
        .iter()
        .filter(|problem| problem.severity() == Severity::Error)
        .count();
    let mut stderr = io::stderr().lock();
    let report = problems
        .iter()
        .try_for_each(|problem| writeln!(stderr, "{}\n", diagnostics::render(problem, &session)))
        .and_then(|()| writeln!(stderr, "checked {files} file(s): {errors} error(s)"));
    report.map_err(|error| error.to_string())?;
    Ok(if errors == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Runs `baryon build` on the package rooted at `root`, writing the executable `output` built
/// for `profile`, and printing each stage's time when `timings` is set, and how each loop runs when
/// `remarks` is.
///
/// # Errors
///
/// Fails with a message when a file cannot be read, or when `clang` or the runtime archive is
/// missing or the link fails.
fn build(
    root: &Path,
    output: &Path,
    options: BuildOptions,
    remarks: bool,
) -> Result<ExitCode, String> {
    let profile = options.profile;
    let mut made = None;
    let files = match compile(root, output, options, |session, directory| {
        let modules = if remarks {
            let (modules, loops) = session.compile_with_remarks(directory, parts(profile))?;
            made = Some(optimized::read(&modules).map(|optimized| loops.remarks(&optimized)));
            modules
        } else {
            session.compile_parts(directory, profile, parts(profile))?
        };
        Ok((modules, Vec::new()))
    })? {
        Ok((files, _)) => files,
        Err(code) => return Ok(code),
    };
    let mut stderr = io::stderr().lock();
    if let Some(remarks) = made.transpose()? {
        remarks
            .iter()
            .try_for_each(|remark| {
                let text = remark.to_string();
                writeln!(stderr, "{}", diagnostics::printable(&text))
            })
            .map_err(|error| error.to_string())?;
    }
    writeln!(stderr, "built {} from {files} file(s)", output.display())
        .map_err(|error| error.to_string())?;
    Ok(ExitCode::SUCCESS)
}

/// Runs `baryon test` on the package rooted at `root`: builds its test program for `profile` into
/// a scratch directory, printing each stage's time when `timings` is set, and runs each test
/// ([`runner::run`]).
///
/// # Errors
///
/// Fails with a message when the package cannot be built for the reasons [`build`] gives, the
/// program cannot be started, or the report cannot be written.
fn test(
    root: &Path,
    options: BuildOptions,
    filter: Option<&str>,
    warnings: Option<&str>,
) -> Result<ExitCode, String> {
    let profile = options.profile;
    let scratch = scratch::create("test")?;
    let program = scratch.path().join("tests");
    let built = compile(root, &program, options, |session, directory| {
        session.compile_tests_parts(directory, profile, parts(profile))
    });
    built.and_then(|built| match built {
        Ok((_, tests)) => {
            let out = &mut io::stdout().lock();
            runner::run(&program, &tests, (filter, warnings), out)
        }
        Err(code) => Ok(code),
    })
}

/// Compiles the package rooted at `root` with `program`, one of [`Session::compile_parts`] and
/// [`Session::compile_tests_parts`] giving the modules and the test names, and links the modules
/// into the executable `output`, optimized when `profile` is [`Profile::Release`]. Returns the
/// number of files compiled and the test names, or, when the package has errors, prints them and
/// returns the exit status 1. When `timings` is set and the
/// executable is linked, prints each stage's time to standard error ([`Timings`]).
///
/// # Errors
///
/// Fails with a message when a file cannot be read, or when `clang` or the runtime archive is
/// missing or the link fails.
fn compile(
    root: &Path,
    output: &Path,
    options: BuildOptions,
    program: impl FnOnce(&Session, Option<&str>) -> Compiled,
) -> Result<Result<(usize, Vec<String>), ExitCode>, String> {
    let started = Instant::now();
    compile_files(
        package::read_all(root)?,
        started,
        root,
        output,
        options,
        program,
    )
}

/// [`compile`] for a package whose `files` were read, each a name in the package and its text, in
/// the time since `started`.
///
/// # Errors
///
/// Fails as [`compile`] does, except that every file is already read.
fn compile_files(
    files: Vec<(String, String)>,
    started: Instant,
    root: &Path,
    output: &Path,
    options: BuildOptions,
    program: impl FnOnce(&Session, Option<&str>) -> Compiled,
) -> Result<Result<(usize, Vec<String>), ExitCode>, String> {
    let (mut session, files, lines) = session(files)?;
    session.set_blas(options.blas);
    let loaded = Loaded {
        session: &session,
        files,
        lines,
        load: started.elapsed(),
    };
    compile_loaded(&loaded, root, output, options, None, program)
}

/// A package already read into a [`Session`]: what [`compile_loaded`] builds. `baryon watch`
/// keeps one between rebuilds, so `salsa` reuses whatever an edit left unchanged.
pub(crate) struct Loaded<'s> {
    /// The package's files.
    pub(crate) session: &'s Session,
    /// How many files it has.
    pub(crate) files: usize,
    /// How many lines they hold together.
    pub(crate) lines: usize,
    /// How long reading them took, for `--timings`.
    pub(crate) load: Duration,
}

/// [`compile`] for a package already loaded, rooted at `root`.
///
/// # Errors
///
/// Fails as [`compile`] does, except that every file is already read.
pub(crate) fn compile_loaded(
    loaded: &Loaded<'_>,
    root: &Path,
    output: &Path,
    options: BuildOptions,
    kept: Option<&mut link::Objects>,
    program: impl FnOnce(&Session, Option<&str>) -> Compiled,
) -> Result<Result<(usize, Vec<String>), ExitCode>, String> {
    let (session, files, lines) = (loaded.session, loaded.files, loaded.lines);
    let loaded_at = Instant::now();
    let directory =
        fs::canonicalize(root).map_err(|error| format!("{}: {error}", root.display()))?;
    if options.warnings_are_errors {
        let warnings: Vec<Diagnostic> = session
            .check()
            .into_iter()
            .filter(|problem| problem.severity() == Severity::Warning)
            .collect();
        if !warnings.is_empty() {
            let mut stderr = io::stderr().lock();
            warnings
                .iter()
                .try_for_each(|warning| {
                    writeln!(stderr, "{}\n", diagnostics::render(warning, session))
                })
                .and_then(|()| writeln!(stderr, "baryon: `-W error` makes these warnings errors"))
                .map_err(|error| error.to_string())?;
            return Ok(Err(ExitCode::FAILURE));
        }
    }
    // `kept` remembers the `clang` of the last build.
    let search = kept.is_none().then(link::Search::start);
    let (modules, tests) = match program(session, Some(&directory.to_string_lossy())) {
        Ok(compiled) => compiled,
        Err(problems) => {
            let mut stderr = io::stderr().lock();
            problems
                .iter()
                .try_for_each(|problem| {
                    writeln!(stderr, "{}\n", diagnostics::render(problem, session))
                })
                .map_err(|error| error.to_string())?;
            return Ok(Err(ExitCode::FAILURE));
        }
    };
    let compiled = Instant::now();
    let optimize = options.profile == Profile::Release;
    let linked = link::link(&modules, output, optimize, session.blas(), kept, search)?;
    if options.timings {
        let report = Timings {
            files,
            lines,
            load: loaded.load,
            compile: compiled - loaded_at,
            machine_code: linked.machine_code,
            link: linked.link,
        };
        writeln!(io::stderr(), "{report}").map_err(|error| error.to_string())?;
    }
    Ok(Ok((files, tests)))
}

/// The most modules a release build is split into. Each gets a `clang` of its own, all running at
/// once, about 200 MB of memory each.
const RELEASE_PARTS: usize = 8;

/// How many LLVM modules to split a program built for `profile` into, at most.
///
/// A debug build gets one per core the operating system lets this process use, so each gets a
/// `clang` of its own, or one when that is unknown (roadmap 2.6). A release build gets as many as
/// its size asks for, up to [`RELEASE_PARTS`], on every machine, so that the same program becomes
/// the same machine code whatever the machine's cores (roadmap 2.32).
fn parts(profile: Profile) -> usize {
    match profile {
        Profile::Debug => std::thread::available_parallelism().map_or(1, usize::from),
        Profile::Release => RELEASE_PARTS,
    }
}

/// Runs `baryon doc` on the package rooted at `root`, writing its pages into `output`.
///
/// # Errors
///
/// Fails with a message when a file cannot be read, or the output directory or a page cannot
/// be written.
fn document(root: &Path, output: &Path) -> Result<ExitCode, String> {
    let (session, _, _) = load(root)?;
    let mut stderr = io::stderr().lock();
    let modules = match session.document() {
        Ok(modules) => modules,
        Err(problems) => {
            problems
                .iter()
                .try_for_each(|problem| {
                    writeln!(stderr, "{}\n", diagnostics::render(problem, &session))
                })
                .map_err(|error| error.to_string())?;
            return Ok(ExitCode::FAILURE);
        }
    };
    let write = |name: &str, page: String| {
        let path = output.join(name);
        fs::write(&path, page).map_err(|error| format!("{}: {error}", path.display()))
    };
    fs::create_dir_all(output).map_err(|error| format!("{}: {error}", output.display()))?;
    for module in &modules {
        write(&module.file_name(), module.markdown())?;
    }
    write("index.md", documentation::index(&modules))?;
    writeln!(
        stderr,
        "documented {} module(s) in {}",
        modules.len(),
        output.display()
    )
    .map_err(|error| error.to_string())?;
    Ok(ExitCode::SUCCESS)
}
