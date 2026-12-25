//! `itertools` built and run (roadmap 1.7.111), against what Python 3.13 prints for the same
//! program.

use super::examples::prints;

/// Every name the module has, over lists, texts, ranges and the views of a `dict`.
#[test]
fn every_name_gives_what_python_gives() {
    prints(
        "itertools-names",
        include_str!("../fixtures/itertools/names.byn"),
        include_str!("../fixtures/itertools/names.txt"),
    )
    .unwrap();
}

/// No items, more items asked for than there are, lengths known only as the program runs, and
/// texts kept from choices.
#[test]
fn empty_and_long_choices_give_what_python_gives() {
    prints(
        "itertools-edges",
        include_str!("../fixtures/itertools/edges.byn"),
        include_str!("../fixtures/itertools/edges.txt"),
    )
    .unwrap();
}
