//! Structs and tuples of more than 16 numbers and pointers passed as `Owned` (roadmap 2.79). The
//! function takes them in the memory the caller moved them from, so nothing may be freed twice,
//! lost, or changed for a caller that keeps its value.

use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// Large values moved into functions that change, drop, return, raise away or store them, from a
/// variable, a call, a list and a field, and a large tuple that the caller reads again after the
/// function changed its own.
const PROGRAM: &str = r#"
class Big(Struct):
    # More than 16 numbers and pointers, so functions take it through memory.
    a: str
    b: list[int]
    c: list[str]
    d: dict[str, int]
    e: tuple[float, float, float, float]
    f: str
    g: list[float]


def made(n: int) -> Big:
    return Big(f"name {n}", [n, n + 1], [str(n)], {"k": n}, (1.0, 2.0, 3.0, 4.0), "tail", [0.5])


def changed(big: Owned[Big], extra: int) -> Big:
    big.b.append(extra)
    big.a += "!"
    return big


def dropped(big: Owned[Big]) -> int:
    return len(big.b)


def fails(big: Owned[Big], n: int) -> Raises[Big, ValueError]:
    if n % 2 == 1:
        raise ValueError("odd")
    return big


Numbers = tuple[float, float, float, float, float, float]


def shifted(t: Owned[tuple[Numbers, Numbers, Numbers]]) -> float:
    t = (t[1], t[0], t[2])
    return t[0][0] * 10.0 + t[1][0]


class Shelf(Struct):
    items: list[Big]
    one: Big

    def __init__(self) -> None:
        self.items = []
        self.one = made(7)

    def put(self: InOut[Self], big: Owned[Big]) -> None:
        self.items.append(big)

    def swap(self: InOut[Self], big: Owned[Big]) -> Big:
        old = self.one.copy()
        self.one = big
        return old


def main():
    big = made(1)
    big = changed(big, 9)
    big = changed(changed(big, 10), 11)
    print(big.a, big.b, big.c, big.d, big.e, big.f, big.g)
    print(dropped(big))
    for n in range(4):
        try:
            kept = fails(made(n), n)
            print(kept.a)
        except ValueError as error:
            print("error", error)
    six = (1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
    t = (six, (7.0, 2.0, 3.0, 4.0, 5.0, 6.0), six)
    print(shifted(t), t[0][0], t[1][0], shifted(t))
    shelf = Shelf()
    shelf.put(made(3))
    shelf.put(made(4))
    print(len(shelf.items), shelf.items[1].a)
    old = shelf.swap(made(5))
    print(old.a, shelf.one.a)
    print(dropped(shelf.items.pop()))
"#;

/// What [`PROGRAM`] prints.
const PRINTED: &str = "\
name 1!!! [1, 2, 9, 10, 11] ['1'] {'k': 1} (1.0, 2.0, 3.0, 4.0) tail [0.5]
5
name 0
error odd
name 2
error odd
71.0 1.0 7.0 71.0
2 name 4
name 7 name 5
2
";

/// The program prints the same as a debug and as a release build, and under Valgrind, where there
/// is one, reads nothing that is freed and loses nothing.
#[test]
fn a_large_value_moves_into_a_function() {
    build_runtime();
    let directory = package("owned-large-values", &[("main.byn", PROGRAM)]).unwrap();
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    for (name, flags) in [("debug", &[][..]), ("release", &["--release"])] {
        let executable = directory.join(format!("{name}.out"));
        let built = Command::new(BARYON)
            .arg("build")
            .args(flags)
            .args([&directory.join("package"), &executable])
            .output()
            .unwrap();
        assert!(built.status.success(), "{name}: {}", stderr(&built));
        let mut command = if there {
            let mut valgrind = Command::new("valgrind");
            valgrind.args([
                "--quiet",
                "--error-exitcode=99",
                "--leak-check=full",
                "--errors-for-leak-kinds=definite",
                "--show-leak-kinds=definite",
            ]);
            valgrind.arg(&executable);
            valgrind
        } else {
            Command::new(&executable)
        };
        let ran = command.output().unwrap();
        assert_eq!(stderr(&ran), "", "{name}");
        assert_eq!(ran.status.code(), Some(0), "{name}");
        assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED, "{name}");
    }
}
