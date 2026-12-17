//! Lists and loops built and run: growing, popping, slicing, copying and membership of lists,
//! lists of owned values, list comprehensions, and `for` loops over lists, strings and
//! structs, each compared with what it prints. A pop from an empty list and a slice past the
//! end are checked by their panic reports, and a loop over a string literal under Valgrind.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// Lists: `append` grows the buffer past its first 4 elements, a display converts its items
/// to the element type, an element can be read from the end and written in place, and
/// `Array(xs)` copies a list, an empty one too, into an array.
#[test]
fn lists_build_and_run() {
    let program = "\
def main():
    squares: list[i64] = []
    for i in range(10):
        squares.append(i * i)
    print(len(squares), squares[0], squares[9], squares[-1])
    weights: list[f64] = [1, 2.5]
    weights.append(4)
    weights[0] = 0.5
    total = Array(weights).sum()
    print(len(weights), weights[0], total, Array(squares).sum())
    empty: list[f32] = []
    print(len(empty), len(Array(empty)))
    flags = [True, False]
    flags.append(True)
    print(flags[2], len(flags))
";
    prints("lists", program, "10 0 81 81\n3 0.5 7.0 285\n0 0\nTrue 3\n").unwrap();
}

/// Lists of values that own memory (roadmap 1.13.3): `str`s, structs holding a `str` and an
/// array, arrays and lists, built by a display or `append`, returned from a function, read by
/// index, and written in place, which drops the element replaced. Dropping a list drops each
/// element; a leak checker such as Valgrind finds nothing lost.
#[test]
fn lists_of_owned_values_build_and_run() {
    let program = r#"
class Sample(Struct):
    name: str
    values: Array[f64, 1]


def names(n: int) -> list[str]:
    result: list[str] = []
    for i in range(n):
        result.append(f"probe{i}")
    return result


def main():
    xs = names(3)
    print(len(xs), xs[0], xs[2])
    xs[1] = "replaced"
    print(xs[1], len(xs[1]))
    words = ["alpha", "beta"]
    words.append(xs[0].copy())
    print(words[2], len(words))
    samples: list[Sample] = []
    samples.append(Sample("a", Array.zeros(4)))
    samples.append(Sample("b", Array.ones(2)))
    print(samples[1].name, samples[1].values.sum(), samples[0].values[3])
    grid = [Array.ones(3), Array.zeros(5)]
    print(grid[0].sum(), len(grid[1]))
    nested = [[1, 2], [3]]
    nested[1].append(4)
    print(nested[1][1], len(nested))
"#;
    prints(
        "owned-lists",
        program,
        "3 probe0 probe2\nreplaced 8\nprobe0 3\nb 2.0 0.0\n3.0 5\n4 2\n",
    )
    .unwrap();
}

/// `in`, `not in` and `copy()` on lists (roadmap 1.13.3): `in` converts the value to the element
/// type, so `2 in xs` finds `2.0`, and works on numbers, `str`s and enums; a copy is a new list,
/// so changing one leaves the other alone. Python prints the same lines.
#[test]
fn list_membership_and_copies_build_and_run() {
    let program = r#"

class Phase(Enum):
    SOLID = 1
    GAS = 2


def main():
    xs = [1.0, 2.0, 3.0]
    ys = xs.copy()
    ys[0] = 9.0
    print(2 in xs, 5.0 not in ys, 9.0 in xs, 9.0 in ys, xs[0], len(ys))
    names = ["argon", "neon"]
    copies = names.copy()
    names[0] = "xenon"
    print("neon" in names, "argon" in names, "argon" in copies, "krypton" not in copies)
    phases = [Phase.SOLID]
    empty: list[int] = []
    print(Phase.GAS in phases, Phase.SOLID in phases, 0 in empty, len(empty.copy()))
"#;
    prints(
        "list-membership",
        program,
        "True True False True 1.0 3\nTrue False True True\nFalse True False 0\n",
    )
    .unwrap();
}

/// `pop()` on lists (roadmap 1.13.3) moves out the last element, of numbers, `str`s or lists,
/// and a popped list can grow again. Python prints the same lines.
#[test]
fn list_pop_builds_and_runs() {
    let program = r#"
def main():
    xs = [1.0, 2.0, 3.0]
    last = xs.pop()
    xs.append(4.0)
    print(last, len(xs), xs[2])
    names = ["argon", "neon"]
    name = names.pop()
    print(name, len(names), names[0])
    rows = [[1, 2], [3]]
    row = rows.pop()
    print(len(row), row[0], len(rows))
"#;
    prints("list-pop", program, "3.0 3 4.0\nneon 1 argon\n1 3 1\n").unwrap();
}

/// Popping an empty list panics with Python's message, where `pop` is called.
#[test]
fn popping_an_empty_list_panics() {
    let directory = package(
        "list-pop-empty",
        &[(
            "main.byn",
            "def main():\n    xs: list[int] = []\n    xs.pop()\n",
        )],
    )
    .unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran),
        "panic: pop from empty list\n  --> main.byn:3:5\n"
    );
}

/// A slice of a list (roadmap 1.13.3) is a new list, as in Python: changing the list after
/// leaves the slice alone. Defaults, negative literals and steps, backwards included, take the
/// elements Python's slices take. Python prints the same lines.
#[test]
fn list_slices_build_and_run() {
    let program = r#"
def main():
    xs = [1.0, 2.0, 3.0, 4.0, 5.0]
    head = xs[:2]
    print(head[0], head[1], len(head), len(xs[1:4]), xs[1:4][2])
    print(len(xs[::2]), xs[::2][2], xs[::-1][0], xs[-2:][0], len(xs[3:1]))
    names = ["argon", "neon", "xenon"]
    tail = names[1:]
    names[1] = "krypton"
    print(tail[0], len(tail), names[1], "xenon" in names[1:])
    n = 2
    print(len(xs[n:]), xs[n:n + 1][0])
"#;
    prints(
        "list-slices",
        program,
        "1.0 2.0 2 3 4.0\n3 5.0 5.0 4.0 0\nneon 2 krypton True\n3 3.0\n",
    )
    .unwrap();
}

/// A slice bound past the end of a list panics, as an array slice's does, where Python would
/// quietly take fewer elements.
#[test]
fn a_list_slice_past_the_end_panics() {
    let directory = package(
        "list-slice-past-end",
        &[(
            "main.byn",
            "def main():\n    xs = [1, 2, 3]\n    n = 5\n    print(len(xs[1:n]))\n",
        )],
    )
    .unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran),
        "panic: slice 1:5 is out of range for dimension 0 of length 3\n  --> main.byn:4:18\n"
    );
}

/// `for` over a list of numbers or tuples (roadmap 1.13.5), with `break` and unpacking. Python
/// prints the same lines.
#[test]
fn for_over_a_list_builds_and_runs() {
    let program = r"
def main():
    xs = [1.5, 2.5, 4.0]
    total = 0.0
    for x in xs:
        total += x
    for a, b in [(1, 2), (3, 4)]:
        print(a + b)
    for x in xs:
        if x > 2.0:
            break
        print(x)
    print(total)
";
    prints("for-over-a-list", program, "3\n7\n1.5\n8.0\n").unwrap();
}

/// List comprehensions (roadmap 1.13.5): a condition, two `for` clauses, f-string values, a
/// comprehension that reads the list it replaces, an empty one, nested ones, and two
/// conditions on one clause. Python prints the same lines.
#[test]
fn list_comprehensions_build_and_run() {
    let program = r#"
def main():
    xs = [3.0, -1.0, 2.0, -4.0]
    squares = [x * x for x in xs if x > 0]
    print(len(squares), squares[0], squares[1])
    pairs = [(i, j) for i in range(4) for j in range(i) if (i + j) % 2 == 1]
    print(len(pairs), pairs[0], pairs[1])
    labels = [f"r{n}" for n in range(3)]
    print(labels[0], labels[2], len(labels))
    xs = [x + 1.0 for x in xs]
    print(xs[0], xs[3])
    print(len([n for n in range(0)]))
    nested = [[j for j in range(i)] for i in range(4)]
    print(len(nested[3]), nested[3][2])
    print(len([n for n in range(10) if n % 2 == 0 if n > 2]))
    x = 10
    ys = [x for x in range(3)]
    print(x, ys[2])
"#;
    prints(
        "list-comprehensions",
        program,
        "2 9.0 4.0\n4 (1, 0) (2, 1)\nr0 r2 3\n4.0 -3.0\n0\n3 2\n3\n10 2\n",
    )
    .unwrap();
}

/// Loops over lists and tuples of values that are not copied (roadmap 1.13.7) borrow each
/// element: `str`s, unpacked tuples holding one, lists and structs, in statements and in
/// comprehensions. Python prints the same lines.
#[test]
fn loops_over_strings_and_structs_build_and_run() {
    let program = r#"
class Particle(Struct):
    name: str
    mass: f64

def main():
    names = ["argon", "neon", "xenon"]
    total = 0
    for name in names:
        total += len(name)
        print(name, name == "neon", f"<{name}>")
    print(total)
    lengths = [len(n) for n in names if n != "neon"]
    print(lengths[0], lengths[1], len(lengths))
    print([f"{n}!" for n in names][2])
    for word in ("a", "bc"):
        print(word, len(word))
    for symbol, mass in [("He", 4.0), ("Ar", 39.9)]:
        mass = mass * 2.0
        print(symbol, mass)
    grid = [[1, 2], [3]]
    for row in grid:
        print(len(row), row[0])
    print(len([x for row in grid for x in row]))
    particles = [Particle("p", 1.0), Particle("q", 2.0)]
    for p in particles:
        print(p.name, p.mass)
    print([p.name.copy() for p in particles][1])
"#;
    prints(
        "loops-over-strings",
        program,
        "argon False <argon>\nneon True <neon>\nxenon False <xenon>\n14\n5 5 2\nxenon!\n\
         a 1\nbc 2\nHe 8.0\nAr 79.8\n2 1\n1 3\n3\np 1.0\nq 2.0\nq\n",
    )
    .unwrap();
}

/// `for` over a `str` (roadmap 1.13.8) visits each character, code points not bytes, as a
/// one-character `str`, in loops and comprehensions; two loops may reuse a variable's name. A
/// comprehension over `simd(range(…))` (1.13.10) runs as its plain range. Python, with
/// `simd(r)` as `r`, prints the same lines.
#[test]
fn loops_over_a_string_build_and_run() {
    let program = r#"
def main():
    s = "héllo, Ångström 🙂"
    for c in s:
        print(c, end="|")
    print()
    vowels = [c for c in "aeiou xyz" if c in "aeiou"]
    print(len(vowels), vowels[4])
    count = 0
    for c in f"{s}!":
        if c == "ö" or c == "!":
            count += 1
    print(count, len([c for c in ""]))
    for c in "ab":
        for d in c:
            print(d)
    squares = [i * i for i in simd(range(5))]
    print(squares[4], len(squares))
"#;
    prints(
        "loops-over-a-string",
        program,
        "h|é|l|l|o|,| |Å|n|g|s|t|r|ö|m| |🙂|\n5 u\n2 0\na\nb\n16 5\n",
    )
    .unwrap();
}

/// The variable of a loop over a string literal owns each character (roadmap 1.9.1062, Neon's
/// issue #1462), as the checker lets it: it may be passed as `InOut` or `Owned`, appended to and
/// assigned, and the value it holds is dropped when it is assigned again or the function ends.
/// Lowering made it borrow a temporary instead, while an assignment wrote the variable, so a
/// read after the assignment saw the old character and a move freed the temporary twice.
/// Valgrind, where it runs, fails the test on an invalid read, a double free or a lost block.
#[test]
fn a_loop_over_a_string_literal_owns_its_variable() {
    let program = r#"
def change(s: InOut[str]):
    s = s + "_more_than_sixteen_bytes"


def take(s: Owned[str]):
    print(s)


def first(word: str) -> int:
    for c in "abc":
        if c == word:
            return 1
        c += "_more_than_sixteen_bytes"
    return 0


def main():
    for c in "ab":
        change(c)
        take(c)
        c = "reinit"
        take(c)
    for c in "ab":
        c = "rebound_" + "12345"
        print("assign:", c)
    for c in "xy":
        change(c)
        print("inout:", c)
        if c == "y_more_than_sixteen_bytes":
            break
    print(first("b"), first("z"))
"#;
    let directory = package("a-loop-over-a-string-literal", &[("main.byn", program)]).unwrap();
    let (output, built) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let valgrind = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if valgrind {
        Command::new("valgrind")
            .args(["--quiet", "--error-exitcode=99", "--leak-check=full"])
            .args([
                "--errors-for-leak-kinds=definite",
                "--show-leak-kinds=definite",
            ])
            .arg(&built)
            .output()
    } else {
        Command::new(&built).output()
    }
    .unwrap();
    assert_eq!((ran.status.code(), stderr(&ran).as_str()), (Some(0), ""));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
a_more_than_sixteen_bytes
reinit
b_more_than_sixteen_bytes
reinit
assign: rebound_12345
assign: rebound_12345
inout: x_more_than_sixteen_bytes
inout: y_more_than_sixteen_bytes
1 0
"
    );
}

/// An element or a field as the target of a loop over text computed for the loop, `for xs[0]
/// in a + b:`, gets a copy of each character (roadmap 1.9.1103, Neon's issue #1519). It stored
/// a character pointing into `a + b`, which the loop frees when it ends, so `print(xs[0])` read
/// freed memory. Valgrind, where it runs, fails the test on an invalid read or a lost block.
#[test]
fn a_place_target_of_a_text_loop_owns_its_character() {
    let program = r#"class Pair(Struct):
    s: str


def main():
    a = "abc_" + "0123456789"
    b = "def"
    xs = ["init"]
    for xs[0] in a + b:
        pass
    p = Pair("x")
    for p.s in b + a:
        pass
    print(xs[0], p.s)
"#;
    let directory = package("a-place-target-of-a-text-loop", &[("main.byn", program)]).unwrap();
    let (output, built) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let valgrind = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if valgrind {
        Command::new("valgrind")
            .args(["--quiet", "--error-exitcode=99", "--leak-check=full"])
            .arg(&built)
            .output()
    } else {
        Command::new(&built).output()
    }
    .unwrap();
    assert_eq!((ran.status.code(), stderr(&ran).as_str()), (Some(0), ""));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "f 9\n");
}

/// An `InOut` parameter as the target of a loop over text computed for the loop gets a copy of
/// each character too (roadmap 1.9.1171, Neon's issue #1600): the caller reads it after the
/// call, when the text the character pointed into is freed. Valgrind, where it runs, fails the
/// test on an invalid read or a lost block.
#[test]
fn an_in_out_target_of_a_text_loop_owns_its_character() {
    let program = r#"def last(c: InOut[str], s: str):
    for c in "a" + s:
        pass


def main():
    c = "start_0123456789"
    last(c, "bcd")
    print(c)
"#;
    let directory = package("an-in-out-target-of-a-text-loop", &[("main.byn", program)]).unwrap();
    let (output, built) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let valgrind = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if valgrind {
        Command::new("valgrind")
            .args(["--quiet", "--error-exitcode=99", "--leak-check=full"])
            .arg(&built)
            .output()
    } else {
        Command::new(&built).output()
    }
    .unwrap();
    assert_eq!((ran.status.code(), stderr(&ran).as_str()), (Some(0), ""));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "d\n");
}
