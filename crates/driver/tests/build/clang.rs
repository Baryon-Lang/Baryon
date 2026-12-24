//! How `baryon build` finds `clang` (decision 0020): it needs version 15 or newer, and when the
//! only `clang` on `PATH` is older, or there is none, it says so and how to install one, before
//! compiling anything. A stand-in `clang`, a shell script that prints a version, plays each case.

use super::{BARYON, build_runtime, package, stderr};
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Command, Output};

/// The end of every message about a missing or old `clang`.
const INSTALL: &str = "Install it with `xcode-select --install` on macOS, or the `clang` package \
     on Linux; where that is older than 15, such as on Ubuntu 22.04, install `clang-15` or newer\n";

/// Runs `baryon build` on a one-line program with only `bin` on `PATH`, after `bin` fills it.
fn build_with_path(name: &str, bin: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<Output> {
    build_runtime();
    let directory = package(name, &[("main.byn", "def main():\n    print(1)\n")])?;
    let path = directory.join("bin");
    fs::create_dir_all(&path)?;
    bin(&path)?;
    Command::new(BARYON)
        .arg("build")
        .arg(directory.join("package"))
        .arg(directory.join("program"))
        .env("PATH", &path)
        .output()
}

/// Writes an executable stand-in `clang` called `name` into `bin` that prints `version` for
/// `--version`.
fn fake_clang(bin: &Path, name: &str, version: &str) -> io::Result<()> {
    let script = bin.join(name);
    fs::write(&script, format!("#!/bin/sh\necho '{version}'\n"))?;
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755))
}

/// A `clang` 14, Ubuntu 22.04's default, is refused by name and version.
#[test]
fn an_old_clang_is_refused_with_its_version() {
    let output = build_with_path("old-clang", |bin| {
        fake_clang(bin, "clang", "Ubuntu clang version 14.0.0-1ubuntu1.1")
    })
    .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        format!(
            "baryon: `clang` is version 14, and `baryon build` needs clang 15 or newer. {INSTALL}"
        )
    );
}

/// A `clang` that crashes on a module of a release build gets it again without the pass at fault,
/// as Ubuntu's 15.0.7 needs for a sine and a cosine of one angle (issue #2586) and its 18.1.3 for
/// `erfa.ltpequ` (issue #2944). The stand-in is this machine's `clang`, which crashes unless the
/// option is there.
#[test]
fn a_clang_that_crashes_is_run_again_without_the_pass_at_fault() {
    for version in ["15.0.7", "18.1.3"] {
        build_runtime();
        let program = "def main():\n    print(1)\n";
        let directory = package(
            &format!("crashing-clang-{version}"),
            &[("main.byn", program)],
        )
        .unwrap();
        let path = std::env::var("PATH").unwrap();
        let bin = directory.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let script = bin.join("clang");
        let text = format!(
            "#!/bin/sh\n\
         case \"$*\" in\n\
         --version) echo 'Ubuntu clang version {version}'; exit;;\n\
         *-fno-slp-vectorize*) echo again >> '{}';;\n\
         *' -c '*) echo 'Stack dump:' >&2; exit 1;;\n\
         esac\n\
         PATH='{path}' exec clang \"$@\"\n",
            directory.join("log").display()
        );
        fs::write(&script, text).unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        let build = |release: bool| {
            Command::new(BARYON)
                .arg("build")
                .args(release.then_some("--release"))
                .arg(directory.join("package"))
                .arg(directory.join("program"))
                .env("PATH", format!("{}:{path}", bin.display()))
                .output()
                .unwrap()
        };
        let optimized = build(true);
        assert!(optimized.status.success(), "{}", stderr(&optimized));
        let tries = fs::read_to_string(directory.join("log")).unwrap();
        assert!(tries.starts_with("again\n"), "{tries}");
        let output = Command::new(directory.join("program")).output().unwrap();
        assert_eq!(output.stdout, b"1\n");

        // A debug build runs no such pass, so the crash is reported.
        let refused = build(false);
        assert_eq!(refused.status.code(), Some(2));
        let report =
            "clang could not compile the program, which is a bug in baryon:\nStack dump:\n";
        assert!(stderr(&refused).contains(report), "{}", stderr(&refused));
    }
}

/// The program of issue #2944, on which Ubuntu's `clang` 18.1.3 crashes in a release build with
/// this driver's options, builds and prints what the debug build does.
#[test]
fn a_release_build_of_the_precessing_pole_ends_well() {
    build_runtime();
    let program = "from erfa import ltpequ\n\n\ndef main():\n    print(ltpequ(-11000.0)[2])\n";
    let directory = package("precessing-pole", &[("main.byn", program)]).unwrap();
    for release in [None, Some("--release")] {
        let output = Command::new(BARYON)
            .arg("run")
            .args(release)
            .arg(directory.join("package"))
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        assert_eq!(output.stdout, b"0.654954577319318\n");
    }
}

/// No `clang` at all gets the message that says how to install one.
#[test]
fn a_missing_clang_says_how_to_install_one() {
    let output = build_with_path("no-clang", |_| Ok(())).unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        format!(
            "baryon: `clang` was not found; `baryon build` uses it to compile and link. {INSTALL}"
        )
    );
}
