//! Moving one field out of a `T | None` variable narrowed to `T` (roadmap 1.9.105): the move
//! consumes the whole optional, and the fields left behind are freed when the statement ends.
//! Before, `if ob is not None: lb = ob.label` leaked `ob.tag`. The program runs under Valgrind,
//! where there is one, with nothing read after it is freed and nothing lost.
use super::{baryon_build, package, stderr};
use std::process::Command;

/// A field moved into a variable, into a call, out of a return, from a nested struct and in
/// a loop, from optionals that hold a value and ones that do not. Under Valgrind, where there
/// is one, nothing is read after it is freed, freed twice or lost.
#[test]
fn moving_a_field_of_a_narrowed_optional_frees_the_rest() {
    let directory = package("optional-field-moves", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if there {
        Command::new("valgrind")
            .args([
                "--quiet",
                "--error-exitcode=99",
                "--leak-check=full",
                "--errors-for-leak-kinds=definite",
                "--show-leak-kinds=definite",
            ])
            .arg(&executable)
            .output()
            .unwrap()
    } else {
        Command::new(&executable).output().unwrap()
    };
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "a3\nn4\ne1\na5\nnone\nT6\n"
    );
}

/// The program of [`moving_a_field_of_a_narrowed_optional_frees_the_rest`].
const PROGRAM: &str = "\
class Inner(Struct):
    note: str
    extra: str


class Box(Struct):
    label: str
    tag: str
    inner: Inner


def make(n: int) -> Box | None:
    if n > 0:
        return Box(label=f\"a{n}\", tag=f\"t{n}\", inner=Inner(note=f\"n{n}\", extra=f\"e{n}\"))
    return None


def keep(s: Owned[str]) -> str:
    return s


def label_of(n: int) -> str:
    ob = make(n)
    if ob is not None:
        return ob.label
    return \"none\"


def main():
    ob = make(3)
    if ob is not None:
        lb = ob.label
        print(lb)
    oc = make(4)
    if oc is not None:
        print(keep(oc.inner.note))
    od = make(0)
    if od is not None:
        print(od.tag)
    for i in range(2):
        oe = make(i)
        if oe is not None:
            x = oe.inner
            print(x.extra)
    print(label_of(5))
    print(label_of(0))
    of = make(6)
    if of is not None:
        print(of.tag.upper())
";
