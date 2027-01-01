//! Methods and `__init__` defined more than once (roadmap 1.7.27, decision 0086): each call
//! picks the definition its arguments fit, by decision 0067's rules, and a call that fits none
//! or two is an error listing them. The rendered diagnostics are compared in full.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `text` as a one-file package and returns every diagnostic, rendered and joined by blank
/// lines. An empty string means the package is clean.
fn check(text: &str) -> String {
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

/// The class `Time` that the tests call: two constructors, one taking text and raising, and
/// a method for a number of days and one for a label.
const TIME: &str = r#"
class BadTime(Exception):
    pass


class Time(Struct):
    jd: f64

    def __init__(self, text: str) -> Raises[None, BadTime]:
        if text != "J2000":
            raise BadTime()
        self.jd = 2451545.0

    def __init__(self, jd: f64, offset: f64 = 0.0):
        self.jd = jd + offset

    def later(self, days: f64) -> Time:
        return Time(self.jd + days)

    def later(self, label: str) -> str:
        return label.copy()
"#;

/// Calls that pick each definition: by type, with a default left out, by keyword, with an
/// integer literal taken as an `f64`, and through the class.
#[test]
fn each_call_picks_the_definition_it_fits() {
    let program = format!(
        "{TIME}
def main():
    a = Time(2451545.5)
    b = Time(2451545, offset=0.5)
    c: Time = a.later(1)
    d: str = a.later(\"tomorrow\")
    e = Time.later(b, 2.0)
    try:
        f = Time(\"J2000\")
        print(f.jd)
    except BadTime:
        print(\"bad\")
    print(c.jd, d, e.jd)
"
    );
    assert_eq!(check(&program), "");
}

/// A call no definition takes, and a constructor call through text whose error is not
/// handled: the error is the chosen constructor's.
#[test]
fn a_call_that_fits_none_lists_every_definition() {
    let program = format!(
        "{TIME}
def main():
    a = Time(1.0)
    b = a.later(True, 2)
    c = Time(\"J2000\")
"
    );
    assert_eq!(
        check(&program),
        r#"error: no overload of `later` takes these arguments
  --> main.byn:24:9
   |
24 |     b = a.later(True, 2)
   |         ^^^^^^^^^^^^^^^^ no overload fits
   = note: the overloads are `def later(self, days: f64) -> Time`, `def later(self, label: str) -> str`

error: `Time` can fail with `BadTime`, which is not handled here
  --> main.byn:25:9
   |
25 |     c = Time("J2000")
   |         ^^^^^^^^^^^^^ can fail with `BadTime`
   = note: catch it with `try:` and `except BadTime:`, or let it pass on by declaring `-> Raises[None, BadTime]`"#
    );
}

/// A concrete definition is chosen before a generic one, which takes what no concrete one
/// does; two generic definitions a call fits equally well are an error.
#[test]
fn a_call_that_fits_two_equally_is_an_error() {
    let program = r"
class Scale(Struct):
    k: f64

    def times[T: Number](self, x: T) -> f64:
        return self.k

    def times(self, x: f64) -> f64:
        return self.k * x

    def times[U: Float](self, x: U, y: U) -> f64:
        return self.k

    def times[V: Number](self, x: V, y: V) -> f64:
        return self.k


def main():
    s = Scale(2.0)
    n: i32 = 3
    print(s.times(3.0), s.times(3), s.times(n))
    print(s.times(1.0, 2.0))
";
    assert_eq!(
        check(program),
        r"error: this call of `times` fits more than one overload
  --> main.byn:21:11
   |
21 |     print(s.times(1.0, 2.0))
   |           ^^^^^^^^^^^^^^^^^ ambiguous call
   = note: the overloads are `def times[U: Float](self, x: U, y: U) -> f64`, `def times[V: Number](self, x: V, y: V) -> f64`"
    );
}

/// A trait method is implemented by the definition with the trait's signature, wherever it
/// stands among the others; with none, the error names the first.
#[test]
fn a_trait_takes_the_definition_with_its_signature() {
    let program = r"
class Scaled(Protocol):
    def scaled(self, k: f64) -> f64: ...


class Square(Struct, Scaled):
    side: f64

    def scaled(self, k: str) -> f64:
        return self.side

    def scaled(self, k: f64) -> f64:
        return self.side * k


class Disc(Struct, Scaled):
    radius: f64

    def scaled(self, k: str) -> f64:
        return self.radius

    def scaled(self, k: int) -> f64:
        return self.radius


def main():
    print(Square(1.0).scaled(2.0))
";
    assert_eq!(
        check(program),
        r"error: `Disc.scaled` does not match `scaled` in the trait `Scaled`
  --> main.byn:15:20
   |
15 | class Disc(Struct, Scaled):
   |                    ^^^^^^ the trait is named here
  ::: main.byn:18:9
   |
18 |     def scaled(self, k: str) -> f64:
   |         ------ defined here
   = note: `Scaled` lists `def scaled(self, k: f64) -> f64`
   = note: `Disc` defines `def scaled(self, k: str) -> f64`"
    );
}

/// A definition whose parameters stand after `*` takes none in order, so a call in order picks
/// the other one even where both have parameters of the same type; a call that names them picks
/// it (issue #2085).
#[test]
fn a_keyword_only_definition_takes_no_argument_in_order() {
    let place = r#"
class Place(Struct):
    lon: f64

    def __init__(self, *, ra: f64 | None = None, l: f64 | None = None):
        self.lon = 0.0

    def __init__(self, first: f64 | None):
        self.lon = 1.0

    def moved(self, *, by: f64) -> str:
        return f"{by}"

    def moved(self, to: f64 | None) -> f64:
        return self.lon
"#;
    let program = format!(
        "{place}

def main():
    x: f64 | None = 2.0
    a = Place(x)
    b = Place(ra=x)
    c: f64 = a.moved(1.0)
    d: str = b.moved(by=1.0)
    print(c, d)
"
    );
    assert_eq!(check(&program), "");
    let program = format!("{place}\n\ndef main():\n    print(Place(1.0, 2.0).lon)\n");
    assert_eq!(
        check(&program),
        r"error: no overload of `Place` takes these arguments
  --> main.byn:18:11
   |
18 |     print(Place(1.0, 2.0).lon)
   |           ^^^^^^^^^^^^^^^ no overload fits
   = note: `ra` and `l` stand after `*` in the definition: if you mean them, write `Place(ra=1.0, l=2.0)`"
    );
}

/// The number literals of a tuple or a list written out in a call each take the nearest type,
/// as they do outside one, and a display no definition takes at its nearest is ambiguous (roadmap
/// 1.9.2160). A variable is no literal, so it is not converted, nor is an operator's operand.
#[test]
fn literals_in_a_tuple_or_list_take_the_nearest_type() {
    let place = r#"
class Place(Struct):
    kind: str

    def __init__(self, at: tuple[f64, f64]):
        self.kind = "floats"

    def __init__(self, at: tuple[complex, complex]):
        self.kind = "complexes"

    def __init__(self, at: list[tuple[str, f64]]):
        self.kind = "named"


class Mixed(Struct):
    def __init__(self, at: tuple[f64, complex]):
        pass

    def __init__(self, at: tuple[complex, f64]):
        pass


class Offset(Struct):
    at: f64

    def __add__(self, other: tuple[f64, int]) -> f64:
        return self.at + other[0]

    def __add__(self, other: f64) -> f64:
        return self.at + other
"#;
    let program = format!(
        "{place}

def main():
    print(Place((30, 40)).kind, Place((1, 2j)).kind, Place([(\"a\", 1)]).kind)
"
    );
    assert_eq!(check(&program), "");
    let program = format!(
        "{place}

def main():
    n = 30
    Mixed((1, 2))
    Place((n, 40))
    print(Offset(1.0) + (1, 2))
"
    );
    assert_eq!(
        check(&program),
        r"error: this call of `Mixed` fits more than one overload
  --> main.byn:34:5
   |
34 |     Mixed((1, 2))
   |     ^^^^^^^^^^^^^ ambiguous call
   = note: the overloads are `def __init__(self, at: tuple[f64, complex])`, `def __init__(self, at: tuple[complex, f64])`

error: no overload of `Place` takes these arguments
  --> main.byn:35:5
   |
35 |     Place((n, 40))
   |     ^^^^^^^^^^^^^^ no overload fits
   = note: the overloads are `def __init__(self, at: tuple[f64, f64])`, `def __init__(self, at: tuple[complex, complex])`, `def __init__(self, at: list[tuple[str, f64]])`

error: `+` cannot combine `Offset` and `tuple[i64, i64]`
  --> main.byn:36:11
   |
36 |     print(Offset(1.0) + (1, 2))
   |           ^^^^^^^^^^^^^^^^^^^^ no such operation
   = note: `Offset` defines no `__add__` that takes `tuple[i64, i64]`"
    );
}

/// A literal the held type cannot hold, `300` for a `u8 | None`, and a variable of another number
/// type still fit no overload: only a literal climbs (roadmap 1.9.2163).
#[test]
fn only_a_literal_that_fits_climbs_into_an_optional() {
    let program = "
class Reader(Struct):
    width: int

    def show(self, x: int, level: u8 | None = None) -> None:
        print(x)

    def show(self, x: str, low: f64 | None = None) -> None:
        print(x)


def main():
    reader = Reader(1)
    whole = 2
    reader.show(1, 255)
    reader.show(1, 300)
    reader.show(\"a\", whole)
";
    let overloads = "the overloads are `def show(self, x: int, level: u8 | None = None) -> None`, \
                     `def show(self, x: str, low: f64 | None = None) -> None`";
    assert_eq!(
        check(program),
        format!(
            "\
error: no overload of `show` takes these arguments
  --> main.byn:15:5
   |
15 |     reader.show(1, 300)
   |     ^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: {overloads}

error: no overload of `show` takes these arguments
  --> main.byn:16:5
   |
16 |     reader.show(\"a\", whole)
   |     ^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `low` takes `u8 | None` or `f64 | None`, found `i64`; convert it: `f64(whole)`"
        )
    );
}

/// A whole number where overloads take a complex number or a float is told to become a float,
/// whichever overload is written first.
#[test]
fn a_whole_number_is_told_to_become_a_float_before_a_complex_number() {
    let program = "
class Meter(Struct):
    width: int

    def show(self, x: complex, y: f64) -> str:
        return \"complex\"

    def show(self, x: f64, y: f64) -> f64:
        return x + y


def main():
    n = 2
    Meter(1).show(n, 1.0)
";
    assert_eq!(
        check(program),
        "\
error: no overload of `show` takes these arguments
  --> main.byn:13:5
   |
13 |     Meter(1).show(n, 1.0)
   |     ^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `x` takes `complex128` or `f64`, found `i64`; convert it: `f64(n)`"
    );
}
