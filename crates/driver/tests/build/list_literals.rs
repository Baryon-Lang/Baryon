//! List literals built and run: a literal of constants is copied from a table of them, any
//! other stores each element (roadmap 1.9.74). Either way the list owns a buffer of its own, but
//! for a literal of constants that is only read, which is read in place (roadmap 2.10). One
//! written out on the right of `in` is never made (roadmap 4.2.4.15).

use super::{BARYON, baryon_build, build_runtime, package, stderr};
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

/// Literals of constants that are only read, which are read in place, beside ones of the same
/// numbers that are changed, moved, returned, stored or lent to be changed, which must own a
/// buffer; each path runs twice, so a write into the constant data would show in the second.
const HANDED_ON: &str = "\
class Box(Struct):
    values: list[int]


def coefficient(at: int) -> f64:
    table = [0.5, 1.5, 2.5, 3.5]
    return table[at]


def total(values: list[int]) -> int:
    found = 0
    for value in values:
        found += value
    return found


def double(values: InOut[list[int]]):
    for i in range(len(values)):
        values[i] *= 2


def keep(values: Owned[list[int]]) -> list[int]:
    values.append(100)
    return values


def renewed(values: Owned[list[int]]) -> int:
    print(values)
    values = [7, 8, 9]
    return values[1]


def made() -> list[int]:
    values = [1, 2, 3]
    return values


def chosen(flag: bool) -> int:
    if flag:
        values = [1, 2, 3]
    else:
        values = [4, 5]
    return values[1]


def main():
    print(coefficient(0), coefficient(1), coefficient(3))
    for _ in range(2):
        read = [1, 2, 3]
        print(total(read), len(read), read[1:], 2 in read, read)
        doubled = [1, 2, 3]
        double(doubled)
        print(doubled)
        kept = [1, 2, 3]
        print(keep(kept))
        boxed = [1, 2, 3]
        box = Box(boxed)
        box.values[0] = 50
        print(box.values)
        whole = [1, 2, 3]
        other = whole.copy()
        other[0] = 60
        print(whole, other, Array(whole) + 1)
        nested = [[1, 2, 3], [4, 5, 6]]
        nested[1][0] = 70
        print(nested)
        grown = made()
        grown.append(80)
        print(grown, made())
    given = [1, 2, 3]
    print(renewed(given), chosen(True), chosen(False))
    weights = [1, 2, 3, 4]
    sums = Array.zeros(4, dtype=int)
    for i in prange(4):
        sums[i] = weights[i] * weights[3 - i]
    print(sums)
";

/// What Python prints for [`HANDED_ON`], with `Array` read as `np.array`.
const HANDED_ON_PRINTS: &str = "\
0.5 1.5 3.5
6 3 [2, 3] True [1, 2, 3]
[2, 4, 6]
[1, 2, 3, 100]
[50, 2, 3]
[1, 2, 3] [60, 2, 3] [2 3 4]
[[1, 2, 3], [70, 5, 6]]
[1, 2, 3, 80] [1, 2, 3]
6 3 [2, 3] True [1, 2, 3]
[2, 4, 6]
[1, 2, 3, 100]
[50, 2, 3]
[1, 2, 3] [60, 2, 3] [2 3 4]
[[1, 2, 3], [70, 5, 6]]
[1, 2, 3, 80] [1, 2, 3]
[1, 2, 3]
8 2 5
[4 6 6 4]
";

/// Valgrind set to fail on an error or a lost block, when it can run here.
fn valgrind() -> Option<Command> {
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    there.then(|| {
        let mut command = Command::new("valgrind");
        command.args([
            "--quiet",
            "--error-exitcode=99",
            "--leak-check=full",
            "--errors-for-leak-kinds=definite",
            "--show-leak-kinds=definite",
        ]);
        command
    })
}

/// A list read in place gives the same values as one with a buffer, nothing writes to it or
/// frees it, and a list that replaces a parameter's own leaks nothing, in a debug and a release
/// build.
#[test]
fn literals_only_read_share_constant_data_safely() {
    build_runtime();
    let directory = package("list-literals-in-place", &[("main.byn", HANDED_ON)]).unwrap();
    for (mode, name) in [(&[][..], "debug"), (&["--release"][..], "release")] {
        let executable = directory.join(name);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = match valgrind() {
            Some(mut valgrind) => valgrind.arg(&executable).output(),
            None => Command::new(&executable).output(),
        }
        .unwrap();
        assert_eq!(stderr(&ran), "", "{name}");
        assert!(ran.status.success(), "{name}");
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            HANDED_ON_PRINTS,
            "{name}"
        );
    }
}
