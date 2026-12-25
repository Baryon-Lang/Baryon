//! `collections.defaultdict` and `collections.deque` built and run (roadmap 1.7.112), against what
//! Python 3.13 prints for the same program.

use super::class_aliases::valgrind;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds the package `name` with the program `text` and checks that it prints `expected`, under
/// Valgrind where there is one: both types hand out places in memory that the next statement may
/// move.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
pub(super) fn prints_soundly(name: &str, text: &str, expected: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = match valgrind() {
        Some(mut valgrind) => valgrind.arg(&program).output()?,
        None => Command::new(&program).output()?,
    };
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}

/// Groups, counts and totals; a factory that is a type, a `lambda` and another `defaultdict`; the
/// views, `del` and `get`; and statements that add several keys while they read others.
#[test]
fn a_defaultdict_makes_the_values_python_makes() -> io::Result<()> {
    prints_soundly(
        "default-dicts",
        include_str!("../fixtures/collections/default_dicts.byn"),
        include_str!("../fixtures/collections/default_dicts.txt"),
    )
}

/// Items added and taken at both ends, `rotate`, `reverse`, `maxlen`, indexes from either end, and
/// a queue used to its last item.
#[test]
fn a_deque_moves_as_pythons() -> io::Result<()> {
    prints_soundly(
        "deques",
        include_str!("../fixtures/collections/deques.byn"),
        include_str!("../fixtures/collections/deques.txt"),
    )
}

/// A `deque`, with and without `maxlen`, as Python prints it, and a `defaultdict` by its entries
/// alone, where Python names the factory too.
#[test]
fn both_are_written_by_their_entries() -> io::Result<()> {
    prints_soundly(
        "collections-written",
        include_str!("../fixtures/collections/written.byn"),
        include_str!("../fixtures/collections/written.txt"),
    )
}
