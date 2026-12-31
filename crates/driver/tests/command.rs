//! The `baryon` command line itself: the flags that need no package, and what it says when the
//! runtime library is not beside it.

use std::fs;
use std::path::Path;
use std::process::Command;

/// The `baryon` executable cargo built for these tests.
const BARYON: &str = env!("CARGO_BIN_EXE_baryon");

/// `--version` and `-V` print the release to standard output, so a bug report can say which
/// one it is about; `--help` prints the usage. Both succeed. Before, both were "wrong
/// arguments", printed the usage to standard error and exited with 2.
#[test]
fn version_and_help_print_and_succeed() {
    for flag in ["--version", "-V"] {
        let output = Command::new(BARYON).arg(flag).output().unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("baryon {}\n", env!("CARGO_PKG_VERSION"))
        );
    }
    let help = Command::new(BARYON).arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).starts_with("usage: baryon check"));
    let reference = include_str!("../../../docs/reference/commands.md");
    assert!(reference.contains(&*String::from_utf8_lossy(&help.stdout)));
    let wrong = Command::new(BARYON).arg("--bogus").output().unwrap();
    assert_eq!(wrong.status.code(), Some(2));
}

/// A newcomer's first wrong calls each say what to write: Python takes a file, so `run` is given
/// one, the command is left out, or the folder is (roadmap 1.7.88). Before, each printed every
/// command on one line of 487 characters, or `main.byn: Not a directory (os error 20)`.
#[test]
fn wrong_calls_say_what_to_write() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("wrong-calls");
    fs::create_dir_all(directory.join("hello")).unwrap();
    fs::write(
        directory.join("hello/main.byn"),
        "def main():\n    print(1)\n",
    )
    .unwrap();
    fs::create_dir_all(directory.join("misnamed")).unwrap();
    fs::write(directory.join("misnamed/main.byn.txt"), "").unwrap();
    let said = |arguments: &[&str], folder: &str| {
        let output = Command::new(BARYON)
            .args(arguments)
            .current_dir(directory.join(folder))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        String::from_utf8_lossy(&output.stderr).into_owned()
    };
    assert_eq!(
        said(&["run", "main.byn"], "hello"),
        "baryon: main.byn is a file; name the folder that holds it instead: `.`\n"
    );
    assert_eq!(
        said(&["check", "hello/main.byn"], ""),
        "baryon: hello/main.byn is a file; name the folder that holds it instead: `hello`\n"
    );
    assert_eq!(
        said(&["hello"], ""),
        "baryon: there is no command `hello`; to run a program, write `baryon run hello`\n"
    );
    assert_eq!(
        said(&["run"], ""),
        "baryon: usage: baryon run [--release] [--blas] [--timings] [-W <filter>] <directory> [-- <argument>...]\n"
    );
    assert_eq!(
        said(&["run", "misnamed"], ""),
        "baryon: misnamed holds `main.byn.txt` but no `main.byn`, where a program starts; rename the \
         file: `mv misnamed/main.byn.txt misnamed/main.byn`\n"
    );
    assert!(said(&["repl"], "").starts_with("baryon: there is no command `repl`\nusage: "));
}

/// Checks that `baryon` with each of these `words`, in `directory`, prints the message beside them
/// and exits with 2.
fn assert_refused(directory: &Path, cases: &[(&str, String)]) -> std::io::Result<()> {
    for (words, message) in cases {
        let ran = Command::new(BARYON)
            .args(words.split(' '))
            .current_dir(directory)
            .output()?;
        assert_eq!(
            String::from_utf8_lossy(&ran.stderr),
            format!("baryon: {message}\n")
        );
        assert_eq!(ran.status.code(), Some(2));
    }
    Ok(())
}

/// Each of these names the word that was wrong (roadmap 1.11.11). Before, those with a usage line
/// had that line alone, and `--release` before the command did not exist.
#[test]
fn a_wrong_word_is_named() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let run = "usage: baryon run [--release] [--blas] [--timings] [-W <filter>] <directory> \
               [-- <argument>...]";
    let build =
        "usage: baryon build [--release] [--blas] [--timings] [-W error] <directory> <output>";
    let test = "usage: baryon test [--release] [--blas] [--timings] [-W <filter>] [-k <text>] \
                <directory>";
    let watch = "usage: baryon watch [--release] [--blas] [--run] <directory> <output>";
    let cases = [
        (
            "run hello 1 2",
            format!(
                "`1` is no part of the command; what the program is to get comes after `--`: \
                 `baryon run hello -- 1 2`\n{run}"
            ),
        ),
        (
            "run --realease hello",
            format!("`baryon run` has no option `--realease`; did you mean `--release`?\n{run}"),
        ),
        (
            "build hello -o program",
            format!("there is no option `-o`; the program's name comes last\n{build}"),
        ),
        (
            "build -W all hello program",
            format!("`baryon build` takes `-W error` alone, not `-W all`\n{build}"),
        ),
        (
            "test hello -k",
            format!("`-k` needs <text> after it\n{test}"),
        ),
        (
            "test -k a -k b hello",
            format!("`-k` stands there twice\n{test}"),
        ),
        (
            "watch --timings hello program",
            format!("`baryon watch` has no option `--timings`\n{watch}"),
        ),
        (
            "check hello file",
            "`file` is one word too many\nusage: baryon check <directory>".to_owned(),
        ),
        (
            "--release run hello",
            "an option comes after the command: `baryon run --release hello`".to_owned(),
        ),
        (
            "chekc hello",
            "there is no command `chekc`; did you mean `baryon check`?".to_owned(),
        ),
    ];
    assert_refused(directory, &cases).unwrap();
}

/// So does each of these, whose folder or file is wrong. Before, they gave the system's words, such
/// as `No such file or directory (os error 2)`.
#[test]
fn a_wrong_folder_or_file_is_named() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("wrong-words");
    for folder in ["hello", "deep/first", "latin", "wide"] {
        fs::create_dir_all(directory.join(folder)).unwrap();
        fs::write(
            directory.join(folder).join("main.byn"),
            "def main():\n    print(1)\n",
        )
        .unwrap();
    }
    fs::write(directory.join("latin/main.byn"), b"# one\n# caf\xE9\n").unwrap();
    fs::write(directory.join("wide/main.byn"), b"\xFF\xFEd\0").unwrap();
    fs::write(directory.join("file"), "").unwrap();
    let cases = [
        (
            "run helo",
            "there is no folder helo; did you mean `hello`?".to_owned(),
        ),
        (
            "check deep/other",
            "there is no folder deep/other".to_owned(),
        ),
        (
            "run deep",
            "deep holds no `main.byn`, where a program starts, but `deep/first` does; name that \
             folder"
                .to_owned(),
        ),
        (
            "check latin",
            "latin/main.byn: line 2 has the byte 0xE9, which is not UTF-8 text there; save the \
             file as UTF-8 in your editor"
                .to_owned(),
        ),
        (
            "check wide",
            "wide/main.byn: the file is UTF-16 text; save it as UTF-8 in your editor".to_owned(),
        ),
        (
            "doc hello file",
            "file is a file; name a folder for the pages, which need not exist".to_owned(),
        ),
    ];
    assert_refused(&directory, &cases).unwrap();
}

/// A folder, a file in a folder that does not exist and a source file cannot take the executable:
/// `build` and `watch` say so before they compile, and touch nothing. Before, the first two were
/// "clang could not compile the program, which is a bug in baryon" (#3873), and the executable
/// replaced the source file (#3874).
#[test]
fn an_output_that_cannot_be_written_is_refused_first() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("wrong-outputs");
    let source = directory.join("hello/main.byn");
    let text = "def main():\n    print(1)\n";
    fs::create_dir_all(directory.join("hello")).unwrap();
    fs::write(&source, text).unwrap();
    for (output, message) in [
        (
            "hello",
            "hello is a folder; name a file for the program, such as `hello/program`",
        ),
        (
            "out/hello",
            "there is no folder out to write out/hello in; make it first: `mkdir -p out`",
        ),
        (
            "hello/main.byn",
            "hello/main.byn is a source file, which the program would replace; name another file",
        ),
    ] {
        for command in ["build", "watch"] {
            let ran = Command::new(BARYON)
                .args([command, "hello", output])
                .current_dir(&directory)
                .output()
                .unwrap();
            assert_eq!(ran.status.code(), Some(2));
            assert_eq!(
                String::from_utf8_lossy(&ran.stderr),
                format!("baryon: {message}\n")
            );
        }
    }
    assert_eq!(fs::read_to_string(&source).unwrap(), text);
}

/// `check` of a folder without a source file fails: it is the wrong folder. Before, it said
/// `checked 0 file(s): 0 error(s)` and succeeded (#3875).
#[test]
fn a_check_of_a_folder_without_source_files_fails() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("nothing-to-check");
    fs::create_dir_all(directory.join("empty")).unwrap();
    let ran = Command::new(BARYON)
        .args(["check", "empty"])
        .current_dir(&directory)
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&ran.stderr),
        "baryon: empty holds no `.byn` file; name the folder that holds `main.byn`\n"
    );
}

/// A `baryon` with no `libruntime.a` beside it says where the archive must be and what to do
/// for a download and for a source build. Before, it told everyone to run cargo, which a user
/// of a prebuilt download cannot.
#[test]
fn a_missing_runtime_is_explained_for_downloads_and_source_builds() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("missing-runtime");
    let package = directory.join("package");
    fs::create_dir_all(&package).unwrap();
    fs::write(
        package.join("main.byn"),
        "def main() -> None:\n    print(1)\n",
    )
    .unwrap();
    // A fresh hard link, so this build's `baryon` finds itself in `directory`, where no
    // runtime is; a copy where the file system has no hard links.
    let baryon = directory.join("baryon");
    let _ = fs::remove_file(&baryon);
    fs::hard_link(BARYON, &baryon)
        .or_else(|_| fs::copy(BARYON, &baryon).map(drop))
        .unwrap();
    let output = Command::new(&baryon)
        .arg("build")
        .arg(&package)
        .arg(directory.join("program"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    let archive = directory.join("libruntime.a");
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        format!(
            "baryon: the runtime library `{}` is missing; it must sit beside `baryon`. From a \
             download, unpack the whole archive and keep its files together; from a source \
             build, run `cargo build --package runtime`\n",
            archive.display()
        )
    );
}
