//! Checking arrays of rank 2 or more from nested lists, written out (roadmap 1.14.10) or held
//! in variables (1.14.14), end to end: programs go through the parser, the syntax check, the
//! resolver and the checker, and the rendered diagnostics are compared in full.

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
/// each literal checks against the annotation it is given. Lists held in variables, at the top
/// or inside a literal, check too: their shape is checked when the program runs.
#[test]
fn nested_literals_check_at_their_rank() {
    let program = r"
def main() -> None:
    a: Array[f64, 2] = Array([[1.0, 2.0], [3.0, 4.0]])
    b: Array[f64, 2] = Array([[1, 2], [3, 4]])
    c: Array[int, 3] = Array([[[1], [2]], [[3], [4]]])
    d: Array[bool, 4] = Array([[[[True, False]]]])
    e: Array[f64, 2] = Array([])
    rows = [[1.0, 2.0], [3.0, 4.0]]
    f = Array(rows)
    row = [1.0, 2.0]
    g = Array([row, [3.0, 4.0]])
    print(a, b, c, d, e, f, g)
";
    assert_eq!(check_one(program), "");
}

/// A ragged literal is an error at the list whose length differs, where `NumPy` raises
/// `ValueError` when the program runs. A list item that is not a list is a list item of the
/// wrong type, and the elements must be a copy type, whether the lists are written out or held
/// in a variable.
#[test]
fn ragged_and_wrong_lists_are_reported() {
    let program = r#"
def main() -> None:
    a = Array([[1.0, 2.0], [3.0, 4.0, 5.0]])
    h = Array([[[1.0, 2.0]], [[3.0]]])
    e = Array([[1.0], 2.0])
    g = Array([["a"], ["b"]])
    words = [["a"], ["b"]]
    k = Array(words)
    print(a, h, e, g, k)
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

error: list items must share one type, found `list[f64]` and `f64`
 --> main.byn:4:23
  |
4 |     e = Array([[1.0], 2.0])
  |                       ^^^ a different type

error: an array built from nested lists holds a copy type such as `f64`, found `str`
 --> main.byn:5:15
  |
5 |     g = Array([[\"a\"], [\"b\"]])
  |               ^^^^^^^^^^^^^^ not a copy type

error: an array built from nested lists holds a copy type such as `f64`, found `str`
 --> main.byn:7:15
  |
7 |     k = Array(words)
  |               ^^^^^ not a copy type"
    );
}

/// Only numbers written in the call mix (roadmap 1.14.59): a plain list, a variable beside a
/// float and a whole number that an `f64` cannot hold exactly are still errors, each reported
/// once.
#[test]
fn only_written_numbers_mix() {
    let program = r"
def main() -> None:
    n = 3
    a = Array([1, 2.5])
    b = [1, 2.5]
    c = Array([n, 2.5])
    d = Array([9007199254740993, 0.5])
    e = Array([1, 99999999999999999999, 0.5])
    print(a, b, c, d, e)
";
    assert_eq!(
        check_one(program),
        "\
error: list items must share one type, found `i64` and `f64`
 --> main.byn:4:13
  |
4 |     b = [1, 2.5]
  |             ^^^ a different type
  = note: write each number as the same type: `1.0` for `1`, and `f64(n)` for an integer `n`

error: list items must share one type, found `i64` and `f64`
 --> main.byn:5:19
  |
5 |     c = Array([n, 2.5])
  |                   ^^^ a different type
  = note: write each number as the same type: `1.0` for `1`, and `f64(n)` for an integer `n`

error: list items must share one type, found `i64` and `f64`
 --> main.byn:6:34
  |
6 |     d = Array([9007199254740993, 0.5])
  |                                  ^^^ a different type
  = note: write each number as the same type: `1.0` for `1`, and `f64(n)` for an integer `n`

error: this integer does not fit in `i64`
 --> main.byn:7:19
  |
7 |     e = Array([1, 99999999999999999999, 0.5])
  |                   ^^^^^^^^^^^^^^^^^^^^ too large
  = note: integers are 64-bit, from -2^63 to 2^63 - 1

error: list items must share one type, found `i64` and `f64`
 --> main.byn:7:41
  |
7 |     e = Array([1, 99999999999999999999, 0.5])
  |                                         ^^^ a different type
  = note: write each number as the same type: `1.0` for `1`, and `f64(n)` for an integer `n`"
    );
}

/// A list with a complex number and a float held in a variable, in either order, says to make the
/// float complex: `f64` would not do (roadmap 1.14.69).
#[test]
fn a_float_beside_a_complex_number_is_to_be_made_complex() {
    let program = r"
def main() -> None:
    r = 2.0
    a = Array([[1.0 + 0j, r]])
    b = Array([r, 1.0 + 0j])
    c = Array([1.0 + 0j, complex(r), complex(3)])
    print(a, b, c)
";
    assert_eq!(
        check_one(program),
        "\
error: list items must share one type, found `complex128` and `f64`
 --> main.byn:3:27
  |
3 |     a = Array([[1.0 + 0j, r]])
  |                           ^ a different type
  = note: make every number complex: `complex(x)` for a float or an integer `x`

error: list items must share one type, found `f64` and `complex128`
 --> main.byn:4:19
  |
4 |     b = Array([r, 1.0 + 0j])
  |                   ^^^^^^^^ a different type
  = note: make every number complex: `complex(x)` for a float or an integer `x`"
    );
}
