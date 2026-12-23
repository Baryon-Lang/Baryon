//! Python's everyday built-in functions, built and run (roadmap 1.7.68 to 1.7.73). Each program
//! prints what CPython prints for the same program, but where a test says it differs.

use super::examples::prints;

/// `str(x)` gives the text `print(x)` writes, for every kind of value (roadmap 1.7.68).
#[test]
fn str_gives_the_text_print_writes() {
    let program = r#"
from pathlib import Path


class Point(Struct):
    x: f64
    y: f64


class Color(Enum):
    RED = 1


def show[T](value: T) -> str:
    return str(value)


def tag(value: i64 | None) -> str:
    return "<" + str(value) + ">"


def names() -> list[str]:
    return ["a", "b"]


def main():
    x = 1.5
    print(str(x) + "!", str(5), str(-0.0), str(1e300), str(1e16), str(0.1 + 0.2))
    print(str(True), str(None), str(2 + 3j), str("text"))
    xs = [1, 2, 3]
    print(str(xs), str(xs[0] * 2), str(names()), str({"a": 1.5}), str((1, "b")))
    print(str(Point(1.0, 2.5)), str(Color.RED), tag(None), tag(3))
    print(len(str(12345)), str(12345)[::-1], "1" in str(10))
    print([str(n) for n in xs], ", ".join([str(n) for n in xs]))
    print(show(2.5), show("q"), show(xs), xs)
    print(str(Array([1.0, 2.0])), str(Path("a/b")), str(f32(0.1)), str(u8(7)))
    text = str(names()[0])
    text += str(len(text))
    print(text)
"#;
    prints(
        "built-ins-str",
        program,
        "1.5! 5 -0.0 1e+300 1e+16 0.30000000000000004\n\
         True None (2+3j) text\n\
         [1, 2, 3] 2 ['a', 'b'] {'a': 1.5} (1, 'b')\n\
         Point(x=1.0, y=2.5) Color.RED <None> <3>\n\
         5 54321 True\n\
         ['1', '2', '3'] 1, 2, 3\n\
         2.5 q [1, 2, 3] [1, 2, 3]\n\
         [1. 2.] a/b 0.1 7\n\
         a1\n",
    )
    .unwrap();
}

/// `str` of a quantity and of a unit names the unit, as `print` does (decision 0078).
#[test]
fn str_of_a_quantity_has_its_unit() {
    let program = "\
from astrobaryon import units as u


def main():
    speed = 3.0 * u.km / u.s
    print(speed)
    print(str(speed), str(u.km))
";
    prints(
        "built-ins-str-units",
        program,
        "3.0 km / s\n3.0 km / s km\n",
    )
    .unwrap();
}
