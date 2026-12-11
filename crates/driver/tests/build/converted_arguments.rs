//! Read-only arguments that need a conversion, through a `Callable` value and through a
//! generic's `T | None` (issues #1078 and #1079, roadmap 1.9.340 and 1.9.341), built and run.
//! Before, a call through a `Callable` passed the argument as it was written, a `Dog` where
//! the callee read a `Cat | Dog` or a `2.5` where it read an `f64 | None`, and a generic call
//! passed a member where the callee read the optional of its union. The callee read the
//! wrong layout: a segfault, a read of freed memory or a wrong "none".

use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// Each conversion through a `Callable` local and a `Callable` parameter, and a member passed
/// as a generic function's and a generic method's `T | None`, also called through the class.
const CONVERTED: &str = r#"
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str
    age: i64


class Slot[T](Struct):
    held: T

    def peek(self, other: T | None) -> str:
        if other is None:
            return "none"
        return "some"


def pet_name(pet: Cat | Dog | None) -> str:
    match pet:
        case Cat(name=name):
            return "cat " + name
        case Dog(name=name, age=age):
            return f"dog {name} {age}"
        case None:
            return "none"


def describe(pet: Cat | Dog) -> str:
    match pet:
        case Cat(name=name):
            return "cat " + name
        case Dog(name=name, age=age):
            return f"dog {name} {age}"


def maybe_cat(cat: Cat | None) -> str:
    if cat is None:
        return "nobody"
    return "hello " + cat.name


def numbers(value: f64 | None, count: i64 | None) -> str:
    if value is None or count is None:
        return "none"
    return f"{value} {count}"


def words(text: str | None, items: list[i64] | None) -> str:
    if text is None or items is None:
        return "none"
    return f"{text} {len(items)}"


def through(f: Callable[[Cat | Dog | None], str]) -> str:
    return f(Dog(f"Max {4}", 5))


def given[T](first: T, second: T | None) -> str:
    if second is None:
        return "one"
    return "two"


def main() -> None:
    show: Callable[[Cat | Dog], str] = describe
    print(show(Dog(f"Rex {1}", 3)))
    named: Callable[[Cat | Dog | None], str] = pet_name
    print(named(Dog(f"Rex {1}", 3)), named(None))
    print(through(pet_name))
    hello: Callable[[Cat | None], str] = maybe_cat
    print(hello(Cat(f"Tom {2}")), hello(None))
    count = 7
    shown: Callable[[f64 | None, i64 | None], str] = numbers
    print(shown(2.5, count))
    said: Callable[[str | None, list[i64] | None], str] = words
    print(said(f"s{4}", [1, 2, 3]))
    pet: Cat | Dog = Cat(f"Tom {2}")
    print(given(pet, Dog(f"Rex {2}", 3)), given(pet, None), given(pet, pet))
    slot = Slot(pet)
    print(slot.peek(Dog(f"Rex {1}", 3)), slot.peek(None), Slot.peek(slot, Cat(f"Kit {5}")))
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

/// Every callee reads the type it declares, in a debug and a release build, under Valgrind
/// where there is one: no invalid read and no leak, and the answers Python gives.
#[test]
fn read_only_arguments_are_converted_on_every_route() {
    build_runtime();
    let directory = package("converted_arguments", &[("main.byn", CONVERTED)]).unwrap();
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
            "dog Rex 1 3\ndog Rex 1 3 none\ndog Max 4 5\nhello Tom 2 nobody\n2.5 7\ns4 3\n\
             two one two\nsome none some\n",
            "{name}"
        );
    }
}
