//! Python's everyday built-ins built and run (roadmap 1.13.13): `enumerate`, `zip` and
//! `reversed` in loops and comprehensions. Each program prints what CPython prints for the same
//! program, with `Array(...)` read as `list(...)`.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// `enumerate` with and without a start, `zip` stopping at its shortest sequence, and
/// `reversed` of a list, an array, a tuple and `range` with positive and negative steps,
/// nested in each other, over `str`s that the loop borrows, and in comprehensions.
#[test]
fn enumerate_zip_and_reversed_build_and_run() {
    let program = r#"
def main():
    counts = [3, 1, 2]
    names = ["argon", "neon", "xenon"]
    masses = Array([39.948, 20.180, 131.29, 4.0026])
    for i, name in enumerate(names, start=1):
        print(i, name)
    for count, mass in zip(counts, masses):
        print(count, mass)
    for k in reversed(range(1, 10, 3)):
        print(k)
    for k in reversed(range(10, 0, -4)):
        print(k)
    for k in reversed(range(0)):
        print("never")
    for name in reversed(names):
        print(name)
    for i, (name, letter) in enumerate(zip(names, "xy")):
        print(i, name, letter)
    print([pair for pair in zip(counts, reversed(masses))])
    print([i * c for i, c in enumerate(counts, 10)])
    for item in reversed((1, 2, 3)):
        print(item)
    for e in enumerate(counts):
        print(e)
"#;
    let directory = package("builtins-iterators", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "1 argon\n2 neon\n3 xenon\n3 39.948\n1 20.18\n2 131.29\n7\n4\n1\n2\n6\n10\nxenon\nneon\nargon\n0 argon x\n1 neon y\n[(3, 4.0026), (1, 131.29), (2, 20.18)]\n[30, 11, 24]\n3\n2\n1\n(0, 3)\n(1, 1)\n(2, 2)\n"
    );
}

/// `range` with a step known only at run time inside `enumerate`, `zip` and `reversed`: up,
/// down, empty, of small integer types whose numbers pass their largest value when counted, and
/// at the ends of `int` (roadmap 1.7.55).
#[test]
fn a_run_time_step_is_walked_by_position() {
    let program = r#"
def walk(first: int, stop: int, step: int):
    print([(i, n) for i, n in enumerate(range(first, stop, step))])
    print([(n, c.copy()) for n, c in zip(reversed(range(first, stop, step)), "abcd")])


def total(first: i8, stop: i8, step: i8) -> tuple[int, int]:
    count, sum = 0, 0
    for n in reversed(range(first, stop, step)):
        count += 1
        sum += int(n)
    return count, sum


def down(first: u8, stop: u8, step: u8) -> list[int]:
    return [int(n) for n in reversed(range(first, stop, step))]


def main():
    walk(0, 10, 3)
    walk(10, 0, -4)
    walk(3, 3, 1)
    walk(0, 5, -1)
    print(total(-100, 100, 1), total(100, -100, -3), total(127, -128, -128))
    print(down(0, 255, 100))
    largest = 9223372036854775807
    print([n for n in reversed(range(-largest - 1, largest, largest))])
    walk(largest, -largest - 1, -largest - 1)
"#;
    let expected = "[(0, 0), (1, 3), (2, 6), (3, 9)]\n[(9, 'a'), (6, 'b'), (3, 'c'), (0, 'd')]\n\
                    [(0, 10), (1, 6), (2, 2)]\n[(2, 'a'), (6, 'b'), (10, 'c')]\n[]\n[]\n[]\n[]\n\
                    (200, -100) (67, 67) (2, 126)\n[200, 100, 0]\n\
                    [9223372036854775806, -1, -9223372036854775808]\n\
                    [(0, 9223372036854775807), (1, -1)]\n\
                    [(-1, 'a'), (9223372036854775807, 'b')]\n";
    prints("builtins-run-time-step", program, expected).unwrap();
}

/// A step that is zero when the program runs panics where a plain loop does.
#[test]
fn a_run_time_step_of_zero_panics() {
    let program = "\
def walk(step: int):
    for i, n in enumerate(range(0, 9, step)):
        print(i, n)


def main():
    walk(0)
";
    let directory = package("builtins-zero-step", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran),
        "panic: `range` step is zero\n  --> main.byn:2:39\n"
    );
}

/// `reversed` of a `str` gives its characters from the last, whatever their length in bytes, of
/// a variable, a literal and a computed text, alone and in `enumerate` and `zip`.
#[test]
fn reversed_reads_a_text_from_its_end() {
    let program = r#"
def main():
    for c in reversed("naïve ☃"):
        print(c, end="|")
    print()
    word = "stressed"
    print([c.copy() for c in reversed(word)])
    for i, c in enumerate(reversed(word), 3):
        if c == "e":
            break
        print(i, c)
    print([a + b for a, b in zip(word, reversed(word))])
    for c in reversed(""):
        print("never", c)
    for c in reversed(f"{word[:2]}!"):
        print(c)
    print(word)
"#;
    let expected = "☃| |e|v|ï|a|n|\n['d', 'e', 's', 's', 'e', 'r', 't', 's']\n3 d\n\
                    ['sd', 'te', 'rs', 'es', 'se', 'sr', 'et', 'ds']\n!\nt\ns\nstressed\n";
    prints("builtins-reversed-text", program, expected).unwrap();
}
