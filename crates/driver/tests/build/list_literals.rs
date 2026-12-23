//! List literals built and run: a literal of constants is copied from a table of them, any
//! other stores each element (roadmap 1.9.74). Either way the list owns a buffer of its own. One
//! written out on the right of `in` is never made (roadmap 4.2.4.15).

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Literals of integers, floats and `bool`s, which come from tables, and of conversions, `None`
/// and complex numbers, which are stored one by one, print what CPython prints, with `i32(n)`,
/// `u8(n)` and `f32(x)` read as `n` and `x`. A literal run twice, or written twice, makes a new
/// list each time, so changing one leaves the others alone.
#[test]
fn list_literals_build_and_run() {
    let program = r"
def main():
    for round in range(2):
        counts = [3, -1, 4, 1, 5]
        counts.append(9)
        counts[0] = 10 * round
        print(counts)
    print([i32(-7), i32(8)], [u8(255), u8(0)])
    print([0.5, -2.25, 1e300], [f32(0.5), f32(-1.5)])
    print([True, False, True])
    print([1, None, 3], [None, None, 2])
    print([1 + 2j, -0.5j])
    same = [1.5, 2.5]
    again = [1.5, 2.5]
    again[1] = 0.0
    print(same, again)
";
    let directory = package("list-literals", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[0, -1, 4, 1, 5, 9]\n[10, -1, 4, 1, 5, 9]\n[-7, 8] [255, 0]\n\
         [0.5, -2.25, 1e+300] [0.5, -1.5]\n[True, False, True]\n[1, None, 3] [None, None, 2]\n\
         [(1+2j), (-0-0.5j)]\n[1.5, 2.5] [1.5, 0.0]\n"
    );
}

/// A list of `str` prints each text as CPython's `repr` writes it, escaping what
/// `str.isprintable` calls not printable: a line separator, a no-break space and a zero-width
/// joiner, with accents and other scripts written as they are.
#[test]
fn text_in_a_list_escapes_what_python_escapes() {
    let program = "
def main():
    print([\"a\u{2028}b\", \"x\u{a0}y\", \"z\u{200d}\", \"é 中\"])
";
    let directory = package("list-literals-text", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "['a\\u2028b', 'x\\xa0y', 'z\\u200d', 'é 中']\n"
    );
}

/// `x in [a, b, c]`, whose list is never made, answers as `in` on that list kept in a variable:
/// every item is computed first, numbers of two types compare by value, a `nan` equals nothing,
/// and a value that may be `None` is in no list of numbers. Text items that are computed still
/// make the list. The output is `CPython`'s, but for a `nan` its list finds by identity.
#[test]
fn a_list_written_out_beside_in_answers_as_a_kept_one() {
    let program = r#"
from math import nan

A: Final = 3


class Color(Enum):
    RED = 1
    BLUE = 2


def seen(x: int) -> int:
    print("item", x)
    return x


def among(code: int) -> bool:
    return code in [A, 9, 12]


def name(s: str) -> bool:
    return s not in ["deg", "rad", "été"]


def main():
    print(among(3), among(4), 2.0 in [1, 2, 3], 2 in [1.5, 2.0], 2.5 in [1, 2])
    print(seen(1) in [seen(2), seen(1), seen(3)])
    print(name("rad"), name("été"), name("m"))
    big: u64 = u64(9223372036854775807) + 9
    small = -1
    narrow: i8 = -1
    print(big in [1, 2], small in [big, 5], narrow in [big, 5], True in [0, 1], "a" in ["b"])
    c = Color.BLUE
    print(c in [Color.RED], c in [Color.RED, Color.BLUE])
    z = 1 + 2j
    print(z in [1 + 2j, 3.0], 3.0 in [z, 3 + 0j], nan in [1.0, nan])
    maybe: int | None = None
    for i in range(3):
        print(maybe in [1, 2])
        maybe = i
    word = f"d{A}"
    print(word in [f"d{A}", "x"], word in ["d2", word])
    print("rad" if A in [1, 3] and "x" not in ["y"] else "no")
"#;
    let directory = package("list-literals-in", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "True False True True False\nitem 1\nitem 2\nitem 1\nitem 3\nTrue\n\
         False False True\nFalse False False True False\nFalse True\nTrue True False\n\
         False\nFalse\nTrue\nTrue True\nrad\n"
    );
}
