//! Checking `Array.frombuffer` and `a.tobytes()` (decision 0036 as amended, roadmap 1.14.6),
//! end to end: programs that misuse them go through the parser, the syntax check, the resolver
//! and the checker, and the rendered diagnostics are compared in full.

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

/// A program that uses both as the reference shows them checks with no diagnostic: the
/// element type comes from `dtype`, from the context, or is `f64`.
#[test]
fn bytes_and_numbers_check() {
    let program = r#"
def main() -> None:
    raw = Array([1.5, 2.5]).tobytes()
    values = Array.frombuffer(raw)
    small: Array[i16, 1] = Array.frombuffer(raw, offset=8)
    first = Array.frombuffer(raw, dtype=f32, count=1)
    field = Array.frombuffer(raw, i32, 1, 4, 8, "big")
    native = Array.frombuffer(raw, u8, stride=2, byteorder="=")
    print(values[0] + f64(small[0]) + f64(first[0]), len(raw), field, native)
"#;
    assert_eq!(check_one(program), "");
}

/// Elements whose bytes cannot be any pattern are refused both ways, and so are bytes that are
/// not an `Array[u8, 1]`.
#[test]
fn unreadable_elements_and_other_sources_are_explained() {
    let program = r#"
class Phase(Enum):
    SOLID = 0
    LIQUID = 1


def main() -> None:
    raw = Array.zeros(8, dtype=u8)
    phases = Array.frombuffer(raw, Phase)
    words = Array.frombuffer(raw, str)
    floats = Array.zeros(8)
    numbers = Array.frombuffer(floats, f64)
    states = Array.fill(3, Phase.SOLID).tobytes()
    names = Array(["a", "b"]).tobytes()
"#;
    assert_eq!(
        check_one(program),
        r#"error: `Array.frombuffer` cannot read elements of type `Phase`
 --> main.byn:8:36
  |
8 |     phases = Array.frombuffer(raw, Phase)
  |                                    ^^^^^ not plain data
  = note: the bytes become the elements as they are, so the element type is a number, a `bool`, a `Fixed` array of them or a `Copy` struct of them, written out

error: `Array.frombuffer` cannot read elements of type `str`
 --> main.byn:9:35
  |
9 |     words = Array.frombuffer(raw, str)
  |                                   ^^^ not plain data
  = note: the bytes become the elements as they are, so the element type is a number, a `bool`, a `Fixed` array of them or a `Copy` struct of them, written out

error: expected `Array[u8, 1]`, found `Array[f64, 1]`
  --> main.byn:11:32
   |
11 |     numbers = Array.frombuffer(floats, f64)
   |                                ^^^^^^ the bytes are `Array[u8, 1]`

error: `tobytes` cannot give the bytes of elements of type `Phase` yet
  --> main.byn:12:14
   |
12 |     states = Array.fill(3, Phase.SOLID).tobytes()
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not plain data
   = note: the elements are a number, a `bool`, a `Fixed` array of them or a `Copy` struct of them

error: the method `tobytes` is not built for an array of `str` yet
  --> main.byn:13:13
   |
13 |     names = Array(["a", "b"]).tobytes()
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^ an array of `str`
   = note: an array of `str` has `len`, `shape`, `size`, `ndim`, indexing, slices, masks, comparisons, `in`, `for` loops, `print`, `str` and the methods `copy`, `unique`, `nunique`, `isin`, `between`, `tolist`, `argsort`, `min`, `max` and `astype`; for any other work, go through the elements: `Array([name.upper() for name in names])`"#
    );
}

/// Wrong arguments name what each call takes.
#[test]
fn wrong_arguments_are_explained() {
    let program = r#"
def main() -> None:
    raw = Array.zeros(8, dtype=u8)
    a = Array.frombuffer()
    b = Array.frombuffer(raw, f64, 1, 0, 2, ">", 3)
    c = Array.frombuffer(raw, f64, like=3)
    d = Array.frombuffer(raw, f64, count=1.5)
    e = raw.tobytes(1)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `Array.frombuffer` takes bytes and an optional `dtype`, `count`, `offset`, `stride` and `byteorder`
 --> main.byn:3:9
  |
3 |     a = Array.frombuffer()
  |         ^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.frombuffer(data, f64)` or `Array.frombuffer(data, f64, offset=8, stride=20, byteorder=">")`

error: `Array.frombuffer` takes bytes and an optional `dtype`, `count`, `offset`, `stride` and `byteorder`
 --> main.byn:4:9
  |
4 |     b = Array.frombuffer(raw, f64, 1, 0, 2, ">", 3)
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.frombuffer(data, f64)` or `Array.frombuffer(data, f64, offset=8, stride=20, byteorder=">")`

error: `Array.frombuffer` takes bytes and an optional `dtype`, `count`, `offset`, `stride` and `byteorder`
 --> main.byn:5:9
  |
5 |     c = Array.frombuffer(raw, f64, like=3)
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.frombuffer(data, f64)` or `Array.frombuffer(data, f64, offset=8, stride=20, byteorder=">")`

error: expected `i64`, found `f64`
 --> main.byn:6:42
  |
6 |     d = Array.frombuffer(raw, f64, count=1.5)
  |                                          ^^^ a count is `i64`
  = note: say how it becomes whole: `int(1.5)` drops the fraction, `round(1.5)` rounds

error: `tobytes` takes no arguments
 --> main.byn:7:9
  |
7 |     e = raw.tobytes(1)
  |         ^^^^^^^^^^^^^^ wrong arguments
  = note: it gives the array's elements as bytes, `raw = a.tobytes()`"#
    );
}

/// A byte order is a string literal that names one, only numbers are turned around, and a
/// stride is a whole number.
#[test]
fn byte_orders_are_explained() {
    let program = r#"
def main() -> None:
    raw = Array.zeros(8, dtype=u8)
    order = ">"
    a = Array.frombuffer(raw, f64, byteorder=order)
    b = Array.frombuffer(raw, f64, byteorder="middle")
    c = Array.frombuffer(raw, bool, byteorder=">")
    d = Array.frombuffer(raw, bool, byteorder="<")
    e = Array.frombuffer(raw, f64, stride=2.0)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `byteorder` is written as a string literal: `"<"`, `">"` or `"="`
 --> main.byn:4:46
  |
4 |     a = Array.frombuffer(raw, f64, byteorder=order)
  |                                              ^^^^^ not a byte order
  = note: `"<"` or `"little"` for little-endian bytes, `">"` or `"big"` for big-endian, `"="` or `"native"` for the machine's own

error: `byteorder` is written as a string literal: `"<"`, `">"` or `"="`
 --> main.byn:5:46
  |
5 |     b = Array.frombuffer(raw, f64, byteorder="middle")
  |                                              ^^^^^^^^ not a byte order
  = note: `"<"` or `"little"` for little-endian bytes, `">"` or `"big"` for big-endian, `"="` or `"native"` for the machine's own

error: `byteorder=">"` cannot turn around elements of type `bool`
 --> main.byn:6:47
  |
6 |     c = Array.frombuffer(raw, bool, byteorder=">")
  |                                               ^^^ not a whole number or a float
  = note: big-endian bytes are read into a whole number or a float type; read a struct's fields one at a time, each with its own `offset` and `stride`

error: expected `i64`, found `f64`
 --> main.byn:8:43
  |
8 |     e = Array.frombuffer(raw, f64, stride=2.0)
  |                                           ^^^ a stride is `i64`
  = note: say how it becomes whole: `int(2.0)` drops the fraction, `round(2.0)` rounds"#
    );
}
