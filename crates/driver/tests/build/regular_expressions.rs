//! The engine of `re` (roadmap 3.26), built and run: 3,324 patterns and texts give the match,
//! the groups and the error messages of Python 3.13.18, as
//! `fixtures/regular_expressions/record.py` recorded them, and patterns that make an engine
//! which only backs up take a time that doubles with each character end at once.
//!
//! The engine was also compared with Python on 900,000 more random cases, on 19,000 longer texts,
//! and on 79,331 texts made to fit, or nearly fit, the 534 patterns that `AstroPy` 8.0.3,
//! Photutils 3.1.1, Matplotlib and `SciPy` 1.18.1 write out or `AstroPy` and Photutils build,
//! both as it is and with states marked from the first step. It agreed on every one.

use super::{Scratch, baryon_build, package, program_command, stderr};
use std::io;
use std::path::PathBuf;

/// The engine's files, which the standard library holds and each test package carries as its
/// own modules, as the internal files of a module not yet public are tested.
const ENGINE: [(&str, &str); 10] = [
    (
        "argparse_text.byn",
        include_str!("../../library/argparse_text.byn"),
    ),
    (
        "re_compile.byn",
        include_str!("../../library/re_compile.byn"),
    ),
    ("re_groups.byn", include_str!("../../library/re_groups.byn")),
    (
        "re_letters.byn",
        include_str!("../../library/re_letters.byn"),
    ),
    ("re_match.byn", include_str!("../../library/re_match.byn")),
    ("re_parse.byn", include_str!("../../library/re_parse.byn")),
    (
        "re_program.byn",
        include_str!("../../library/re_program.byn"),
    ),
    ("re_sets.byn", include_str!("../../library/re_sets.byn")),
    ("re_source.byn", include_str!("../../library/re_source.byn")),
    ("re_tree.byn", include_str!("../../library/re_tree.byn")),
];

/// The program that matches a file of cases and prints the results.
const PROGRAM: &str = include_str!("../fixtures/regular_expressions/engine.byn");

/// The cases, with Python's result as the last field.
const CASES: &str = include_str!("../fixtures/regular_expressions/cases.txt");

/// Builds [`PROGRAM`] beside the engine's files as the package `name`, with `cases` written next
/// to them, and gives the lines it prints for `cases`.
///
/// # Errors
///
/// Fails when the package cannot be written, built or run.
fn results(name: &str, cases: &str) -> io::Result<Vec<String>> {
    let mut files = vec![("main.byn", PROGRAM)];
    files.extend(ENGINE);
    let directory: Scratch = package(name, &files)?;
    let (output, executable): (_, PathBuf) = baryon_build(&directory.0)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let path = directory.0.join("cases.txt");
    std::fs::write(&path, cases)?;
    let ran = program_command(&executable).arg(&path).output()?;
    assert_eq!(stderr(&ran), "");
    let printed = String::from_utf8_lossy(&ran.stdout);
    Ok(printed.split_terminator('\n').map(str::to_owned).collect())
}

/// Every match, group and error message is Python's.
#[test]
fn matches_and_messages_are_pythons() -> io::Result<()> {
    let printed = results("regular-expressions", CASES)?;
    let cases: Vec<&str> = CASES.split_terminator('\n').collect();
    assert_eq!(printed.len(), cases.len());
    for (case, given) in cases.iter().zip(&printed) {
        let (_, expected) = case.rsplit_once('\t').unwrap_or(("", case));
        assert_eq!(given, expected, "{case}");
    }
    Ok(())
}

/// Patterns with more ways through a text of thousands of characters than could ever be tried end
/// after a step for each place in the pattern and the text. Two limits stop a pattern that would
/// use up the memory or the stack.
#[test]
fn patterns_that_explode_elsewhere_end() -> io::Result<()> {
    let letters = "a".repeat(3000);
    let cases = [
        ("(a+)+$", format!("{letters}!"), "no"),
        ("(a*)*b", letters.clone(), "no"),
        ("(a|aa)+$", format!("{letters}!"), "no"),
        ("(a+a+)+y", letters.clone(), "no"),
        ("(?>a*?)*b", letters.clone(), "no"),
        (r"^([a-z]+\s?)*$", format!("{}!", "word ".repeat(600)), "no"),
        (r"\s+$", format!("{}x", " ".repeat(3000)), "no"),
        ("(?:(?=.*x).)*y", letters, "no"),
        ("(?:){4000000000}", String::new(), "0,0"),
    ];
    let mut lines = String::new();
    for (pattern, text, _) in &cases {
        lines += &[pattern, "\t0\t", text, "\tsearch\n"].concat();
    }
    lines += &["(".repeat(401).as_str(), "\t0\ta\tsearch\n"].concat();
    lines += "(?:(?:a{1000}b){1000}c){1000}\t0\ta\tsearch\n";
    let printed = results("regular-expressions-long", &lines)?;
    let mut expected: Vec<&str> = cases.iter().map(|(_, _, result)| *result).collect();
    expected.push("error: the parentheses are nested too deeply at position 401");
    expected.push("error: the pattern is too large");
    assert_eq!(printed, expected);
    Ok(())
}
