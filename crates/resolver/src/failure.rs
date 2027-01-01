//! Why an import failed, before its error is placed in the source.

use diagnostics::Diagnostic;
use source::Span;

/// Where in an import an error points.
#[derive(Clone, Copy)]
pub(crate) enum At {
    /// The module path after `from`, or the dotted path after `import`.
    Module,
    /// The imported member's name.
    Member,
    /// The bound name: for an error about the import as a whole.
    Whole,
}

/// Why an import failed, before it is placed in the source.
pub(crate) struct Failure {
    /// The diagnostic's message.
    pub(crate) message: String,
    /// The label under the source text.
    pub(crate) label: &'static str,
    /// An optional note on how to fix it.
    pub(crate) note: Option<String>,
    /// The member that a misspelled one was probably meant to be.
    pub(crate) near: Option<String>,
    /// Which part of the import the error points at.
    pub(crate) place: At,
}

impl Failure {
    /// A failure with no note.
    pub(crate) fn new(message: String, label: &'static str, place: At) -> Self {
        Self {
            message,
            label,
            note: None,
            near: None,
            place,
        }
    }

    /// The failure as an error at `span`, with a fix that puts the name that was meant there.
    pub(crate) fn at(self, span: Span) -> Diagnostic {
        let error = Diagnostic::error(self.message).with_primary(span, self.label);
        let error = match self.note {
            Some(note) => error.with_note(note),
            None => error,
        };
        match self.near {
            Some(near) => error.with_fix(format!("Change to `{near}`"), [(span, near)]),
            None => error,
        }
    }
}
