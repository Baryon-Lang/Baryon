//! Methods and `__init__` defined more than once, built and run (decision 0086, roadmap
//! 1.7.27): each call runs the definition its arguments pick, and a trait's generic call runs
//! the one with the trait's signature. The ownership sweep's `build_overloads` site runs an
//! overloaded constructor and method for every kind of value under Valgrind.

use super::examples::prints;
use std::io;

/// `Time` with three constructors, one raising, one with a default left out or given by
/// keyword, and a method for a number of days, an integer and a label, called on an instance
/// and through the class; a generic struct with two constructors, its type argument found or
/// written.
const TIME: &str = "\
class BadTime(Exception):
    pass


class Time(Struct):
    jd: f64
    label: str

    def __init__(self, text: str) -> Raises[None, BadTime]:
        if text == \"J2000\":
            self.jd = 2451545.0
            self.label = \"parsed\"
            return
        raise BadTime()

    def __init__(self, jd: f64):
        self.jd = jd
        self.label = \"number\"

    def __init__(self, jd: f64, offset: f64, label: str = \"pair\"):
        self.jd = jd + offset
        self.label = label.copy()

    def shifted(self, days: f64) -> Time:
        return Time(self.jd + days)

    def shifted(self, days: int) -> Time:
        return Time(self.jd + f64(days) * 10.0)

    def shifted(self, text: str) -> str:
        return f\"{text}:{self.jd}\"


class Box[T: Number](Struct):
    value: T
    note: str

    def __init__(self, value: T):
        self.value = value
        self.note = \"one\"

    def __init__(self, value: T, note: str):
        self.value = value
        self.note = note.copy()


def main():
    a = Time(2451545.5)
    b = Time(2451545, 0.5)
    c = Time(1.0, 2.0, label=\"kw\")
    print(a.jd, a.label, b.jd, b.label, c.jd, c.label)
    try:
        t = Time(\"J2000\")
        print(t.jd, t.label)
        u = Time(\"never\")
        print(u.jd)
    except BadTime:
        print(\"bad time\")
    print(a.shifted(1.5).jd, a.shifted(2).jd, a.shifted(\"at\"))
    print(Time.shifted(a, 0.5).jd)
    print(Box(3).value, Box(2.5, \"two\").note, Box[f32](1).note)
";

/// A trait whose method a struct defines twice, the trait's signature second, called through
/// a generic function; a class function defined twice.
const TRAIT: &str = "\
class Shape(Protocol):
    def scaled(self, k: f64) -> f64: ...


class Square(Struct, Shape):
    side: f64

    def scaled(self, k: str) -> f64:
        return self.side

    def scaled(self, k: f64) -> f64:
        return self.side * k


def area[S: Shape](s: S) -> f64:
    return s.scaled(2.0)


def twice(f: Callable[[f64, f64], f64], x: f64) -> f64:
    return f(x, x)


class Calc(Struct):
    base: f64

    def add(a: f64, b: f64) -> f64:
        return a + b

    def add(a: str, b: str) -> f64:
        return 0.0


def main():
    print(area(Square(3.0)))
    print(Calc.add(1.0, 2.0), Calc.add(\"a\", \"b\"))
";

/// [`TIME`] picks each definition by its arguments.
#[test]
fn overloaded_methods_pick_by_argument_type() {
    let expected = "2451545.5 number 2451545.5 pair 3.0 kw\n2451545.0 parsed\nbad time\n\
                    2451547.0 2451565.5 at:2451545.5\n2451546.0\n3 two one\n";
    prints("overloads-time", TIME, expected).unwrap();
}

/// [`TRAIT`] runs the definition with the trait's signature through the generic call.
#[test]
fn a_trait_call_runs_the_definition_with_its_signature() {
    prints("overloads-trait", TRAIT, "6.0\n3.0 0.0\n").unwrap();
}

/// An integer literal too large for one overload's integer type goes to the next that holds
/// it: `put(300)` beside `put(k: u8)` and `put(k: f64)` runs the `f64` one, and `put(3)` the
/// `u8` one (roadmap 1.9.452).
#[test]
fn a_literal_too_large_for_an_overload_takes_the_next() {
    let program = "\
class C(Struct):
    x: f64

    def put(self, k: u8) -> str:
        return \"u8\"

    def put(self, k: f64) -> str:
        return \"f64\"


def main():
    c = C(1.0)
    print(c.put(300), c.put(3), c.put(-1))
";
    prints("overloads-wide-literal", program, "f64 u8 f64\n").unwrap();
}

/// `__init__`, methods and properties for one receiver type (decision 0087, roadmap 1.7.33):
/// the `__init__` a call's arguments pick decides the struct's type argument, so text builds a
/// `Moment[f64]` and a list of text a `Moment[list[f64]]`; each reads its own `iso` and
/// `shifted`, a method for every receiver runs on both, and a raising `__init__` written for
/// one type raises through the call.
#[test]
fn methods_for_one_receiver_type_run_by_the_value_type() {
    let program = "\
class BadMoment(Exception):
    pass


class Moment[V](Struct):
    jd: V

    def __init__(self: Moment[f64], text: str) -> Raises[None, BadMoment]:
        if text != \"J2000\":
            raise BadMoment()
        self.jd = 2451545.0

    def __init__(self: Moment[list[f64]], texts: list[str]):
        self.jd = [2451545.0 + float(len(text)) for text in texts]

    @property
    def iso(self: Moment[f64]) -> str:
        return f\"one {self.jd}\"

    @property
    def iso(self: Moment[list[f64]]) -> list[str]:
        return [f\"many {jd}\" for jd in self.jd]

    def shifted(self: Moment[f64], days: f64) -> f64:
        return self.jd + days

    def shifted(self: Moment[list[f64]], days: f64) -> list[f64]:
        return [jd + days for jd in self.jd]

    def label(self) -> str:
        return \"moment\"


def main():
    try:
        one = Moment(\"J2000\")
        many = Moment([\"a\", \"bb\"])
        print(one.iso, many.iso)
        print(one.shifted(1.0), many.shifted(0.5))
        print(one.label(), many.label())
        Moment(\"later\")
    except BadMoment:
        print(\"bad moment\")
";
    let expected = "one 2451545.0 ['many 2451546.0', 'many 2451547.0']\n\
                    2451546.0 [2451546.5, 2451547.5]\nmoment moment\nbad moment\n";
    prints("overloads-receivers", program, expected).unwrap();
}

/// A tuple or list of number literals runs the definition nearest to every one of them, with the
/// literals converted, for constructors, methods and a library class (roadmap
/// 1.9.2160).
#[test]
fn literals_in_a_tuple_or_list_are_converted_for_the_chosen_definition() {
    let program = "\
from photutils.aperture import CircularAperture


class Place(Struct):
    text: str

    def __init__(self, at: tuple[f64, f64]):
        self.text = f\"{at[0]} {at[1]}\"

    def __init__(self, at: tuple[complex, complex]):
        self.text = f\"{at[0]} {at[1]}\"

    def __init__(self, at: list[int]):
        self.text = f\"ints {at[0]}\"

    def __init__(self, at: list[f64]):
        self.text = f\"floats {at[0]}\"

    def moved(self, by: tuple[f64, tuple[f64, f64]] | None) -> f64:
        return 0.0 if by is None else by[1][0] / 2.0

    def moved(self, by: str) -> f64:
        return -1.0


def main() -> Raises[None, ValueError]:
    print(Place((30, 40)).text, Place((-30, 4.5)).text, Place((1, 2j)).text)
    print(Place([1, 2]).text, Place([-1.0, 2.0]).text)
    place = Place((0, 0))
    print(place.moved((1, (3, 4))), place.moved(None), place.moved(\"up\"))
    print(CircularAperture((30, 40), r=3).positions)
";
    let expected = "30.0 40.0 -30.0 4.5 (1+0j) 2j\nints 1 floats -1.0\n1.5 0.0 -1.0\n\
                    [[30. 40.]]\n";
    prints("overloads-displays", program, expected).unwrap();
}

/// Functions of a class, which take no `self`, told apart by their first parameter (issue #2186,
/// roadmap 1.9.2121), beside methods of the same name: a call through a value runs a method and
/// one through the class any of them, and a generic class's functions do the same.
#[test]
fn class_functions_are_told_apart_by_their_first_parameter() {
    let program = "\
class Image(Struct):
    width: int

    def make(pixels: Array[u8, 2]) -> Image:
        return Image(pixels.shape[0])

    def make(pixels: Array[u16, 2]) -> Image:
        return Image(10 * pixels.shape[0])

    def of(width: int) -> Image:
        return Image(width)

    def of(name: str, extra: int = 3) -> Image:
        return Image(len(name) + extra)

    def of(self, times: int) -> Image:
        return Image(self.width * times)

    def of(self, name: str) -> Image:
        return Image(self.width * len(name))


class Box[T](Struct):
    held: T

    def of(count: int, held: T) -> Box[T]:
        return Box(held.copy())

    def of(name: str, held: T) -> Box[T]:
        return Box(held.copy())


def main():
    print(Image.make(Array.zeros((4, 5), u8)).width, Image.make(Array.zeros((4, 5), u16)).width)
    image = Image(5)
    print(image.of(6).width, image.of(\"four\").width)
    print(Image.of(7).width, Image.of(\"ab\").width, Image.of(image, 6).width)
    print(Box[str].of(1, \"one\").held, Box[f64].of(\"a\", 2.5).held)
    print(Box.of(1, \"one\").held, Box.of(\"a\", 2.5).held)
";
    let expected = "4 40\n30 20\n7 5 30\none 2.5\none 2.5\n";
    prints("overloads-class-functions", program, expected).unwrap();
}

/// An integer literal fits a parameter that holds an `f64` or `None`, as `-1` for `vmin: f64 |
/// None`, when no overload takes it as it is (roadmap 1.9.2163), up to
/// the held type's limit, and never over an overload that fitted before, the `f64` one or the `int | None`
/// one.
#[test]
fn a_number_literal_fits_an_optional_of_a_wider_number() {
    let program = "\
class Reader(Struct):
    width: int

    def show(self, x: int, low: f64 | None = None, level: u8 | None = None) -> None:
        print(\"int\", x, low, level)

    def show(self, x: str, low: f64 | None = None) -> None:
        print(\"str\", x, low)

    def nearer(self, x: f64 | None) -> str:
        return \"float or None\"

    def nearer(self, x: int | None) -> str:
        return \"int or None\"

    def plain(self, x: u8 | None) -> str:
        return \"byte or None\"

    def plain(self, x: f64) -> str:
        return \"float\"


def main():
    reader = Reader(1)
    reader.show(1, low=-1)
    reader.show(1, 2, level=255)
    reader.show(\"a\", 2)
    reader.show(\"a\", 2.5)
    reader.show(\"a\", None)
    print(reader.nearer(1), reader.nearer(1.5), reader.plain(3), reader.plain(None), sep=\", \")
";
    let expected = "int 1 -1.0 None\nint 1 2.0 255\nstr a 2.0\nstr a 2.5\nstr a None\nint or None, \
                    float or None, float, byte or None\n";
    prints("overloads-optional-literals", program, expected).unwrap();
}

/// Whole numbers beside floats that are not literals make a list of floats, for a method with
/// several forms and for `Array(...)`, at any depth (issue #2777).
#[test]
fn whole_numbers_beside_computed_floats_pick_the_list_of_floats() -> io::Result<()> {
    prints(
        "mixed-list-overloads",
        r#"
import math


class Sorter(Struct):
    def kind(self, x: list[f64], k: int) -> str:
        return f"floats {x}"

    def kind(self, x: list[str], k: int) -> str:
        return f"texts {x}"

    def kind(self, x: list[list[f64]], k: int) -> str:
        return f"rows {x}"

    def maybe(self, x: list[f64] | None = None) -> str:
        return f"maybe {x}"

    def maybe(self, x: str) -> str:
        return x.copy()


def main():
    s = Sorter()
    half = 0.5
    print(s.kind([0, half], 1), s.kind([-1, math.sqrt(4.0), 3], 1))
    print(s.kind([[0, 1], [half, 1]], 1), s.kind(["a"], 1))
    print(s.maybe([0, half * 2.0]), s.maybe(x=[0, 0.5]))
    print(Array([0, half]), Array([[1, half], [2, 3]]).shape)
"#,
        "floats [0.0, 0.5] floats [-1.0, 2.0, 3.0]\n\
         rows [[0.0, 1.0], [0.5, 1.0]] texts ['a']\n\
         maybe [0.0, 1.0] maybe [0.0, 0.5]\n\
         [0.  0.5] (2, 2)\n",
    )
}
