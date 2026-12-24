//! `next(it, default)` built and run (roadmap 1.7.109), against what Python 3.13 prints for the
//! same program with the classes written its way.

use super::examples::prints;

/// The next value or the default from an iterator that lends or moves its values, a default of the
/// values' type and `None`, a default computed whether it is used or not, an error other than
/// `StopIteration` passing on, and the first value of a generator that passes its test, from one
/// loop and from two, over copy types and structs.
#[test]
fn next_gives_its_default_at_the_end() {
    prints(
        "next-default",
        include_str!("../fixtures/next_value/values.byn"),
        include_str!("../fixtures/next_value/values.txt"),
    )
    .unwrap();
}
