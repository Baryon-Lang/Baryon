//! Checks compiler pass 15 asked for, end to end through the type checker: a type parameter's
//! value where an array or data frame method needs a number, a `bool` or an array, the S47
//! family in library calls. A `clip` bound, a value stored through a mask and a frame's row
//! index (roadmap 1.9.444, S49) gave wrong answers or failed in clang; an item of
//! `Array.concatenate` stopped the compiler (1.9.445, S50); `head(n)`, `tail(n)` and
//! `sort_values(ascending=)` gave messages about the backend (1.9.446). Each is now one error
//! with a hint to give the value the type needed. So are two forms the pass's low items named
//! (1.9.448): `T(y)` with `y` of an unbounded type parameter, which stopped in the backend, and a
//! loop over a tuple holding a `T` beside another type, which said "bug in baryon".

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

/// The frame the data frame forms index: three rows of `Trade`.
const FRAME: &str = r"
class Trade(Struct):
    price: f64
    volume: i64


def frame() -> DataFrame[Trade]:
    return DataFrame([Trade(3.5, 10), Trade(1.5, 20), Trade(2.5, 30)])

";

/// The full message for a `clip` bound (S49: a `u64` holding 2**64 - 1 was read as -1).
#[test]
fn a_type_parameter_value_is_no_clip_bound() {
    let program = r"
def clipped[T](lo: T) -> None:
    a = Array([1, 5, 9])
    print(a.clip(lo, 8))


def main() -> None:
    clipped(2)
";
    assert_eq!(
        check_one(program),
        "\
error: a bound of `clip` is a whole number or a float, found `T`
 --> main.byn:3:18
  |
3 |     print(a.clip(lo, 8))
  |                  ^^ not a number
  = note: a type parameter may stand for another type; give this value the type `i64`"
    );
}

/// The full message for an array joined with `Array.concatenate` (S50: the compiler panicked
/// in lowering for every instance).
#[test]
fn a_type_parameter_value_is_not_joined() {
    let program = r"
def joined[T](a: T) -> None:
    print(Array.concatenate([a, Array([3.0])]))


def main() -> None:
    joined(Array([1.0, 2.0]))
";
    assert_eq!(
        check_one(program),
        "\
error: `Array.concatenate` joins arrays of numbers or `bool`s, found `T`
 --> main.byn:2:30
  |
2 |     print(Array.concatenate([a, Array([3.0])]))
  |                              ^ not joined"
    );
}

/// Each form with a type parameter's value, and the first line of its one error.
const POSITIONS: [(&str, &str); 6] = [
    (
        r"
def f[T](v: T) -> None:
    a = Array([-1.0, 5.0, -9.0])
    a[a < 0.0] = v
    print(a)


def main() -> None:
    f(0.5)
",
        "error: the chosen elements take one `f64` or an `Array[f64, 1]`, found `T`",
    ),
    (
        r"
def f[T](i: T) -> None:
    print(frame()[i])


def main() -> None:
    f(1)
",
        "error: a `DataFrame` is indexed by a column's name, a row's number, a mask or a slice, \
         found `T`",
    ),
    (
        r#"
def f[T](name: T) -> None:
    print(frame()[name])


def main() -> None:
    f("price")
"#,
        "error: a `DataFrame` is indexed by a column's name, a row's number, a mask or a slice, \
         found `T`",
    ),
    (
        r"
def f[T](n: T) -> None:
    print(frame().head(n))


def main() -> None:
    f(2)
",
        "error: `head` takes a number of rows, found `T`",
    ),
    (
        r"
def f[T](n: T) -> None:
    print(frame().tail(n=n))


def main() -> None:
    f(2)
",
        "error: `tail` takes a number of rows, found `T`",
    ),
    (
        r#"
def f[T](up: T) -> None:
    print(frame().sort_values("price", ascending=up))


def main() -> None:
    f(True)
"#,
        "error: `ascending` is `True` or `False`, found `T`",
    ),
];

/// Every other form is one error, named for what the method needs.
#[test]
fn each_library_position_is_one_error() {
    for (program, first) in POSITIONS {
        let report = check_one(&format!("{FRAME}{}", program.trim_start()));
        assert_eq!(report.lines().next(), Some(first), "{report}");
        assert_eq!(report.matches("error:").count(), 1, "{report}");
    }
}

/// The same calls with values of the types they need still check clean.
#[test]
fn the_right_forms_still_check_clean() {
    let program = r#"
def main() -> None:
    a = Array([1, 5, 9])
    b = Array([-1.0, 5.0, -9.0])
    b[b < 0.0] = 0.5
    print(a.clip(2, 8), b, Array.concatenate([b, Array([3.0])]))
    df = frame()
    print(df[1], df["price"], df.head(2), df.tail(n=1))
    print(df.sort_values("price", ascending=False))
"#;
    assert_eq!(check_one(&format!("{FRAME}{}", program.trim_start())), "");
}

/// The full message for `T(y)` with `y` of an unbounded type parameter (roadmap 1.9.448): an
/// instance that made `U` text, a list or a struct stopped in the backend.
#[test]
fn an_unbounded_type_parameter_value_is_not_converted() {
    let program = r"
def conv[T: Float, U](x: T, y: U) -> T:
    return T(y)


def main() -> None:
    print(conv(1.5, 2))
";
    assert_eq!(
        check_one(program),
        "\
error: `T(...)` converts a real number, found `U`
 --> main.byn:2:14
  |
2 |     return T(y)
  |              ^ not a real number
  = note: a type parameter may stand for text or a list; bound it by `Number` or `Float`"
    );
    let bounded = program.replace("U](", "U: Number](");
    assert_eq!(check_one(&bounded), "");
}

/// The full message for a loop over a tuple holding a `T` beside an `i64` (roadmap 1.9.448):
/// lowering said "a borrowed value of type `T` would be read as `unknown`, which is a bug in
/// baryon".
#[test]
fn a_loop_over_a_tuple_holding_a_type_parameter_value_is_mixed() {
    let program = r"
def each[T](x: Owned[T]) -> None:
    for v in (x, 1):
        print(v)


def main() -> None:
    each(7)
";
    assert_eq!(
        check_one(program),
        "\
error: a loop over a tuple needs items of one type, found `tuple[T, i64]`
 --> main.byn:2:14
  |
2 |     for v in (x, 1):
  |              ^^^^^^ mixed types
  = note: take the items by index, or put values of one type in a list"
    );
}
