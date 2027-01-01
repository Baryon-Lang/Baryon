//! Complex numbers in the checker, end to end: `real`, `imag`, `conjugate()`, `abs` and
//! `complex(re, im)` type as Python's `complex` has them, and what Python rejects is reported,
//! with the rendered diagnostics compared in full.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline, which only lets a test start
/// it on its own line, is dropped.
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

/// The parts are floats of the parts' width, `abs` is a float, `conjugate()` keeps the type,
/// and `complex(re, im)` converts real numbers of any type.
#[test]
fn complex_numbers_check_clean() {
    let program = r"
def modulus(z: complex64) -> f32:
    return abs(z)


def main() -> None:
    z = 1.5 + 2j
    w: complex64 = complex64(1, 0.5)
    x: f64 = z.real + z.imag + abs(z)
    y: f32 = w.real * w.imag + modulus(w)
    c: complex = z.conjugate() ** 2 / (1 - 1j)
    d: complex = complex(3, x)
    print(x, y, c, d, z == d, (z * d).real)
";
    assert_eq!(check_one(program), "");
}

/// Python's `TypeError` and `AttributeError` cases are compile errors here: assigning a part,
/// `//` and `%`, `round`, a conversion to a real number, unknown methods, a complex part, and
/// ordering.
#[test]
fn what_python_rejects_on_complex_numbers_is_reported() {
    let program = r"
def main() -> None:
    z = 1.5 + 2j
    z.real = 1.0
    f = z // 2
    g = round(z)
    h = f64(z)
    i = z.phase()
    m = complex(z, 1.0)
    n = max(z, 1j)
    o = z < 1j
";
    let expected = "\
error: the parts of a complex number cannot be assigned
 --> main.byn:3:5
  |
3 |     z.real = 1.0
  |     ^^^^^^ assigned here
  = note: build a new number instead: `z = complex(x, z.imag)`

error: `//` is not defined on complex numbers
 --> main.byn:4:9
  |
4 |     f = z // 2
  |         ^^^^^^ a complex number
  = note: Python has no `//` or `%` of complex numbers either

error: `round` is not defined on complex numbers
 --> main.byn:5:15
  |
5 |     g = round(z)
  |               ^ a complex number
  = note: round each part: `round(z.real)`, `round(z.imag)`

error: `f64(...)` cannot convert a complex number to a real one
 --> main.byn:6:9
  |
6 |     h = f64(z)
  |         ^^^^^^ a complex number
  = note: take a part with `z.real` or `z.imag`, or the modulus with `abs(z)`

error: `complex128` has no method `phase`
 --> main.byn:7:9
  |
7 |     i = z.phase()
  |         ^^^^^^^ not defined on this type
  = note: a complex number has `real`, `imag` and `conjugate()`

error: each part of a complex number is a real number, found `complex128`
 --> main.byn:8:17
  |
8 |     m = complex(z, 1.0)
  |                 ^ not a real number

error: `max` is not defined on complex numbers
 --> main.byn:9:13
  |
9 |     n = max(z, 1j)
  |             ^ a complex number
  = note: complex numbers have no order; compare their moduli with `abs(z)`

error: `<` cannot order `complex128` values
  --> main.byn:10:10
   |
10 |     o = z < 1j
   |          ^^^^^ no order";
    assert_eq!(check_one(program), expected);
}

/// `complex(...)` and `round(...)` take their parameters by Python's keywords, `real=` and
/// `imag=`, `number=` and `ndigits=`, in either order (roadmap 1.9.1156, Neon's issue #1577);
/// before, keywords were taken in the order written, so `complex(imag=2.0, real=1.0)` built
/// `2+1j`. A keyword that names no parameter, such as `float(x=1.0)`, whose argument Python
/// takes only by position, is an error, as is a parameter given twice or one left out.
#[test]
fn keywords_of_built_in_calls_name_their_parameters() {
    let program = r"
def main():
    z = complex(imag=2.0, real=1.0)
    w = complex(1.0, imag=2.0)
    r = round(ndigits=2, number=2.5)
    print(z, w, r)
    print(float(x=1.0))
    print(complex(imag=2.0))
    print(complex(1.0, real=2.0))
    print(round(2.0, digits=1))
    print(len(obj=[1]))
";
    assert_eq!(
        check_one(program),
        "\
error: `float(...)` has no parameter `x`
 --> main.byn:6:17
  |
6 |     print(float(x=1.0))
  |                 ^ not a parameter
  = note: pass its arguments by position

error: `complex(...)` is missing `real`
 --> main.byn:7:11
  |
7 |     print(complex(imag=2.0))
  |           ^^^^^^^^^^^^^^^^^ missing an argument
  = note: give `real` too, by position or by keyword

error: `complex(...)` is given `real` twice
 --> main.byn:8:24
  |
8 |     print(complex(1.0, real=2.0))
  |                        ^^^^ given again here

error: `round(...)` has no parameter `digits`
 --> main.byn:9:22
  |
9 |     print(round(2.0, digits=1))
  |                      ^^^^^^ not a parameter
  = note: its parameters are `number`, `ndigits`

error: `len(...)` has no parameter `obj`
  --> main.byn:10:15
   |
10 |     print(len(obj=[1]))
   |               ^^^ not a parameter
   = note: pass its arguments by position"
    );
}

/// `real` and `imag` of an array of complex numbers are new arrays, so every way to change one is
/// an error, where `NumPy` changes the complex array (roadmap 3.10.14); so are arguments
/// `conjugate`, `sum` and `mean` do not take yet, and `mean` of a `Fixed` array.
#[test]
fn changes_of_the_parts_of_a_complex_array_are_reported() {
    let program = r"
def bump(x: InOut[Array[f64, 1]]) -> None:
    x[0] = 1.0


def main() -> None:
    z = Array([1.0 + 2.0j, 3.0])
    z.real = Array([1.0, 2.0])
    z.imag += 1.0
    z.real[0] = 1.0
    z.imag[:] = 0.0
    z.real.fill(2.0)
    bump(z.imag)
    a = z.real()
    b = z.conjugate(1)
    m = Array.zeros((2, 2), dtype=complex128)
    c = m.sum(axis=(0, 1))
    d = Fixed[complex64, (2,)].zeros().mean()
";
    let expected = "\
error: a property cannot be assigned
 --> main.byn:7:5
  |
7 |     z.real = Array([1.0, 2.0])
  |     ^^^^^^ computed on every read
  = note: each read gives a new array; build a complex one: `z = x + 1j * z.imag`

error: a property cannot be assigned
 --> main.byn:8:5
  |
8 |     z.imag += 1.0
  |     ^^^^^^ computed on every read
  = note: each read gives a new array; build a complex one: `z = x + 1j * z.imag`

error: `z.real` is a property, so a change to what it gives would be lost
 --> main.byn:9:5
  |
9 |     z.real[0] = 1.0
  |     ^^^^^^^^^ a new value on every read
  = note: name the value first, `value = z.real`, then change `value`

error: `z.imag` is a property, so a change to what it gives would be lost
  --> main.byn:10:5
   |
10 |     z.imag[:] = 0.0
   |     ^^^^^^^^^ a new value on every read
   = note: name the value first, `value = z.imag`, then change `value`

error: `z.real` is a property, so a change to what it gives would be lost
  --> main.byn:11:5
   |
11 |     z.real.fill(2.0)
   |     ^^^^^^ a new value on every read
   = note: name the value first, `value = z.real`, then change `value`

error: `z.imag` is a property, so a change to what it gives would be lost
  --> main.byn:12:10
   |
12 |     bump(z.imag)
   |          ^^^^^^ a new value on every read
   = note: name the value first, `value = z.imag`, then change `value`

error: `real` is a property, read without parentheses
  --> main.byn:13:9
   |
13 |     a = z.real()
   |         ^^^^^^^^ called as a method
   = note: write `.real`, not `.real()`

error: `conjugate` takes no arguments
  --> main.byn:14:9
   |
14 |     b = z.conjugate(1)
   |         ^^^^^^^^^^^^^^ arguments given

error: `sum` with these arguments is not built yet for `Array[complex128, 2]`
  --> main.byn:16:9
   |
16 |     c = m.sum(axis=(0, 1))
   |         ^^^^^^^^^^^^^^^^^^ complex numbers
   = note: one axis of an `Array` of rank 2 or 3 is, `z.sum(axis=0)`; for anything else take it of each part, `z.real.sum(...)` and `z.imag.sum(...)`

error: `mean` of `Fixed[complex64, (2,)]` is not built yet
  --> main.byn:17:9
   |
17 |     d = Fixed[complex64, (2,)].zeros().mean()
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ complex numbers
   = note: it is built for an `Array` of rank 1, 2 or 3";
    assert_eq!(check_one(program), expected);
}
