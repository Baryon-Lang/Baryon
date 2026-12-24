//! The `re` module (roadmap 3.26), built and run: 1,200 patterns used in every way the module has
//! give Python 3.13.18's results, as `fixtures/regular_expressions/record_uses.py` recorded them.
//!
//! Its engine alone: 3,684 patterns and texts give the match,
//! the groups and the error messages of Python 3.13.18, as
//! `fixtures/regular_expressions/record.py` recorded them, and patterns that make an engine
//! which only backs up take a time that doubles with each character end at once.
//!
//! The engine was also compared with Python on 900,000 more random cases, on 19,000 longer texts,
//! and on 79,331 texts made to fit, or nearly fit, the 534 patterns that `AstroPy` 8.0.3,
//! Photutils 3.1.1, Matplotlib and `SciPy` 1.18.1 write out or `AstroPy` and Photutils build,
//! both as it is and with states marked from the first step. It agreed on every one.
//! Another 900,000 cases, of patterns whose matches start with some plain text, were compared when
//! the search began to look for that text first (roadmap 3.26.1), with no difference.

use super::examples::prints;
use super::{Scratch, baryon_build, package, program_command, stderr};
use std::io;
use std::path::PathBuf;

/// The program that uses each pattern of a file in every way the module has.
const USES: &str = include_str!("../fixtures/regular_expressions/uses.byn");

/// Its cases, with what Python gives as the last field.
const USED: &str = include_str!("../fixtures/regular_expressions/uses.txt");

/// The reference page.
const PAGE: &str = include_str!("../../../../docs/reference/regular-expressions.md");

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

/// A program that stops in the way its argument names.
const STOPS: &str = r#"import re
import sys


def main():
    which = sys.argv[1].copy()
    p = re.compile(r"(?P<word>a)|(b)")
    m = p.search("a")
    if which == "pattern":
        print(re.search("(a", "a"))
    if which == "replacement":
        print(p.sub(r"\3", "a"))
    if which == "findall":
        print(p.findall("ab"))
    if which == "split":
        print(p.split("ab"))
    if m is not None and which == "number":
        print(m.group(3))
    if m is not None and which == "item":
        print(m["word"], m[1], m[2])
    if m is not None and which == "missing":
        print(m[3])
    if m is not None and which == "absent":
        named = re.search("(?P<x>a)?b", "b")
        if named is not None:
            print(named["x"])
    if m is not None and which == "name":
        print(m.start("words"))
"#;

/// Builds the program `main` beside `modules` as the package `name`, with `cases` written next
/// to them, and gives the lines it prints for `cases`.
///
/// # Errors
///
/// Fails when the package cannot be written, built or run.
fn results(
    name: &str,
    main: &str,
    modules: &[(&str, &str)],
    cases: &str,
) -> io::Result<Vec<String>> {
    let mut files = vec![("main.byn", main)];
    files.extend(modules);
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
    let printed = results("regular-expressions", PROGRAM, &ENGINE, CASES)?;
    equal_the_last_fields(CASES, &printed);
    Ok(())
}

/// Every function and method gives what Python's gives: the matches one after the other with their
/// last group, a search between two places, and the texts found, replaced and split.
#[test]
fn every_use_gives_pythons_result() -> io::Result<()> {
    let printed = results("regular-expressions-uses", USES, &[], USED)?;
    equal_the_last_fields(USED, &printed);
    Ok(())
}

/// Checks that `printed` holds the last field of each line of `cases`.
///
/// # Panics
///
/// Panics at the first line that differs.
fn equal_the_last_fields(cases: &str, printed: &[String]) {
    let cases: Vec<&str> = cases.split_terminator('\n').collect();
    assert_eq!(printed.len(), cases.len());
    for (case, given) in cases.iter().zip(printed) {
        let (_, expected) = case.rsplit_once('\t').unwrap_or(("", case));
        assert_eq!(given, expected, "{case}");
    }
}

/// A pattern or replacement that breaks the rules stops the program with Python's message, and so
/// do the uses that have no result here.
#[test]
fn stops_say_why() -> io::Result<()> {
    let directory = package("regular-expressions-stops", &[("main.byn", STOPS)])?;
    let (output, program) = baryon_build(&directory.0)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, reason) in [
        (
            "pattern",
            "re.PatternError: missing ), unterminated subpattern at position 0, in the pattern '(a'",
        ),
        (
            "replacement",
            r"re.PatternError: invalid group reference 3 at position 1, in the replacement '\\3'",
        ),
        (
            "findall",
            "findall gives one text for each match, and the pattern '(?P<word>a)|(b)' has 2 \
             groups: use finditer, and read each match's groups",
        ),
        (
            "split",
            "split has no text for the group 2 of the pattern '(?P<word>a)|(b)', which took no \
             part: write (?:...) or use finditer",
        ),
        ("number", "no such group: 3, the pattern has 2"),
        ("name", "no such group: 'words'"),
        (
            "item",
            "the group 2 matched nothing: `group(2)` gives `None`",
        ),
        ("missing", "no such group: 3, the pattern has 2"),
        (
            "absent",
            "the group 'x' matched nothing: `group('x')` gives `None`",
        ),
    ] {
        let ran = program_command(&program).arg(case).output()?;
        assert_eq!(ran.status.code(), Some(101), "{case}");
        let report = stderr(&ran);
        let first = report.lines().next().unwrap_or_default();
        assert_eq!(first, format!("panic: assertion failed: {reason}"));
    }
    Ok(())
}

/// `m[1]` and `m["name"]` give plain text, which is kept, passed and compared without a test for
/// `None`, and Python prints the same for the same program.
#[test]
fn groups_by_index_are_plain_text() -> io::Result<()> {
    prints(
        "regular-expressions-items",
        include_str!("../fixtures/regular_expressions/items.byn"),
        include_str!("../fixtures/regular_expressions/items.txt"),
    )
}

/// Flags that Python refuses with `ValueError` are refused with its message (issue #2527), given
/// with the pattern or written in it, and after what is wrong with the pattern itself.
#[test]
fn flags_that_cannot_go_together_are_refused() -> io::Result<()> {
    let both = "error: ASCII and UNICODE flags are incompatible";
    let locale = "error: cannot use LOCALE flag with a str pattern";
    let cases = [
        ("a", 256 + 32, both),
        ("(?u)a", 256, both),
        ("(?a)a", 32, both),
        ("a", 4, locale),
        ("a", 256 + 32 + 4, locale),
        ("a", 99_999, locale),
        (
            "(",
            4,
            "error: missing ), unterminated subpattern at position 0",
        ),
        ("a", 256, "0,1"),
        ("(?u:a)", 256, "0,1"),
    ];
    let lines: Vec<String> = cases
        .iter()
        .map(|(pattern, flags, _)| format!("{pattern}\t{flags}\ta\tsearch\n"))
        .collect();
    let printed = results(
        "regular-expressions-flags",
        PROGRAM,
        &ENGINE,
        &lines.concat(),
    )?;
    let expected = cases.map(|(_, _, result)| result);
    assert_eq!(printed, expected);
    Ok(())
}

/// The reference page's examples print what the page says.
#[test]
fn the_reference_examples_run() -> io::Result<()> {
    let blocks: Vec<&str> = PAGE
        .split("```python\n")
        .skip(1)
        .filter_map(|after| after.split("```").next())
        .collect();
    let printed = PAGE.split("```text\n").nth(1).unwrap_or_default();
    let outputs = [
        printed.split("```").next().unwrap_or_default(),
        "2-4-6\n",
        "Vega 1.03 False\nMira 4.04 True\n",
        "name flux\nsign =\nnumber 2.5\nsign *\nname counts\n",
        "unterminated character set at position 0\n",
    ];
    assert_eq!(blocks.len(), outputs.len());
    for (index, (block, output)) in blocks.iter().zip(outputs).enumerate() {
        prints(&format!("regular-expressions-page-{index}"), block, output)?;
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
    let printed = results("regular-expressions-long", PROGRAM, &ENGINE, &lines)?;
    let mut expected: Vec<&str> = cases.iter().map(|(_, _, result)| *result).collect();
    expected.push("error: the parentheses are nested too deeply at position 401");
    expected.push("error: the pattern is too large");
    assert_eq!(printed, expected);
    Ok(())
}
