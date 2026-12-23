//! Functions in a cycle of calls (the `cycles` module, roadmap 1.9.1437).

use super::{Database, module, step_body};

/// A function that calls itself is defined as `weak_odr hidden`, so no `clang` concludes from its
/// body what memory it touches. CI's `clang` draws the right conclusion, so only the text shows
/// that none is drawn. The body calls `report`, whatever the function it defines is named.
#[test]
fn only_a_function_in_a_cycle_of_calls_is_weak() {
    let database = Database::default();
    let once = module(&database, &[("step", step_body(&database))]);
    assert!(once.starts_with("define void @step("), "{once}");
    let itself = module(
        &database,
        &[
            ("step", step_body(&database)),
            ("report", step_body(&database)),
        ],
    );
    assert!(itself.starts_with("define void @step("), "{itself}");
    let weak = "\ndefine weak_odr hidden void @report(";
    assert!(itself.contains(weak), "{itself}");
    assert_eq!(itself.matches("weak_odr").count(), 1, "{itself}");
}
