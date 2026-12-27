//! What the checker says of a wrong call of `divmod`, `pow` or `math.isclose` (roadmap 1.7.72 and
//! 1.7.73), rendered in full.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks a `main` that runs each of `calls`, and returns every diagnostic, rendered and joined by
/// blank lines.
fn check(calls: &[&str]) -> String {
    let mut text = String::from("from math import isclose\n\n\ndef main():\n");
    text.push_str("    a = Array([1.0, 2.0])\n    m: int | None = None\n");
    for call in calls {
        text.push_str("    print(");
        text.push_str(call);
        text.push_str(")\n");
    }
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

/// `divmod` and `pow` take numbers, in the numbers and types of their operators, and `pow` with a
/// modulus whole numbers.
#[test]
fn wrong_calls_of_divmod_and_pow_are_reported() {
    let found = check(&[
        "divmod(1)",
        "divmod(a, 2.0)",
        "divmod(1j, 2)",
        "divmod(m, 2)",
        "pow(1, 2, 3, 4)",
        "pow(2, power=3)",
        "pow(a, 2)",
        "pow(\"a\", 2)",
        "pow(f32(1.0), a[0])",
        "pow(2.0, 3, 5)",
        "pow(2, u64(3), 5)",
    ]);
    assert_eq!(found, DIVMOD_AND_POW);
}

/// `isclose` takes two real numbers, and its tolerances by keyword.
#[test]
fn wrong_calls_of_isclose_are_reported() {
    let found = check(&[
        "isclose(1.0)",
        "isclose(1.0, 2.0, 0.1)",
        "isclose(1.0, 2.0, tolerance=0.1)",
        "isclose(1.0, 2.0, a=1.0)",
        "isclose(a, 1.0)",
        "isclose(1j, 1.0)",
        "isclose(1.0, m)",
    ]);
    assert_eq!(found, ISCLOSE);
}

/// What [`wrong_calls_of_divmod_and_pow_are_reported`] expects.
const DIVMOD_AND_POW: &str = r#"error: `divmod` takes two numbers
 --> main.byn:7:11
  |
7 |     print(divmod(1))
  |           ^^^^^^^^^ wrong arguments
  = note: write `divmod(a, b)`

error: `divmod` takes numbers, found `Array[f64, 1]`
 --> main.byn:8:18
  |
8 |     print(divmod(a, 2.0))
  |                  ^ not a number
  = note: write `a // b` and `a % b`

error: `//` is not defined on complex numbers
 --> main.byn:9:11
  |
9 |     print(divmod(1j, 2))
  |           ^^^^^^^^^^^^^ a complex number
  = note: Python has no `//` or `%` of complex numbers either

error: `m` may be `None`
  --> main.byn:10:18
   |
10 |     print(divmod(m, 2))
   |                  ^ has type `i64 | None`
   = note: check it first: `if m is not None:`

error: `pow` takes two or three numbers
  --> main.byn:11:11
   |
11 |     print(pow(1, 2, 3, 4))
   |           ^^^^^^^^^^^^^^^ wrong arguments
   = note: write `pow(base, exp)`, or `pow(base, exp, mod)` for whole numbers

error: `pow` takes two or three numbers
  --> main.byn:12:11
   |
12 |     print(pow(2, power=3))
   |           ^^^^^^^^^^^^^^^ wrong arguments
   = note: write `pow(base, exp)`, or `pow(base, exp, mod)` for whole numbers

error: `pow` takes numbers, found `Array[f64, 1]`
  --> main.byn:13:15
   |
13 |     print(pow(a, 2))
   |               ^ not a number
   = note: write `a ** b`

error: `pow` takes numbers, found `str`
  --> main.byn:14:15
   |
14 |     print(pow("a", 2))
   |               ^^^ not a number

error: `**` cannot mix `f32` and `f64`
  --> main.byn:15:11
   |
15 |     print(pow(f32(1.0), a[0]))
   |           ^^^^^^^^^^^^^^^^^^^ different number types
   = note: convert one side so both are the same type, such as `f64(x)`

error: `pow` with a modulus takes whole numbers, found `f64`
  --> main.byn:16:15
   |
16 |     print(pow(2.0, 3, 5))
   |               ^^^ not an `int`
   = note: pass an `int`

error: `pow` with a modulus takes whole numbers, found `u64`
  --> main.byn:17:18
   |
17 |     print(pow(2, u64(3), 5))
   |                  ^^^^^^ not an `int`
   = note: pass an `int`"#;

/// What [`wrong_calls_of_isclose_are_reported`] expects.
const ISCLOSE: &str = r"error: `isclose` compares two numbers
 --> main.byn:7:11
  |
7 |     print(isclose(1.0))
  |           ^^^^^^^^^^^^ missing arguments
  = note: write `isclose(a, b)`, or `isclose(a, b, rel_tol=1e-6, abs_tol=1e-12)`

error: `isclose` takes its tolerances by keyword, as Python's does
 --> main.byn:8:29
  |
8 |     print(isclose(1.0, 2.0, 0.1))
  |                             ^^^ a third argument by position
  = note: write `isclose(a, b)`, or `isclose(a, b, rel_tol=1e-6, abs_tol=1e-12)`

error: `isclose` has no parameter `tolerance`
 --> main.byn:9:29
  |
9 |     print(isclose(1.0, 2.0, tolerance=0.1))
  |                             ^^^^^^^^^ unknown parameter
  = note: write `isclose(a, b)`, or `isclose(a, b, rel_tol=1e-6, abs_tol=1e-12)`

error: `a` is given twice
  --> main.byn:10:29
   |
10 |     print(isclose(1.0, 2.0, a=1.0))
   |                             ^ already given
   = note: write `isclose(a, b)`, or `isclose(a, b, rel_tol=1e-6, abs_tol=1e-12)`

error: `isclose` takes a real number, not `Array[f64, 1]`
  --> main.byn:11:19
   |
11 |     print(isclose(a, 1.0))
   |                   ^ not an integer or a float
   = note: compare one element at a time, such as `isclose(a[i], b[i])` in a loop

error: `isclose` takes a real number, not `complex128`
  --> main.byn:12:19
   |
12 |     print(isclose(1j, 1.0))
   |                   ^^ not an integer or a float

error: `m` may be `None`
  --> main.byn:13:24
   |
13 |     print(isclose(1.0, m))
   |                        ^ has type `i64 | None`
   = note: check it first: `if m is not None:`";

/// `hex`, `bin` and `oct` take one integer, and `int` with a base takes text and may fail.
#[test]
fn wrong_calls_of_bases_are_reported() {
    let found = check(&[
        "hex(1.5)",
        "bin(1, 2)",
        "oct(\"8\")",
        "hex(x=3)",
        "int(3, 16)",
        "int(\"ff\", 16)",
    ]);
    assert_eq!(found, BASES);
}

/// What [`wrong_calls_of_bases_are_reported`] expects.
const BASES: &str = "\
error: `hex` takes an integer, found `f64`
 --> main.byn:7:15
  |
7 |     print(hex(1.5))
  |               ^^^ not an integer
  = note: round it first: `hex(int(x))`

error: `bin(...)` takes one integer, found 2
 --> main.byn:8:11
  |
8 |     print(bin(1, 2))
  |           ^^^^^^^^^ wrong number of arguments

error: `oct` takes an integer, found `str`
 --> main.byn:9:15
  |
9 |     print(oct(\"8\"))
  |               ^^^ not an integer

error: `hex(...)` has no parameter `x`
  --> main.byn:10:15
   |
10 |     print(hex(x=3))
   |               ^ not a parameter
   = note: pass its arguments by position

error: `text` has type `str`, found `i64`
  --> main.byn:11:15
   |
11 |     print(int(3, 16))
   |               ^ type `i64`

error: `int` can fail with `ValueError`, which is not handled here
  --> main.byn:11:11
   |
11 |     print(int(3, 16))
   |           ^^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, ValueError]`

error: `int` can fail with `ValueError`, which is not handled here
  --> main.byn:12:11
   |
12 |     print(int(\"ff\", 16))
   |           ^^^^^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, ValueError]`";
