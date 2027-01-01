//! The compiler warnings that a build shows beside its errors: a special method that is never
//! called ([`Session::methods_never_called`]).
//!
//! `baryon check` and the editor show every warning. `baryon build`, `run`, `test` and `watch` show
//! this one alone, since the program gives another result than it does in Python and somebody who
//! only runs it would never learn why. A program without such a method prints nothing more.

use driver::Session;
use std::fmt::Write as _;
use std::io::{self, Write as _};

/// The warnings to show for the package in `session`, each rendered and followed by an empty line,
/// or an empty text when there are none.
pub(crate) fn warnings(session: &Session) -> String {
    let mut text = String::new();
    for warning in session.methods_never_called() {
        // Writing into a `String` cannot fail.
        let _ = write!(text, "{}\n\n", diagnostics::render(&warning, session));
    }
    text
}

/// Writes `warnings` to standard error. A standard error that cannot be written is no reason to
/// stop a build that works, so nothing is said about it.
pub(crate) fn show(warnings: &str) {
    if !warnings.is_empty() {
        let _ = io::stderr().write_all(warnings.as_bytes());
    }
}
