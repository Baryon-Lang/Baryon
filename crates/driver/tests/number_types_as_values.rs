//! A number type passed to a standard-library function (decision 0096, amendment of 2026-12-23,
//! roadmap 1.7.46), end to end: a library file of the test's own, under `<std>/`, has `pixel`
//! with an overload for each of three types and `depth` with one, and a program names the type
//! it wants. The rendered diagnostics are compared in full.
//!
//! The library file takes the name `subprocess`, a public module no other library file
//! imports, so the program can import it (as in `generic_function_values.rs`).
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::{Profile, Session};

/// The library file: `pixel` gives a value of the type named, a method does the same, and
/// `depth` takes one type only.
const LIBRARY: &str = "\
def pixel(value: int, dtype: type[u8]) -> u8:
    return u8(value)


def pixel(value: int, dtype: type[u16]) -> u16:
    return u16(value) * 257


def pixel(value: int, dtype: type[f32]) -> f32:
    return f32(value) / 255


def depth(dtype: type[i64]) -> int:
    return 64


class Picture(Struct):
    value: int

    def first(self, dtype: type[u8]) -> u8:
        return pixel(self.value, u8)

    def first(self, dtype: type[u16]) -> u16:
        return pixel(self.value, u16)
";

/// A package of [`LIBRARY`] and `program`, and its check: the rendered diagnostics joined by
/// blank lines, empty when there are none, or the reason a file could not be added.
fn session(program: &str) -> (Session, String) {
    let mut session = Session::new();
    for (path, text) in [("<std>/subprocess.byn", LIBRARY), ("main.byn", program)] {
        if let Err(error) = session.add_file(path, text) {
            return (session, error.to_string());
        }
    }
    let errors = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n");
    (session, errors)
}

/// The type named picks the overload, by position and by keyword, of a function and of a
/// method, and `int` is `i64`; the annotations show which overload each call took, and the
/// program compiles.
#[test]
fn a_number_type_picks_its_overload() {
    let (session, errors) = session(
        "\
from subprocess import Picture, depth, pixel


def main():
    byte: u8 = pixel(3, u8)
    wide: u16 = pixel(3, u16)
    part: f32 = pixel(3, dtype=f32)
    picture = Picture(3)
    first: u8 = picture.first(u8)
    second: u16 = picture.first(dtype=u16)
    print(byte, wide, part, first, second, depth(int), depth(i64))
",
    );
    assert_eq!(errors, "");
    let module = session
        .compile(None, Profile::Debug)
        .unwrap_or_else(|errors| format!("{errors:?}"));
    assert!(module.contains("define"), "{module}");
}

/// A number type with no overload is an error where it is written, and so are `bool` and `str`,
/// which are not number types.
#[test]
fn other_types_are_refused() {
    let (_, errors) = session(
        "\
from subprocess import depth, pixel


def main():
    print(pixel(3, f64))
    print(pixel(3, bool))
    print(depth(u8))
    print(depth(str))
",
    );
    assert_eq!(errors, REFUSED);
}

/// What [`other_types_are_refused`] reports.
const REFUSED: &str = "\
error: no overload of `pixel` takes these arguments
 --> main.byn:5:11
  |
5 |     print(pixel(3, f64))
  |           ^^^^^^^^^^^^^ no overload fits
  = note: `dtype` takes `type[u8]` or `type[u16]` or `type[f32]`, found `type[f64]`; the overloads are `def pixel(value: int, dtype: type[u8]) -> u8`, \
`def pixel(value: int, dtype: type[u16]) -> u16`, \
`def pixel(value: int, dtype: type[f32]) -> f32`

error: no overload of `pixel` takes these arguments
 --> main.byn:6:11
  |
6 |     print(pixel(3, bool))
  |           ^^^^^^^^^^^^^^ no overload fits
  = note: `dtype` takes `type[u8]` or `type[u16]` or `type[f32]`, found `type[bool]`; the overloads are `def pixel(value: int, dtype: type[u8]) -> u8`, \
`def pixel(value: int, dtype: type[u16]) -> u16`, \
`def pixel(value: int, dtype: type[f32]) -> f32`

error: `dtype` has type `type[i64]`, found `type[u8]`
 --> main.byn:7:17
  |
7 |     print(depth(u8))
  |                 ^^ type `type[u8]`

error: `dtype` has type `type[i64]`, found `type[str]`
 --> main.byn:8:17
  |
8 |     print(depth(str))
  |                 ^^^ type `type[str]`";
