//! Everything a build of `baryon run` depends on, as one run of bytes that is equal for two builds
//! only when they would make the same program.

use crate::BuildOptions;
use crate::link::{MINIMUM_CLANG, NEWEST_CLANG};
use driver::Profile;
use std::collections::hash_map::DefaultHasher;
use std::ffi::OsStr;
use std::fs;
use std::hash::Hasher as _;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::{env, thread};

/// The environment variables, by how their names begin, that `clang`, the linker or a wrapper
/// around them reads. `PATH` decides which `clang` runs.
const VARIABLES: &[&str] = &[
    "PATH",
    "CCC_",
    "CLANG",
    "COMPILER_PATH",
    "CPATH",
    "C_INCLUDE_PATH",
    "DEVELOPER_DIR",
    "DYLD_",
    "GCC_",
    "GNUTARGET",
    "LDEMULATION",
    "LD_",
    "LIBRARY_PATH",
    "LLVM",
    "MACOSX_",
    "NIX_",
    "QA_OVERRIDE_",
    "SDKROOT",
    "SOURCE_DATE_EPOCH",
    "TOOLCHAINS",
    "ZERO_AR_DATE",
];

/// Files of the system that change when its compiler or libraries do, although no `clang` on the
/// path may: the list of shared libraries that every package manager on Linux writes again, and
/// on macOS its version and the chosen developer tools.
const SYSTEM: &[&str] = &[
    "/etc/ld.so.cache",
    "/System/Library/CoreServices/SystemVersion.plist",
    "/var/db/xcode_select_link",
    "/Library/Developer/CommandLineTools/usr/bin/clang",
];

/// Where a `clang` from Fedora, or from Homebrew on either kind of Mac, reads its settings.
const SETTINGS: &[&str] = &[
    "/etc/clang",
    "/opt/homebrew/etc/clang",
    "/usr/local/etc/clang",
];

/// Where Linux keeps the C library, for each of the ways a distribution arranges it.
const LIBRARY_FOLDERS: &[&str] = if cfg!(target_arch = "aarch64") {
    &["/usr/lib/aarch64-linux-gnu", "/usr/lib64", "/usr/lib"]
} else {
    &["/usr/lib/x86_64-linux-gnu", "/usr/lib64", "/usr/lib"]
};

/// What every link reads from there: the code that calls `main`, the linker scripts of the C
/// library, and the library itself, which a program built against a newer one does not start with.
const LIBRARY_FILES: &[&str] = &["Scrt1.o", "crt1.o", "libc.so", "libc.so.6", "libm.so"];

/// The programs a build starts, besides the `clang`s with a version in their names, and the
/// settings that `clang` reads from beside itself.
const TOOLS: &[&str] = &["clang", "ld", "ld.lld", "dsymutil", "clang.cfg"];

/// What a program is built from ([module documentation](self)).
///
/// A program is compiled for every processor of its kind, never for the features of this one, so
/// the processor is not here beyond the one `baryon` itself was built for.
///
/// Files the user writes are here by their content. The compiler, the runtime, `clang` and the
/// linker are here by their [`stamp`]s, since reading their hundreds of megabytes would take longer
/// than many programs do.
pub(crate) struct Inputs {
    /// Every piece, one after another.
    bytes: Vec<u8>,
    /// How many of `bytes` come before the source files: what the machine gives a build.
    around: usize,
}

impl Inputs {
    /// What a build with `options` of the package at `root`, an absolute path, depends on, `files`
    /// being each source file's name in the package and its text. `None` when the compiler cannot
    /// find itself, and with `--blas`, whose library the linker looks for in more places than are
    /// compared here.
    pub(crate) fn gather(
        root: &Path,
        files: &[(String, String)],
        options: BuildOptions,
    ) -> Option<Self> {
        if options.blas {
            return None;
        }
        let mut inputs = Self {
            bytes: Vec::new(),
            around: 0,
        };
        inputs.add(env!("CARGO_PKG_VERSION").as_bytes());
        let compiler = env::current_exe().ok()?;
        inputs.add(&stamp(&compiler)?);
        inputs.add(&stamp(&compiler.with_file_name("libruntime.a"))?);
        inputs.add(&[u8::from(options.profile == Profile::Release)]);
        // A debug build is split into a module for each core.
        let cores = thread::available_parallelism().map_or(1, usize::from);
        inputs.add(&cores.to_le_bytes());
        // Line tables name the source files by their full paths.
        inputs.add(root.as_os_str().as_bytes());
        inputs.add_environment();
        inputs.add_tools();
        inputs.add_libraries();
        inputs.around = inputs.bytes.len();
        for (name, text) in files {
            inputs.add(name.as_bytes());
            inputs.add(text.as_bytes());
        }
        Some(inputs)
    }

    /// Whether the compiler, the tools and the rest of the machine are still as they were when
    /// these inputs were gathered for `root` and `options`: they may have been updated during the
    /// build. The source files need no second look, since the build used the very texts that are
    /// here.
    pub(crate) fn still_hold(&self, root: &Path, options: BuildOptions) -> bool {
        Self::gather(root, &[], options).is_some_and(|now| now.bytes == self.bytes[..self.around])
    }

    /// Adds `piece` after its length, so that no two lists of pieces make the same bytes.
    fn add(&mut self, piece: &[u8]) {
        self.bytes.extend_from_slice(&piece.len().to_le_bytes());
        self.bytes.extend_from_slice(piece);
    }

    /// Adds every environment variable of [`VARIABLES`], in the order of their names.
    fn add_environment(&mut self) {
        let mut variables: Vec<_> = env::vars_os()
            .filter(|(name, _)| {
                let name = name.as_bytes();
                VARIABLES
                    .iter()
                    .any(|start| name.starts_with(start.as_bytes()))
            })
            .collect();
        variables.sort();
        for (name, value) in variables {
            self.add(name.as_bytes());
            self.add(value.as_bytes());
        }
    }

    /// Adds the stamps of the tools in every folder of `PATH`.
    ///
    /// Each folder's tools are listed, not only the first `clang`: `baryon` passes over one that is
    /// too old, and a wrapper such as `ccache` runs the next.
    fn add_tools(&mut self) {
        let path = env::var_os("PATH").unwrap_or_default();
        for folder in env::split_paths(&path) {
            for name in TOOLS {
                self.add_file(&folder.join(name));
            }
            for version in MINIMUM_CLANG..=NEWEST_CLANG {
                self.add_file(&folder.join(format!("clang-{version}")));
            }
        }
    }

    /// Adds the stamps of the files of [`SYSTEM`], of `clang`'s [`SETTINGS`], of
    /// [`LIBRARY_FILES`], and of what each GCC
    /// installed adds to a program, `/usr/lib/gcc/x86_64-linux-gnu/13/crtbeginS.o`.
    fn add_libraries(&mut self) {
        for path in SYSTEM {
            self.add_file(Path::new(path));
        }
        for folder in SETTINGS {
            for settings in within(Path::new(folder)) {
                self.add_file(&settings);
            }
        }
        for folder in LIBRARY_FOLDERS {
            for name in LIBRARY_FILES {
                self.add_file(&Path::new(folder).join(name));
            }
        }
        for version in within(Path::new("/usr/lib/gcc"))
            .iter()
            .flat_map(|system| within(system))
        {
            self.add_file(&version.join("crtbeginS.o"));
        }
    }

    /// Adds the path and stamp of `path` when there is a file or folder there, and of what lies
    /// beside it when it is a link: a `clang` finds its linker beside itself.
    fn add_file(&mut self, path: &Path) {
        let Some(found) = stamp(path) else {
            return;
        };
        self.add(path.as_os_str().as_bytes());
        self.add(&found);
        let beside: Option<PathBuf> = fs::canonicalize(path)
            .ok()
            .filter(|real| real.file_name() != Some(OsStr::new("ld.lld")))
            .map(|real| real.with_file_name("ld.lld"));
        if let Some(linker) = beside.and_then(|linker| stamp(&linker)) {
            self.add(&linker);
        }
    }

    /// The bytes themselves.
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// A name for the folder of the program built from these, 16 hexadecimal digits.
    pub(crate) fn name(&self) -> String {
        let mut hasher = DefaultHasher::new();
        hasher.write(&self.bytes);
        format!("{:016x}", hasher.finish())
    }
}

/// What is in `folder`, sorted, or nothing when there is no such folder.
fn within(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    found.sort();
    found
}

/// What tells one version of the file at `path` from another without reading it: the disk and place
/// it is at, its size, and when its content and its record on the disk last changed. The last is
/// set by the system at every change, and no program can set it back. `None` when there is no file.
pub(crate) fn stamp(path: &Path) -> Option<Vec<u8>> {
    let found = fs::metadata(path).ok()?;
    let mut bytes = Vec::with_capacity(48);
    bytes.extend_from_slice(&found.dev().to_le_bytes());
    bytes.extend_from_slice(&found.ino().to_le_bytes());
    bytes.extend_from_slice(&found.size().to_le_bytes());
    for part in [
        found.mtime(),
        found.mtime_nsec(),
        found.ctime(),
        found.ctime_nsec(),
    ] {
        bytes.extend_from_slice(&part.to_le_bytes());
    }
    Some(bytes)
}
