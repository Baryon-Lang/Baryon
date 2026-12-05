//! Checking arrays of rank 2 or more from nested list literals (roadmap 1.14.10), end to end:
//! programs go through the parser, the syntax check, the resolver and the checker, and the
//! rendered diagnostics are compared in full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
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

/// The rank is the depth of the nesting and the elements take the type the context needs, so
/// each literal checks against the annotation it is given.
#[test]
fn nested_literals_check_at_their_rank() {
    let program = r"
def main() -> None:
    a: Array[f64, 2] = Array([[1.0, 2.0], [3.0, 4.0]])
    b: Array[f64, 2] = Array([[1, 2], [3, 4]])
    c: Array[int, 3] = Array([[[1], [2]], [[3], [4]]])
    d: Array[bool, 4] = Array([[[[True, False]]]])
    e: Array[f64, 2] = Array([])
    print(a, b, c, d, e)
";
    assert_eq!(check_one(program), "");
}

/// A ragged literal is an error at the list whose length differs, where `NumPy` raises
/// `ValueError` when the program runs. A list held in a variable at any level is a current
/// limit, a list item that is not a list is a list item of the wrong type, and the elements
/// must be a copy type.
#[test]
fn ragged_and_held_lists_are_reported() {
    let program = r#"
def main() -> None:
    a = Array([[1.0, 2.0], [3.0, 4.0, 5.0]])
    h = Array([[[1.0, 2.0]], [[3.0]]])
    row = [1.0, 2.0]
    b = Array([row, [3.0, 4.0]])
    rows = [[1.0, 2.0], [3.0, 4.0]]
    d = Array(rows)
    e = Array([[1.0], 2.0])
    g = Array([["a"], ["b"]])
    print(a, h, b, d, e, g)
"#;
    assert_eq!(
        check_one(program),
        "\
error: the lists that make an array must all have the same length at each depth: this one has 3 items, the first at its depth has 2
 --> main.byn:2:28
  |
2 |     a = Array([[1.0, 2.0], [3.0, 4.0, 5.0]])
  |                            ^^^^^^^^^^^^^^^ expected 2 items
  = note: `NumPy` raises `ValueError` for a ragged list when the program runs; Baryon checks the shape when it compiles

error: the lists that make an array must all have the same length at each depth: this one has 1 item, the first at its depth has 2
 --> main.byn:3:31
  |
3 |     h = Array([[[1.0, 2.0]], [[3.0]]])
  |                               ^^^^^ expected 2 items
  = note: `NumPy` raises `ValueError` for a ragged list when the program runs; Baryon checks the shape when it compiles

error: `Array(...)` builds an array of rank 2 or more only from lists written out at every level, not yet from lists held in variables
 --> main.byn:5:16
  |
5 |     b = Array([row, [3.0, 4.0]])
  |                ^^^ not a list written out
  = note: write the lists out, or create it with `Array.zeros((rows, columns))` and fill it in a loop

error: `Array(...)` builds an array of rank 2 or more only from lists written out at every level, not yet from lists held in variables
 --> main.byn:7:15
  |
7 |     d = Array(rows)
  |               ^^^^ a list of lists
  = note: write the lists out, or create it with `Array.zeros((rows, columns))` and fill it in a loop

error: list items must share one type, found `list[f64]` and `f64`
 --> main.byn:8:23
  |
8 |     e = Array([[1.0], 2.0])
  |                       ^^^ a different type

error: an array built from nested lists holds a copy type such as `f64`, found `str`
 --> main.byn:9:15
  |
9 |     g = Array([[\"a\"], [\"b\"]])
  |               ^^^^^^^^^^^^^^ not a copy type"
    );
}
