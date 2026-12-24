//! Checking the `__str__` and `__repr__` that say how a class is written (decision 0108), end to
//! end: a program with methods `print` cannot call goes through the parser, the syntax check, the
//! resolver and the checker, and the rendered diagnostics are compared in full. Programs that
//! build are run by `tests/build/shown.rs`.

use driver::Session;

/// A method that may raise, takes another argument or changes `self` is refused where it is
/// defined; a class without `__format__` takes no format specification.
#[test]
fn a_method_print_cannot_call_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    let mut session = Session::new();
    session.add_file("main.byn", include_str!("fixtures/shown/bad_methods.byn"))?;
    let rendered: Vec<String> = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect();
    assert_eq!(
        rendered.join("\n\n") + "\n",
        include_str!("fixtures/shown/bad_methods.expected")
    );
    Ok(())
}
