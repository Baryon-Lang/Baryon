//! A narrowed variable bound afresh from its own field, `cur = cur.next` after
//! `cur is not None`, as walking a linked list does (roadmap 1.9.481, Neon's issue #1650).
//! Moving the field takes the whole value out of `cur`, which the check for a statement that
//! stores into a part of that value (roadmap 1.9.1009) counted as a store, so the walk was
//! refused. A target that is the whole variable stores into nothing the move took: the program
//! builds, and runs clean under Valgrind.
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// A list walked by a `while` loop, one step taken under `if`, and a step through a call, with
/// text in every node so a double free or a leak would show. Under Valgrind, where there is
/// one, nothing is read after it is freed and nothing is lost.
#[test]
fn a_narrowed_variable_can_be_bound_to_its_own_field() {
    assert_eq!(memchecked("narrowed-rebinding", PROGRAM).unwrap(), PRINTED);
}

/// Builds `program` as package `name`, runs it under Valgrind where there is one, checks that
/// it ran cleanly and returns what it printed.
///
/// # Errors
///
/// When the package cannot be written or a program cannot be started.
fn memchecked(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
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
            .output()?
    } else {
        Command::new(&executable).output()?
    };
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The program of [`a_narrowed_variable_can_be_bound_to_its_own_field`].
const PROGRAM: &str = r#"
class Node(Struct):
    name: str
    value: i64
    next: Node | None


def chain() -> Node | None:
    return Node(f"a{1}", 1, Node(f"b{2}", 2, Node(f"c{3}", 3, None)))


def pass_on(node: Owned[Node | None]) -> Node | None:
    return node


def total(head: Owned[Node | None]) -> i64:
    s = 0
    cur = head
    while cur is not None:
        s += cur.value
        cur = cur.next
    return s


def names(head: Owned[Node | None]) -> str:
    text = ""
    cur = head
    while cur is not None:
        text += cur.name
        cur = pass_on(cur.next)
    return text


def main():
    print(total(chain()))
    print(names(chain()))
    cur = chain()
    if cur is not None:
        cur = cur.next
    if cur is not None:
        print(cur.name, cur.value)
"#;

/// What [`PROGRAM`] prints.
const PRINTED: &str = "6\na1b2c3\nb2 2\n";
