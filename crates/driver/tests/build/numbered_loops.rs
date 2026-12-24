//! `enumerate` of a `dict`, its views, a file and an iterator class built and run (roadmap 1.7.105),
//! against what Python 3.13 prints for the same program.

use super::examples::prints;

/// Loops and comprehensions with a start, a `continue`, a `break`, an `else` and a `return`; keys
/// and values that own text; an empty `dict`; and one such loop inside another.
#[test]
fn enumerate_counts_what_has_no_positions() {
    prints(
        "numbered_loops",
        include_str!("../fixtures/numbered_loops/loops.byn"),
        include_str!("../fixtures/numbered_loops/loops.txt"),
    )
    .unwrap();
}
