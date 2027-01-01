//! The advice under an error a function neither handles nor declares.
//!
//! A program's first `main` opens a file, reads it and turns its text into numbers, which can
//! fail with `OSError` and `ValueError`. Each failing call is an error of its own, and each
//! note once named only its own type: following the first gave `-> Raises[None, OSError]`, and
//! the next run asked for `ValueError`. So the notes wait for the end of the body, where every
//! one of them names every error the function lets out, and one edit settles them all (roadmap
//! 1.7.90).

use super::{Body, relations};
use diagnostics::Diagnostic;
use syntax::NodeId;
use types::{Type, TypeKind};

/// An error reported as neither handled nor declared, whose note is still to be written.
pub(super) struct Unhandled<'db> {
    /// The place of its diagnostic among the body's.
    diagnostic: usize,
    /// The type of the error.
    error: Type<'db>,
}

impl<'db> Body<'db> {
    /// The errors the function's `Raises` lists, in the order written; none without one.
    pub(super) fn declared_errors(&self) -> Vec<Type<'db>> {
        match self.signature.returns.kind(self.db) {
            TypeKind::Fallible { errors, .. } => errors.clone(),
            _ => Vec::new(),
        }
    }

    /// Reports `message` at `node`, which can fail with `error` where nothing handles it. Its
    /// note is written by [`advise_unhandled`](Self::advise_unhandled).
    pub(super) fn unhandled_error(&mut self, node: NodeId, message: &str, error: Type<'db>) {
        self.unhandled.push(Unhandled {
            diagnostic: self.lowerer.diagnostics.len(),
            error,
        });
        let label = format!("can fail with `{}`", self.show(error));
        self.lowerer.error(node, message, &label, None);
    }

    /// Drops every diagnostic after the first `kept`, which a trial check reported.
    pub(super) fn forget_errors(&mut self, kept: usize) {
        self.lowerer.diagnostics.truncate(kept);
        self.unhandled
            .retain(|unhandled| unhandled.diagnostic < kept);
    }

    /// Writes the note of each unhandled error of the body, once the whole body is checked: how
    /// to catch that one, and the `Raises` that lets all of them pass on.
    pub(super) fn advise_unhandled(&mut self) {
        let mut errors = self.declared_errors();
        for unhandled in &self.unhandled {
            if !errors.contains(&unhandled.error) {
                errors.push(unhandled.error);
            }
        }
        let listed: Vec<String> = errors.iter().map(|&error| self.show(error)).collect();
        // `__init__` returns nothing; the call of the class gives the struct (decision 0068).
        let returned = match self.signature.returns.kind(self.db) {
            _ if self.initializer.is_some() => "None".to_owned(),
            TypeKind::Fallible { value, .. } => self.show(*value),
            _ => match self.undeclared_return.unwrap_or(self.signature.returns) {
                returned if relations::is_unknown(self.db, returned) => "T".to_owned(),
                returned => self.show(returned),
            },
        };
        // A type the file must import first takes a second change, which the note names.
        let declared =
            returned != "T" && errors.iter().all(|&error| self.import_of(error).is_none());
        for unhandled in std::mem::take(&mut self.unhandled) {
            let first = self
                .import_of(unhandled.error)
                .map_or(String::new(), |line| format!("write `{line}`, then "));
            let note = format!(
                "{first}catch it with `try:` and `except {}:`, or let it pass on by declaring `-> Raises[{returned}, {}]`",
                self.show(unhandled.error),
                listed.join(" | "),
            );
            let note = match returned.as_str() {
                "T" => format!("{note}, with what the function returns for `T`"),
                _ => note,
            };
            if let Some(diagnostic) = self.lowerer.diagnostics.get_mut(unhandled.diagnostic) {
                let bare = std::mem::replace(diagnostic, Diagnostic::error(""));
                let mut advised = bare.with_note(note);
                if declared {
                    advised = self.offer_raises(advised, &returned, &listed.join(" | "));
                }
                self.lowerer.diagnostics[unhandled.diagnostic] = advised;
            }
        }
    }
}
