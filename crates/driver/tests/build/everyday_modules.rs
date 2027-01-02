//! Python's small modules built and run, against what Python 3.13 prints for the same program.

use super::examples::prints;
use super::{BARYON, baryon_build, build_runtime, package, panic_report, stderr};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::process::Command;
use std::{fs, io};

/// The named sets of characters of `string`, and `capwords` (roadmap 1.7.114).
#[test]
fn string_has_pythons_characters() {
    prints(
        "module-string",
        include_str!("../fixtures/everyday_modules/string.byn"),
        include_str!("../fixtures/everyday_modules/string.txt"),
    )
    .unwrap();
}

/// `functools.reduce` with and without a start, over lists, a `range` and a text (roadmap 1.7.116).
#[test]
fn reduce_combines_as_pythons() {
    prints(
        "module-functools",
        include_str!("../fixtures/everyday_modules/functools.byn"),
        include_str!("../fixtures/everyday_modules/functools.txt"),
    )
    .unwrap();
}

/// `textwrap` over a paragraph with every option at seven widths, and over 150 lines of words,
/// hyphens, tabs and marks from a fixed sequence (roadmap 1.7.115).
#[test]
fn textwrap_breaks_lines_where_python_does() {
    prints(
        "module-textwrap",
        include_str!("../fixtures/everyday_modules/textwrap.byn"),
        include_str!("../fixtures/everyday_modules/textwrap.txt"),
    )
    .unwrap();
}

/// `shlex` over 300 texts of quotes, backslashes, comments and spaces from a fixed sequence, with
/// the errors, and `join` read back by `split` (roadmap 1.7.161).
#[test]
fn shlex_splits_commands_as_python_does() {
    prints(
        "module-shlex",
        include_str!("../fixtures/everyday_modules/shlex.byn"),
        include_str!("../fixtures/everyday_modules/shlex.txt"),
    )
    .unwrap();
}

/// `calendar`'s months and years as text in seven layouts, and its facts of years before 1 and
/// after 2000 (roadmap 1.7.161).
#[test]
fn calendars_are_laid_out_as_pythons() {
    prints(
        "module-calendar",
        include_str!("../fixtures/everyday_modules/calendar.byn"),
        include_str!("../fixtures/everyday_modules/calendar.txt"),
    )
    .unwrap();
}

/// `html.escape` with and without the quotes (roadmap 1.7.161).
#[test]
fn html_escape_keeps_text_from_being_a_tag() {
    prints(
        "module-html",
        include_str!("../fixtures/everyday_modules/html.byn"),
        include_str!("../fixtures/everyday_modules/html.txt"),
    )
    .unwrap();
}

/// `colorsys`'s six conversions of 125 colours, digit for digit (roadmap 1.7.161).
#[test]
fn colours_convert_to_pythons_digits() {
    prints(
        "module-colorsys",
        include_str!("../fixtures/everyday_modules/colorsys.byn"),
        include_str!("../fixtures/everyday_modules/colorsys.txt"),
    )
    .unwrap();
}

/// `urllib.parse` over 400 texts of whole, broken and wrong `%` bytes from a fixed sequence, and
/// queries written and read, with the errors (roadmap 1.7.162).
#[test]
fn web_addresses_are_quoted_as_pythons() {
    prints(
        "module-urllib-parse",
        include_str!("../fixtures/everyday_modules/urllib_parse.byn"),
        include_str!("../fixtures/everyday_modules/urllib_parse.txt"),
    )
    .unwrap();
}

/// `secrets`: the lengths and letters of tokens, bounds, how often each number comes, and keys
/// compared (roadmap 1.7.177).
#[test]
fn secrets_come_from_the_operating_system() {
    prints(
        "module-secrets",
        include_str!("../fixtures/everyday_modules/secrets.byn"),
        include_str!("../fixtures/everyday_modules/secrets.txt"),
    )
    .unwrap();
}

/// `import urllib.parse` and the like in the plain form, beside folders of the program's that have
/// the same names (roadmap 1.7.179).
#[test]
fn modules_below_a_name_that_is_none_are_imported_plainly() -> io::Result<()> {
    let directory = package(
        "module-plain-imports",
        &[
            (
                "main.byn",
                include_str!("../fixtures/everyday_modules/plain_imports.byn"),
            ),
            ("urllib/mine.byn", "def answer() -> int:\n    return 1\n"),
            ("xml/notes.byn", "def answer() -> int:\n    return 2\n"),
        ],
    )?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(program).output()?;
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/everyday_modules/plain_imports.txt")
    );
    Ok(())
}

/// A placeholder that does not fit after the indent of the last line panics, where Python raises
/// `ValueError`, in place of a line longer than the width.
#[test]
fn a_placeholder_too_large_for_the_width_panics() -> io::Result<()> {
    let program = "\
from textwrap import wrap


def main():
    print(wrap('one two three four', 9, max_lines=1, initial_indent='    '))
    print(wrap('one two three four', 6, max_lines=2, initial_indent='    '))
    print(wrap('one two three', 6, max_lines=1, initial_indent='    '))
";
    let directory = package("large-placeholder", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(!ran.status.success());
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "['    [...]']\n['    on', '[...]']\n"
    );
    let report = panic_report(&ran);
    assert!(
        report.starts_with("panic: assertion failed: placeholder too large for max width"),
        "{report}"
    );
    Ok(())
}

/// The functions of whole numbers of `math`, at 0, with negative numbers and at the largest
/// results an `int` holds, and `prod` (roadmap 1.7.122).
#[test]
fn whole_number_maths_is_exact() {
    prints(
        "module-math-integers",
        include_str!("../fixtures/everyday_modules/math_integers.byn"),
        include_str!("../fixtures/everyday_modules/math_integers.txt"),
    )
    .unwrap();
}

/// The functions of `math` that take a float apart, the distances of points and `sumprod`, at the
/// ends of what an `f64` holds: the expected text is what CPython prints, with an infinity or NaN
/// where it raises (roadmap 1.7.151).
#[test]
fn the_parts_of_floats_are_pythons() {
    prints(
        "module-math-parts",
        include_str!("../fixtures/everyday_modules/math_parts.byn"),
        include_str!("../fixtures/everyday_modules/math_parts.txt"),
    )
    .unwrap();
}

/// Every function of `cmath`, near and far from zero, on both sides of the cuts, and with an infinity
/// or NaN: the expected text is what CPython prints (roadmap 1.7.152).
#[test]
fn complex_maths_is_pythons() {
    prints(
        "module-cmath",
        include_str!("../fixtures/everyday_modules/cmath.byn"),
        include_str!("../fixtures/everyday_modules/cmath.txt"),
    )
    .unwrap();
}

/// The functions of `cmath` on arrays give what each gives for the numbers one by one, and print as
/// `NumPy` 2.5.3's do (roadmap 1.14.82).
#[test]
fn complex_maths_takes_arrays() {
    prints(
        "module-cmath-arrays",
        include_str!("../fixtures/everyday_modules/cmath_arrays.byn"),
        include_str!("../fixtures/everyday_modules/cmath_arrays.txt"),
    )
    .unwrap();
}

/// A factorial past the largest `int` panics, in a `--release` build too, where a plain `*` wraps.
#[test]
fn a_factorial_too_large_panics() -> io::Result<()> {
    overflows("large-factorial", "factorial", "factorial(21)", "`*`")
}

/// So does `sumprod`, whether a product or a sum is too large (roadmap 1.7.151).
#[test]
fn a_sum_of_products_too_large_panics() -> io::Result<()> {
    let call = "sumprod([4611686018427387904, 1], [4, 1])";
    overflows("large-product", "sumprod", call, "`*`")?;
    let call = "sumprod([4611686018427387904, 1], [1, 4611686018427387904])";
    overflows("large-sum-of-products", "sumprod", call, "`+`")
}

/// Checks that a `--release` build of a program that prints `call`, of `function` of `math`, panics
/// for an overflow in `operator`.
fn overflows(name: &str, function: &str, call: &str, operator: &str) -> io::Result<()> {
    let program = format!("from math import {function}\n\n\ndef main():\n    print({call})\n");
    let directory = package(name, &[("main.byn", &program)])?;
    build_runtime();
    let executable = directory.join("release");
    let output = Command::new(BARYON)
        .args(["build", "--release"])
        .arg(directory.join("package"))
        .arg(&executable)
        .output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(!ran.status.success());
    let report = panic_report(&ran);
    assert!(
        report.starts_with(&format!(
            "panic: assertion failed: integer overflow in {operator}"
        )),
        "{report}"
    );
    Ok(())
}

/// `shutil` in a scratch folder: files and trees copied, moved and removed, by `str` and by `Path`,
/// links copied as links or followed (roadmap 1.7.129), and each call that fails (roadmap
/// 1.7.117). Python prints the same lines for the same program.
#[test]
fn shutil_copies_moves_and_removes() -> io::Result<()> {
    let program = include_str!("../fixtures/everyday_modules/shutil.byn");
    let directory = package("module-shutil", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let linked = directory.join("lk");
    fs::create_dir_all(linked.join("folder"))?;
    fs::write(linked.join("folder/inner.txt"), "inside\n")?;
    fs::write(linked.join("one.txt"), "one\n")?;
    symlink("one.txt", linked.join("to-file"))?;
    symlink(linked.join("folder"), linked.join("to-folder"))?;
    symlink("nowhere", linked.join("to-nothing"))?;
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/everyday_modules/shutil.txt")
    );
    Ok(())
}

/// `shutil` stays out of what a link names, wherever a `/` stands and on another disk too, refuses
/// a named pipe rather than wait for it, and leaves out what `ignore` says (issue #3249).
#[test]
fn shutil_does_not_follow_a_link_out() -> io::Result<()> {
    let program = include_str!("../fixtures/everyday_modules/shutil_links.byn");
    let directory = package("module-shutil-links", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    fs::create_dir(directory.join("outside"))?;
    fs::write(directory.join("outside/kept.txt"), "kept")?;
    symlink("outside", directory.join("link"))?;
    fs::create_dir_all(directory.join("tree/inner"))?;
    for name in ["one.txt", "two.tmp", "inner/one.txt", "inner/three.tmp"] {
        fs::write(directory.join("tree").join(name), "")?;
    }
    let pipe = Command::new("mkfifo")
        .arg(directory.join("pipe"))
        .status()?;
    assert!(pipe.success());
    // Linux has a file system in memory there, another disk than the scratch folder's.
    let memory = Path::new("/dev/shm");
    let other = if memory.is_dir() { memory } else { &directory };
    let other = other.join(format!("baryon-shutil-links-{}", std::process::id()));
    fs::create_dir(&other)?;
    symlink(directory.join("outside/kept.txt"), other.join("to-kept"))?;
    let ran = Command::new(&executable)
        .arg(&other)
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/everyday_modules/shutil_links.txt")
    );
    Ok(())
}

/// `tempfile` makes folders for the program's user alone, in `TMPDIR` and where it is told, under
/// names of their own, and leaves nothing of its search behind (roadmap 1.7.157). Python prints the
/// same lines for the same program.
#[test]
fn tempfile_makes_private_folders() -> io::Result<()> {
    let program = include_str!("../fixtures/everyday_modules/tempfile.byn");
    let directory = package("module-tempfile", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let scratch = directory.join("scratch");
    fs::create_dir(&scratch)?;
    let ran = Command::new(&executable)
        .env("TMPDIR", &scratch)
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/everyday_modules/tempfile.txt")
    );
    let made = fs::read_dir(&scratch)?.collect::<io::Result<Vec<_>>>()?;
    assert_eq!(made.len(), 2);
    for folder in made {
        let access = folder.metadata()?.permissions().mode();
        assert_eq!(access & 0o777, 0o700, "{}", folder.path().display());
    }
    Ok(())
}

/// `glob`, `iglob`, `escape` and the functions of `fnmatch` in a scratch folder that holds a link to
/// nothing: hidden files, `**`, a `/` at the end, and patterns that are not whole (roadmap
/// 1.7.127). Python prints the same lines for the same program.
#[test]
fn glob_finds_the_files_python_finds() -> io::Result<()> {
    let program = include_str!("../fixtures/everyday_modules/glob.byn");
    let directory = package("module-glob", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let scratch = directory.join("scratch");
    fs::create_dir_all(scratch.join("data"))?;
    symlink("nowhere", scratch.join("data/lost"))?;
    let ran = Command::new(&executable).current_dir(&scratch).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/everyday_modules/glob.txt")
    );
    Ok(())
}
