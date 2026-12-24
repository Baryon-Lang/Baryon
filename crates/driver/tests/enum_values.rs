//! Two enum members with one value, which Python makes one member (issue #2314, roadmap
//! 1.9.2153): an error until what `value` is has been chosen, since the two compared unequal.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The diagnostics of an enum with `members`, one to a line, beside the constant `LIMIT`, 3.
fn check_members(members: &str) -> String {
    let members = members.replace('\n', "\n    ");
    check_one(&format!(
        "LIMIT: Final = 3\n\n\nclass Color(Enum):\n    {members}\n"
    ))
}

/// The error names both members and the ways round it.
#[test]
fn a_repeated_value_names_both_members() {
    assert_eq!(
        check_members("RED = 1\nBLUE = 2\nCRIMSON = 1"),
        "\
error: two members with the same value are not supported yet
 --> main.byn:7:5
  |
7 |     CRIMSON = 1
  |     ^^^^^^^ `CRIMSON` has the value of `RED`
 ::: main.byn:5:5
  |
5 |     RED = 1
  |     --- `RED` has it first
  = note: in Python `CRIMSON` is then a second name of `RED`; give each member its own value, or \
         keep one name"
    );
}

/// Values are one where Python finds them equal: numbers whatever their type, constant
/// expressions, texts however they are quoted, and the name of an earlier member.
#[test]
fn equal_values_written_differently_are_refused() {
    for members in [
        "A = 1\nB = 1.0",
        "A = 1\nB = True",
        "A = 0.0\nB = False",
        "A = -1\nB = -1",
        "A = 2.5\nB = 2.5",
        "A = 16\nB = 0x10",
        "A = 4\nB = 1 + LIMIT",
        "A = LIMIT\nB = LIMIT",
        "A = \"red\"\nB = 'red'",
        "A = B = 1",
        "A = 1\nB = A",
        "A = (1, 2)\nB = A",
        "A = (1, 2)\nB = (True, 2.0)",
        "A = 1, (\"x\", None)\nB = (1, ('x', None))",
        "A = None\nB = None",
        "A = \"\\n\"\nB = \"\\n\"",
        "A = r'a'\nB = r'a'",
        "A = \"it's\"\nB = \"it's\"",
        "A = 2\nB = 1 << 1",
        "R = 1\nW = 2\nA = 3\nB = R | W",
        "R = 1\nA = 2\nB = R + 1",
        "A = -2\nB = ~1",
        "R = 7\nA = 5\nB = R & ~2 ^ 0",
        "A = 1\nB = 2 >> 1",
    ] {
        let report = check_members(members);
        let header = "error: two members with the same value are not supported yet";
        assert!(report.starts_with(header), "{members}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{members}: {report}");
        assert!(
            report.contains("`B` has the value of `A`"),
            "{members}: {report}"
        );
    }
}

/// Each member after the first is reported, against the first one.
#[test]
fn a_value_given_three_times_is_reported_twice() {
    let report = check_members("A = 1\nB = 1\nC = 1");
    assert_eq!(report.matches("error:").count(), 2, "{report}");
    assert!(report.contains("`B` has the value of `A`"), "{report}");
    assert!(report.contains("`C` has the value of `A`"), "{report}");
}

/// Different values pass, and so does a value the check does not read. A name defined twice has
/// its own error alone.
#[test]
fn different_values_are_allowed() {
    for members in [
        "A = 1\nB = 2\nC = -1\nD = 1.5\nE = False",
        "A = 1\nB = \"1\"",
        "A = \"red\"\nB = \"Red\"",
        "A = 9007199254740993\nB = 9007199254740992.0",
        "A = (1, 2)\nB = (1, 3)",
        "A = (1, 2)\nB = (1, 2, 3)\nC = ()\nD = None\nE = (2, 1)",
        "A = \"\\n\"\nB = r\"\\n\"\nC = \"\\t\"",
        "A = (1, abs(-1))\nB = (1, abs(-1))",
        "READ = 1\nWRITE = 1 << 1\nBOTH = READ | WRITE",
        "LIMIT = 1\nB = LIMIT + 2\nC = 4",
    ] {
        assert_eq!(check_members(members), "", "{members}");
    }
    let report = check_members("A = 1\nA = 1");
    assert!(
        report.starts_with("error: `A` is defined twice in `Color`"),
        "{report}"
    );
    assert_eq!(report.matches("error:").count(), 1, "{report}");
}
