//! Checking programs that use `json` (roadmap 3.29.4, decision 0110), end to end: programs that
//! misuse it go through the parser, the syntax check, the resolver and the checker, and the
//! rendered diagnostics are compared in full. The ones that build are run by
//! `tests/build/json.rs`.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines, with a newline at the end.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    let rendered: Vec<String> = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect();
    rendered.join("\n\n") + "\n"
}

/// A `json.Record` with a field JSON cannot hold, with type parameters or with its own `__init__`
/// is reported where it is declared, not in the methods the compiler writes for it.
#[test]
fn what_a_record_cannot_hold_is_reported_at_its_field() {
    assert_eq!(
        check_one(include_str!("fixtures/json/bad_records.byn")),
        include_str!("fixtures/json/bad_records.expected")
    );
}

/// A value used as a number or a text says how to read it as one, `is None` names `is_null`, and
/// what JSON has no form for, or cannot be read into, is told what to write.
#[test]
fn values_used_as_what_they_hold_are_explained() {
    assert_eq!(
        check_one(include_str!("fixtures/json/bad_values.byn")),
        include_str!("fixtures/json/bad_values.expected")
    );
}
