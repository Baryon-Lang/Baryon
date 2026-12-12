//! Names that borrow in place, bound to a variable of a wider type, built and run under
//! Valgrind (roadmap 1.9.367, issue #1113, found by the pre-tag re-scan as S32). A loop
//! variable or a `match` capture that is not a copy type names its element or part in place;
//! when its variable was declared wider, `who: Cat | Dog` then `for who in cats:`, each read
//! took the `Cat` as a `Cat | Dog` and crashed. Lowering now names a wrapper of the wider type
//! that holds the value and is never dropped. Every loop form (a list of the wider type, then
//! a narrower one, a tuple target, `enumerate`, a dict's values), a variable declared wider
//! first, `T | None`, captures in two `match` statements and two cases of one, and a copy
//! struct captured into a mixed union that owns memory (low note 1 of #1130).

use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// Each form, every name read by a function that takes the wider type.
const WIDER: &str = r#"
class Cat(Struct):
    name: str
    lives: list[i64]


class Dog(Struct):
    name: str
    age: i64


class V(Struct, Copy):
    x: i64


class Box(Struct):
    pet: Cat | Dog
    guard: Dog


def describe(pet: Cat | Dog) -> str:
    match pet:
        case Cat(name=n, lives=l):
            return f"cat {n} {len(l)}"
        case Dog(name=m, age=a):
            return f"dog {m} {a}"


def maybe(pet: Cat | None) -> str:
    if pet is None:
        return "none"
    return pet.name.copy()


def loops(pets: list[Cat | Dog], cats: list[Cat], pairs: list[tuple[Cat, i64]]) -> None:
    for who in pets:
        print(describe(who))
    for who in cats:
        print(describe(who))
    for who, k in pairs:
        print(describe(who), k)
    for k, who in enumerate(cats):
        print(k, describe(who))


def dict_values(pets: dict[str, Cat]) -> None:
    who: Cat | Dog = Dog(f"Rex{9}", 9)
    print(describe(who))
    for who in pets.values():
        print(describe(who))


def optional(cats: list[Cat]) -> None:
    c: Cat | None = None
    print(maybe(c))
    for c in cats:
        print(maybe(c))


class Home(Struct):
    owner: Cat | None
    guard: Cat


def home(h: Home) -> None:
    match h.owner:
        case who:
            print(maybe(who))
    match h.guard:
        case who:
            print(maybe(who))


def captures(box: Box, flag: bool) -> None:
    match box.pet:
        case who:
            print(describe(who))
    match box.guard:
        case who:
            print(describe(who))
    match box:
        case Box(pet=who) if flag:
            print(describe(who))
        case Box(guard=who):
            print(describe(who))


def copy_capture(v: V, name: str) -> None:
    w: V | Cat = Cat(name.copy(), [])
    match v:
        case w:
            match w:
                case V(x=x):
                    print("v", x)
                case Cat():
                    print("cat")


def main() -> None:
    loops([Dog(f"Rex{2}", 4)], [Cat(f"Tom{1}", [1, 2, 3])], [(Cat(f"Kit{3}", [1]), 5)])
    dict_values({"a": Cat(f"Ann{4}", [])})
    optional([Cat(f"Opt{5}", [7])])
    box = Box(Cat(f"Tom{6}", [1]), Dog(f"Rex{7}", 8))
    captures(box, True)
    captures(box, False)
    copy_capture(V(3), f"Pet{8}")
    home(Home(None, Cat(f"Gus{9}", [])))
"#;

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

/// Each name reads its value as the wider type, in a debug and a release build, with no
/// invalid read and no leak, and prints what Python prints.
#[test]
fn a_borrowed_name_of_a_wider_type_reads_its_value() {
    build_runtime();
    let directory = package("wider_borrows", &[("main.byn", WIDER)]).unwrap();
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
        assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED, "{name}");
    }
}

/// What Python prints for [`WIDER`].
const EXPECTED: &str = "dog Rex2 4\ncat Tom1 3\ncat Kit3 1 5\n0 cat Tom1 3\ndog Rex9 9\ncat Ann4 0\n\
none\nOpt5\ncat Tom6 1\ndog Rex7 8\ncat Tom6 1\ncat Tom6 1\ndog Rex7 8\ndog Rex7 8\nv 3\nnone\nGus9\n";
