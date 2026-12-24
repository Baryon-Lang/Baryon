//! Python's small modules built and run, against what Python 3.13 prints for the same program.

use super::examples::prints;

/// The named sets of characters of `string`, and `capwords` (roadmap 1.7.114).
#[test]
fn string_has_pythons_characters() {
    prints(
        "module-string",
        include_str!("../fixtures/everyday_modules/string.byn"),
        include_str!("../fixtures/everyday_modules/string.txt"),
    )
    .unwrap();
}
