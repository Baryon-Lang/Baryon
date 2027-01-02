//! Forms that no later stage builds, in what a program does not use (row 1.9.2288).
//!
//! The build makes only what a program reaches: a generic function for each of its calls, a
//! constant where it is read, a default value where a call leaves it out. A program of 1.0.0 with
//! such a form in what it does not use has always built, so the check passes it (decision 0105)
//! and reports the first use instead. That such a program builds and runs is tested in
//! `build/refused_once.rs`, from the same file.

use driver::Session;

/// A program that holds a form no stage builds in each place that it does not use.
const UNUSED: &str = include_str!("fixtures/unused_forms.byn");

/// The report of two calls of one function with such a form.
const FIRST_USE: &str = "error: `times` cannot be used: `@=` is not built yet
   --> main.byn:102:5
    |
102 |     times(1, grid, grid.copy())
    |     ^^^^^ used here
   ::: main.byn:11:5
    |
 11 |     left @= right
    |     ------------- not built yet
    = note: write the product out: `left = left @ right`";

/// Checks [`UNUSED`] with `uses` as the lines of its `main`, and returns every diagnostic, rendered
/// and joined by blank lines.
fn check_using(uses: &str) -> String {
    let text = UNUSED.replace("print(\"nothing used\")", &uses.replace('\n', "\n    "));
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", &text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The first line of each diagnostic of `report`, without `error: `.
fn messages(report: &str) -> Vec<&str> {
    report
        .lines()
        .filter_map(|line| line.strip_prefix("error: "))
        .collect()
}

#[test]
fn what_nothing_uses_passes() {
    assert_eq!(check_using("print(\"nothing used\")"), "");
}

#[test]
fn the_first_use_is_reported() {
    let uses = "grid = Array.fill((2, 2), 1.0)\n\
                times(1, grid, grid.copy())\n\
                times(2, grid, grid.copy())";
    let report = check_using(uses);
    assert_eq!(report, FIRST_USE, "the report was:\n{report}");
}

/// Two functions that call each other are both reported, whichever is used first.
#[test]
fn functions_that_call_each_other_are_reported() {
    for (uses, names) in [
        ("first(3)\nsecond(3)", ["first", "second"]),
        ("second(3)\nfirst(3)", ["second", "first"]),
    ] {
        let report = check_using(uses);
        let expected = names.map(|name| {
            format!("`{name}` cannot be used: a value of type `Callable[[f64], f64]` cannot be looped over")
        });
        assert_eq!(messages(&report), expected, "{report}");
    }
}

#[test]
fn each_way_to_use_is_reported() {
    let uses = [
        ("twice(1, math.sin)", "twice"),
        ("outer(1)", "outer"),
        ("first(3)", "first"),
        ("second(3)", "second"),
        ("applied(math.sin)", "applied"),
        ("print(Pair(1, 2).total())", "total"),
        ("print(LONGER)", "LONGER"),
        ("print(Label(1))", "__str__"),
        ("print(f\"a {Label(1)}\")", "__str__"),
        ("print(str(Label(1)))", "__str__"),
        ("print(scaled(1.0))", "scaled"),
        ("print(Scale(1).by)", "Scale"),
    ];
    for (used, name) in uses {
        let report = check_using(used);
        let start = format!("`{name}` cannot be used: ");
        let found = messages(&report);
        assert!(
            matches!(found.as_slice(), [one] if one.starts_with(&start)),
            "{used}\n{report}"
        );
    }
}

#[test]
fn a_default_that_is_given_passes() {
    assert_eq!(check_using("print(scaled(1.0, 2.0), Scale(1, 2.0).by)"), "");
}
