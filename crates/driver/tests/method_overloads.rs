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
   = note: the overloads are `def __init__(self, *, ra: f64 | None = None, l: f64 | None = None)`, `def __init__(self, first: f64 | None)`"
    );
}

/// Two functions of a class clash when every parameter has the same type. A method and a
/// function of the class clash when the parameters after the first do, since a call through a
/// value puts the value first and could mean either.
#[test]
fn functions_of_a_class_clash_when_every_parameter_agrees() {
    let program = r"
class Image(Struct):
    width: int

    def make(width: int) -> Image:
        return Image(width)

    def make(side: int) -> Image:
        return Image(side)

    def scaled(self, by: int) -> int:
        return self.width * by

    def scaled(width: int, by: int) -> int:
        return width * by


def main():
    print(Image(1).width)
";
    assert_eq!(
        check(program),
        r"error: `Image` defines `make` twice with the same parameter types
 --> main.byn:7:9
  |
7 |     def make(side: int) -> Image:
  |         ^^^^ defined again
 ::: main.byn:4:9
  |
4 |     def make(width: int) -> Image:
  |         ---- first here
  = note: each definition of a method takes different parameter types, so the compiler can pick one by its arguments (decision 0086)

error: `Image` defines `scaled` twice with the same parameter types
  --> main.byn:13:9
   |
13 |     def scaled(width: int, by: int) -> int:
   |         ^^^^^^ defined again
  ::: main.byn:10:9
   |
10 |     def scaled(self, by: int) -> int:
   |         ------ first here
   = note: each definition of a method takes different parameter types, so the compiler can pick one by its arguments (decision 0086)"
    );
}
