//! `Owned` arguments built in a temporary, a conversion to the parameter's wider type or the
//! branch a conditional takes, built and run under Valgrind (roadmap 1.9.403, issue #1156,
//! found by the pre-tag compiler re-scan as S39). Lowering built that temporary where the
//! argument stands, so a later argument that failed dropped it and freed the caller's
//! variable, which a handler then read, and a later argument that changed the variable
//! changed a value the call no longer held. The temporaries are now built once every argument
//! is computed, as the checker has it, and each form prints what Python prints.

use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// Each form: a call route that passes `cat` into an `Owned` parameter of a wider type, or a
/// conditional, then a later argument that fails or changes `cat`.
const OWNED: &str = r#"
class Cat(Struct):
    name: str


class Bad(Exception):
    what: str


class Wide(Struct):
    pet: Cat | None
    count: i64


class Taker(Struct):
    n: i64

    def take(self, c: Owned[Cat | None], k: i64) -> i64:
        return k


def risky(k: i64) -> Raises[i64, Bad]:
    if k > 0:
        raise Bad(f"bad {k}")
    return k


def rename(c: InOut[Cat]) -> i64:
    c.name = f"New{2}"
    return 1


def take(c: Owned[Cat | None], k: i64) -> i64:
    if c is not None:
        print(c.name)
    return k


def take_cat(c: Owned[Cat], k: i64) -> i64:
    print(c.name)
    return k


def take_text(s: Owned[str | None], k: i64) -> i64:
    return k


def take_generic[T](c: Owned[T | None], k: i64) -> i64:
    return k


def failing(attempt: i64, flag: bool) -> None:
    cat = Cat(f"Tom{1}")
    dog = Cat(f"Rex{1}")
    text = f"Kit{1}"
    f: Callable[[Owned[Cat | None], i64], i64] = take
    try:
        if attempt == 0:
            print(take(cat, risky(1)))
        elif attempt == 1:
            print(take(k=risky(1), c=cat))
        elif attempt == 2:
            print(Taker(1).take(cat, risky(1)))
        elif attempt == 3:
            print(take_generic(cat, risky(1)))
        elif attempt == 4:
            print(f(cat, risky(1)))
        elif attempt == 5:
            w = Wide(cat, risky(1))
            print(w.count)
        elif attempt == 6:
            print(take_text(text, risky(1)))
        else:
            print(take_cat(cat if flag else dog, risky(1)))
    except Bad as e:
        print(attempt, e.what, cat.name, dog.name, text)


def changing(flag: bool) -> None:
    cat = Cat(f"Tom{1}")
    print(take(cat, rename(cat)))
    other = Cat(f"Tom{3}")
    dog = Cat(f"Rex{1}")
    print(take_cat(other if flag else dog, rename(other)))


def main() -> None:
    for attempt in range(8):
        failing(attempt, True)
    changing(True)
"#;

/// What Python prints for [`OWNED`].
const EXPECTED: &str = "0 bad 1 Tom1 Rex1 Kit1\n1 bad 1 Tom1 Rex1 Kit1\n2 bad 1 Tom1 Rex1 Kit1\n\
3 bad 1 Tom1 Rex1 Kit1\n4 bad 1 Tom1 Rex1 Kit1\n5 bad 1 Tom1 Rex1 Kit1\n6 bad 1 Tom1 Rex1 Kit1\n\
7 bad 1 Tom1 Rex1 Kit1\nNew2\n1\nNew2\n1\n";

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

/// A later argument that fails leaves the caller's value whole for its handler, and one that
/// changes the value changes what the call receives, in a debug and a release build.
#[test]
fn an_owned_argument_moves_when_the_call_starts() {
    build_runtime();
    let directory = package("owned_arguments", &[("main.byn", OWNED)]).unwrap();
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
