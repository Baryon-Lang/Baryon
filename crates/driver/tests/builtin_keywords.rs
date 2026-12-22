//! Keywords the built-in constructors, `min`, `max` and `Array`'s creation functions do not take
//! (issue #1875): each is an error where it is written. `Array([1.0], dtype=f32)` passed the
//! checker as an array of `f64`, `min(1, 2, default=0)` compared the 0 too, and a misspelled
//! `dtype=` of `Array.zeros` was dropped without a word. The rendered diagnostics are compared
//! in full.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `text` as the `main.byn` of a package and returns every diagnostic, rendered and
/// joined by blank lines. An empty string means the package is clean.
fn check(text: &str) -> String {
    let text = text.strip_prefix('\n').unwrap_or(text);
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

/// `Array(values)` takes no `dtype=`, and the message says how to convert; no other keyword
/// either.
#[test]
fn an_array_of_a_list_takes_no_keyword() {
    let program = r"
def main():
    a = Array([1.0, 2.0], dtype=f32)
    b = Array([1.0], nonsense=3)
    print(a, b)
";
    assert_eq!(
        check(program),
        "\
error: `Array(...)` has no parameter `dtype`
 --> main.byn:2:27
  |
2 |     a = Array([1.0, 2.0], dtype=f32)
  |                           ^^^^^ not a parameter
  = note: convert the array it makes, `Array(values).astype(f32)`

error: `Array(...)` has no parameter `nonsense`
 --> main.byn:3:22
  |
3 |     b = Array([1.0], nonsense=3)
  |                      ^^^^^^^^ not a parameter
  = note: pass its arguments by position"
    );
}

/// `min` and `max` compare their positions alone, so `default=` is an error rather than one more
/// value; `list` and `str` take no keyword.
#[test]
fn a_keyword_is_not_one_more_value() {
    let program = r#"
def main():
    print(min(1, 2, default=0), max(1, 2, default=9))
    print(list([1], key=2), str(1, encoding="a"))
"#;
    assert_eq!(
        check(program),
        r#"error: `min(...)` has no parameter `default`
 --> main.byn:2:21
  |
2 |     print(min(1, 2, default=0), max(1, 2, default=9))
  |                     ^^^^^^^ not a parameter
  = note: pass its arguments by position

error: `max(...)` has no parameter `default`
 --> main.byn:2:43
  |
2 |     print(min(1, 2, default=0), max(1, 2, default=9))
  |                                           ^^^^^^^ not a parameter
  = note: pass its arguments by position

error: `list(...)` has no parameter `key`
 --> main.byn:3:21
  |
3 |     print(list([1], key=2), str(1, encoding="a"))
  |                     ^^^ not a parameter
  = note: pass its arguments by position

error: `str(...)` has no parameter `encoding`
 --> main.byn:3:36
  |
3 |     print(list([1], key=2), str(1, encoding="a"))
  |                                    ^^^^^^^^ not a parameter
  = note: pass its arguments by position"#
    );
}

/// `Array.zeros`, `Array.ones` and `Array.fill` take `dtype=`, once, and no other keyword.
#[test]
fn a_misspelled_dtype_is_an_error() {
    let program = r"
def main():
    a = Array.zeros(3, dtype=f32)
    b = Array.ones(3, dtyp=f32)
    c = Array.fill(3, 0.5, order=1)
    d = Array.zeros(3, f32, dtype=i32)
    print(a, b, c, d)
";
    assert_eq!(
        check(program),
        "\
error: `Array.ones(...)` has no parameter `dtyp`
 --> main.byn:3:23
  |
3 |     b = Array.ones(3, dtyp=f32)
  |                       ^^^^ not a parameter
  = note: it takes the shape by position, then `dtype=`

error: `Array.fill(...)` has no parameter `order`
 --> main.byn:4:28
  |
4 |     c = Array.fill(3, 0.5, order=1)
  |                            ^^^^^ not a parameter
  = note: it takes the shape and the value by position, then `dtype=`

error: `Array.zeros(...)` is given `dtype` twice
 --> main.byn:5:29
  |
5 |     d = Array.zeros(3, f32, dtype=i32)
  |                             ^^^^^ given again here"
    );
}

/// An argument after the `dtype` is an error that points at it; it was dropped without a word
/// (roadmap 1.9.2049, issue #1958).
#[test]
fn an_argument_after_the_dtype_is_an_error() {
    let program = r#"
def main():
    a = Array.zeros(2, f32, f64)
    b = Array.fill(2, 1.0, f32, "x")
    c = Array[f32, 1].ones(2, f32, 7)
    print(a, b, c, Array.fill(2, 1.0, f32))
"#;
    assert_eq!(
        check(program),
        "\
error: `Array.zeros(...)` takes 2 arguments, found 3
 --> main.byn:2:29
  |
2 |     a = Array.zeros(2, f32, f64)
  |                             ^^^ one argument too many

error: `Array.fill(...)` takes 3 arguments, found 4
 --> main.byn:3:33
  |
3 |     b = Array.fill(2, 1.0, f32, \"x\")
  |                                 ^^^ one argument too many

error: `Array.ones(...)` takes 2 arguments, found 3
 --> main.byn:4:36
  |
4 |     c = Array[f32, 1].ones(2, f32, 7)
  |                                    ^ one argument too many"
    );
}

/// A `dtype=` that disagrees with the class or with the type the array is for is an error, where
/// the other type won without a word; one that agrees is allowed (issue #1900).
#[test]
fn a_dtype_that_disagrees_is_an_error() {
    let program = r"
def main():
    a = Array[f64, 1].zeros(4, dtype=i32)
    b = Array[i32, 1].fill(4, 2, f64)
    c = Array[f32].ones(4, dtype=f32)
    d: Array[f64, 1] = Array.zeros(4, dtype=i32)
    e: Array[f64, 2] = Array.ones((2, 2), f64)
    print(a, b, c, d, e)
";
    assert_eq!(
        check(program),
        "\
error: `dtype` is `i32`, but the class says `f64`
 --> main.byn:2:38
  |
2 |     a = Array[f64, 1].zeros(4, dtype=i32)
  |                                      ^^^ element types differ
  = note: the class already gives the element type: leave `dtype` out

error: `dtype` is `f64`, but the class says `i32`
 --> main.byn:3:34
  |
3 |     b = Array[i32, 1].fill(4, 2, f64)
  |                                  ^^^ element types differ
  = note: the class already gives the element type: leave `dtype` out

error: expected `Array[f64, 1]`, found `Array[i32, 1]`
 --> main.byn:5:24
  |
5 |     d: Array[f64, 1] = Array.zeros(4, dtype=i32)
  |                        ^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `Array[f64, 1]`"
    );
}
