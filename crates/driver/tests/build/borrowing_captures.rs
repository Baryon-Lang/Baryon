//! Captures that borrow their part of a `match` subject in place (decision 0032), built and
//! run under Valgrind: a capture of a loop variable over a read-only parameter's list and over
//! a list the function owns, a capture of another capture, and a capture of a read-only
//! parameter itself (roadmap 1.9.357). The checker decides which captures borrow and lowering
//! reads that decision, so each is named in place and freed once, by the subject's owner.

use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// Every borrowing route, each reading its capture in the case and copying what it keeps.
const BORROWING: &str = r#"
class Cat(Struct):
    name: str
    age: i64


class Dog(Struct):
    name: str
    age: i64


class Box(Struct):
    label: str
    pet: Cat | Dog


def names(cats: list[Cat]) -> list[str]:
    found: list[str] = []
    for cat in cats:
        match cat:
            case Cat(name=n):
                found.append(n.copy())
    return found


def tell(box: Box) -> str:
    match box:
        case Box(pet=pet):
            match pet:
                case Cat(name=n):
                    return "cat " + n
                case Dog(name=m):
                    return "dog " + m


def owned_walk() -> str:
    pets: list[Cat | Dog] = [Cat(f"Tom{1}", 3), Dog(f"Rex{2}", 4)]
    out = ""
    for pet in pets:
        match pet:
            case Cat(name=n):
                out += n
            case Dog(name=m):
                out += m
    return out


def latest(seen: Cat) -> str:
    match seen:
        case last:
            return last.name.copy()


def main() -> None:
    cats = [Cat(f"Tom{1}", 3), Cat(f"Kit{2}", 1)]
    print(names(cats))
    print(cats[0].name, cats[1].name)
    box = Box(f"one{1}", Dog(f"Rex{3}", 3))
    print(tell(box), box.label)
    print(owned_walk())
    print(latest(Cat(f"Tom{4}", 2)))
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

/// Each capture reads its part in place, in a debug and a release build, with no invalid
/// read, no double free and no leak, and the caller's values are whole after.
#[test]
fn borrowing_captures_read_their_part_in_place() {
    build_runtime();
    let directory = package("borrowing_captures", &[("main.byn", BORROWING)]).unwrap();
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
            "['Tom1', 'Kit2']\nTom1 Kit2\ndog Rex3 one1\nTom1Rex2\nTom4\n",
            "{name}"
        );
    }
}
