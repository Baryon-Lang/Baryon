//! Integer literals at the edge of `i64`, end to end through the checker (roadmap 1.9.156).
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// `i64`'s smallest value is a literal, though its digits alone do not fit, and one past it is
/// still refused (roadmap 1.9.156, issue #825).
#[test]
fn the_smallest_i64_is_a_literal() {
    let program = r"
LOW: Final = -9223372036854775808


def main():
    x = -9223372036854775808
    y = -9223372036854775809
    print(LOW, x, y)
";
    assert_eq!(
        check_one(program),
        "\
error: this integer does not fit in `i64`
 --> main.byn:6:10
  |
6 |     y = -9223372036854775809
  |          ^^^^^^^^^^^^^^^^^^^ too large
  = note: integers are 64-bit, from -2^63 to 2^63 - 1"
    );
}
