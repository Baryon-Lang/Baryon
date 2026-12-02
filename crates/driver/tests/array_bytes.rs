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
    let program = r"
def main() -> None:
    raw = Array([1.5, 2.5]).tobytes()
    values = Array.frombuffer(raw)
    small: Array[i16, 1] = Array.frombuffer(raw, offset=8)
    first = Array.frombuffer(raw, dtype=f32, count=1)
    print(values[0] + f64(small[0]) + f64(first[0]), len(raw))
";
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
   = note: an array of `str` has `len`, indexing, slices, masks, comparisons, `in`, `for` loops, `print`, `str` and the methods `copy`, `unique`, `nunique`, `argsort`, `min` and `max`; the rest is roadmap idea I.60"#
    );
}

/// Wrong arguments name what each call takes.
#[test]
fn wrong_arguments_are_explained() {
    let program = r"
def main() -> None:
    raw = Array.zeros(8, dtype=u8)
    a = Array.frombuffer()
    b = Array.frombuffer(raw, f64, 1, 0, 2)
    c = Array.frombuffer(raw, f64, like=3)
    d = Array.frombuffer(raw, f64, count=1.5)
    e = raw.tobytes(1)
";
    assert_eq!(
        check_one(program),
        r"error: `Array.frombuffer` takes bytes and an optional `dtype`, `count` and `offset`
 --> main.byn:3:9
  |
3 |     a = Array.frombuffer()
  |         ^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.frombuffer(data, f64)` or `Array.frombuffer(data, f32, count=1024, offset=8192)`

error: `Array.frombuffer` takes bytes and an optional `dtype`, `count` and `offset`
 --> main.byn:4:9
  |
4 |     b = Array.frombuffer(raw, f64, 1, 0, 2)
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.frombuffer(data, f64)` or `Array.frombuffer(data, f32, count=1024, offset=8192)`

error: `Array.frombuffer` takes bytes and an optional `dtype`, `count` and `offset`
 --> main.byn:5:9
  |
5 |     c = Array.frombuffer(raw, f64, like=3)
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.frombuffer(data, f64)` or `Array.frombuffer(data, f32, count=1024, offset=8192)`

error: expected `i64`, found `f64`
 --> main.byn:6:42
  |
6 |     d = Array.frombuffer(raw, f64, count=1.5)
  |                                          ^^^ a count is `i64`

error: `tobytes` takes no arguments
 --> main.byn:7:9
  |
7 |     e = raw.tobytes(1)
  |         ^^^^^^^^^^^^^^ wrong arguments
  = note: it gives the array's elements as bytes, `raw = a.tobytes()`"
    );
}
