//! What everyday scripts do with files, other programs and lists kept in order, built and run
//! (roadmap 1.7.132), against what Python 3.13 prints for the same program.

use super::examples::prints;
use super::library_warnings::prints_and_warns;

/// `heapq` lays a list out as Python does, for numbers, tuples that hold texts and a struct with
/// `__lt__`, and gives equal items in Python's order.
#[test]
fn a_heap_gives_what_python_gives() {
    prints(
        "heaps",
        include_str!("../fixtures/heapq/heaps.byn"),
        include_str!("../fixtures/heapq/heaps.txt"),
    )
    .unwrap();
}

/// `bisect` finds the places Python finds, before and after equal items, in a part of a list and
/// with `key=`.
#[test]
fn a_place_in_a_sorted_list_is_the_one_python_finds() {
    prints(
        "bisect-places",
        include_str!("../fixtures/bisect/places.byn"),
        include_str!("../fixtures/bisect/places.txt"),
    )
    .unwrap();
}

/// The methods of a `Path` that change files, and `os.walk` over folders, hidden files and links,
/// from the top and from the bottom. Python's walk is sorted for the comparison.
#[test]
fn files_are_renamed_removed_and_walked() {
    prints(
        "everyday-files",
        include_str!("../fixtures/everyday_files/files.byn"),
        include_str!("../fixtures/everyday_files/files.txt"),
    )
    .unwrap();
}

/// `check_output` gives a program's output and passes its errors on; a status other than 0 is a
/// `CalledProcessError` with Python's message, but for the name of a signal.
#[test]
fn a_program_that_must_succeed_raises_when_it_does_not() {
    prints_and_warns(
        "everyday-programs",
        include_str!("../fixtures/everyday_files/programs.byn"),
        include_str!("../fixtures/everyday_files/programs.txt"),
        "bad\n",
    )
    .unwrap();
}
