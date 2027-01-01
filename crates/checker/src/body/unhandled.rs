//! The advice under an error a function neither handles nor declares.
//!
//! A program's first `main` opens a file, reads it and turns its text into numbers, which can
//! fail with `OSError` and `ValueError`. Each failing call is an error of its own, and each
//! note once named only its own type: following the first gave `-> Raises[None, OSError]`, and
//! the next run asked for `ValueError`. So the notes wait for the end of the body, which knows
//! every error the function lets out (roadmap 1.7.90). Thirteen calls that can fail are one error
//! too, not thirteen, for one edit settles them all (roadmap 1.7.176).

use super::{Body, relations};
use diagnostics::Diagnostic;
use std::fmt::Write as _;
use syntax::{NodeId, Role};
use types::{Type, TypeKind};

/// An error reported as neither handled nor declared, whose note is still to be written.
pub(super) struct Unhandled<'db> {
    /// The place of its diagnostic among the body's.
    diagnostic: usize,
    /// The call or statement that can fail.
    node: NodeId,
    /// The type of the error.
    error: Type<'db>,
    /// What can fail and with what: "`open` can fail with `OSError`".
    label: String,
}

/// How many places that can fail one error shows, the first among them; it counts the others.
const SHOWN_PLACES: usize = 3;

/// The longest first line of a function that a note writes out, the 100 characters code here has.
const LONGEST_LINE: usize = 100;

impl<'db> Body<'db> {
    /// The errors the function's `Raises` lists, in the order written; none without one.
    pub(super) fn declared_errors(&self) -> Vec<Type<'db>> {
        match self.signature.returns.kind(self.db) {
            TypeKind::Fallible { errors, .. } => errors.clone(),
            _ => Vec::new(),
        }
    }

    /// Reports `what`, such as "`open` can fail with", and `error` at `node`, where nothing
    /// handles it. Its note is written by [`advise_unhandled`](Self::advise_unhandled).
    pub(super) fn unhandled_error(&mut self, node: NodeId, what: &str, error: Type<'db>) {
        let shown = self.show(error);
        self.unhandled.push(Unhandled {
            diagnostic: self.lowerer.diagnostics.len(),
            node,
            error,
            label: format!("{what} `{shown}`"),
        });
        let message = format!("{what} `{shown}`, which is not handled here");
        let label = format!("can fail with `{shown}`");
        self.lowerer.error(node, &message, &label, None);
    }

    /// Drops every diagnostic after the first `kept`, which a trial check reported.
    pub(super) fn forget_errors(&mut self, kept: usize) {
        self.lowerer.diagnostics.truncate(kept);
        self.unhandled
            .retain(|unhandled| unhandled.diagnostic < kept);
    }

    /// Writes the note of the body's unhandled error, once the whole body is checked: how to catch
    /// it, and the `Raises` that lets it pass on. Several become one error that shows the places
    /// and the function's whole new first line, since that one edit settles them all.
    pub(super) fn advise_unhandled(&mut self) {
        let unhandled = std::mem::take(&mut self.unhandled);
        let Some(first) = unhandled.first() else {
            return;
        };
        let mut errors = self.declared_errors();
        let declared = errors.len();
        for one in &unhandled {
            if !errors.contains(&one.error) {
                errors.push(one.error);
            }
        }
        let returned = self.returned_beside_errors();
        let listed = self.shown_errors(&errors, " | ");
        let raises = format!("-> Raises[{returned}, {listed}]");
        let imports: Vec<String> = errors[declared..]
            .iter()
            .filter_map(|&error| self.import_of(error))
            .map(|line| format!("`{line}`"))
            .collect();
        let write = match imports.join(" and ") {
            imports if imports.is_empty() => String::new(),
            imports => format!("write {imports}, then "),
        };
        let unknown = if returned == "T" {
            ", with what the function returns for `T`"
        } else {
            ""
        };
        let place = first.diagnostic;
        let shown_first = self.show(first.error);
        let diagnostic = if unhandled.len() == 1 {
            let Some(diagnostic) = self.lowerer.diagnostics.get_mut(place) else {
                return;
            };
            std::mem::replace(diagnostic, Diagnostic::error("")).with_note(format!(
                "{write}catch it with `try:` and `except {shown_first}:`, or let it pass on by declaring \
                 `{raises}`{unknown}",
            ))
        } else {
            self.several_unhandled(&unhandled, &errors[declared..])
                .with_note(format!(
                    "{write}let them pass on, `{}`{unknown}, or catch them where they happen with \
                     `try:` and `except`",
                    self.new_first_line(&raises)
                ))
        };
        for one in unhandled.iter().skip(1).rev() {
            self.lowerer.diagnostics.remove(one.diagnostic);
        }
        self.lowerer.diagnostics[place] = diagnostic;
    }

    /// The one error for the places `unhandled` of a body, which let `errors` out: the first
    /// place, some of the others, and the number of the rest.
    fn several_unhandled(&self, unhandled: &[Unhandled<'db>], errors: &[Type<'db>]) -> Diagnostic {
        let name = self
            .tree
            .child(self.function, Role::Name)
            .map_or("the function", |name| self.tree.text(name, self.text));
        let mut places: Vec<(NodeId, String)> = Vec::new();
        for one in unhandled {
            // One call can fail in several ways.
            match places.iter_mut().find(|(node, _)| *node == one.node) {
                Some((_, label)) => {
                    // And one call may fail with one error more than once, `v["a"]["b"]`.
                    let shown = format!("`{}`", self.show(one.error));
                    if !label.ends_with(&shown) {
                        let _ = write!(label, " and {shown}");
                    }
                }
                None => places.push((one.node, one.label.clone())),
            }
        }
        let shown = match errors {
            [first @ .., last] if !first.is_empty() => format!(
                "`{}` and `{}`",
                self.shown_errors(first, "`, `"),
                self.show(*last)
            ),
            _ => format!("`{}`", self.shown_errors(errors, "")),
        };
        let mut diagnostic = Diagnostic::error(format!(
            "`{name}` can fail with {shown}, which it neither handles nor declares"
        ));
        for (index, (node, label)) in places.iter().take(SHOWN_PLACES).enumerate() {
            let span = self.tree.span(*node);
            diagnostic = if index == 0 {
                diagnostic.with_primary(span, label)
            } else {
                diagnostic.with_secondary(span, label)
            };
        }
        match places.len().saturating_sub(SHOWN_PLACES) {
            0 => diagnostic,
            1 => diagnostic.with_note("one more place below can fail"),
            more => diagnostic.with_note(format!("{more} more places below can fail")),
        }
    }

    /// The first line of the function with `raises` as what it returns, or `raises` alone when the
    /// line is long or written over several.
    fn new_first_line(&self, raises: &str) -> String {
        let span = self.tree.span(self.function);
        let from = span.start() as usize;
        let header = self.text[from..].lines().next().unwrap_or_default();
        let parameters = header.split(" ->").next().unwrap_or_default();
        let line = format!("{} {raises}:", parameters.trim_end().trim_end_matches(':'));
        let whole = header.starts_with("def ")
            && header.trim_end().ends_with(':')
            && line.chars().count() <= LONGEST_LINE;
        if whole { line } else { raises.to_owned() }
    }

    /// `errors` as a message writes them, with `between` them.
    fn shown_errors(&self, errors: &[Type<'db>], between: &str) -> String {
        let shown: Vec<String> = errors.iter().map(|&error| self.show(error)).collect();
        shown.join(between)
    }

    /// What the function returns beside its errors, `T` where nothing says it.
    fn returned_beside_errors(&self) -> String {
        // `__init__` returns nothing; the call of the class gives the struct (decision 0068).
        match self.signature.returns.kind(self.db) {
            _ if self.initializer.is_some() => "None".to_owned(),
            TypeKind::Fallible { value, .. } => self.show(*value),
            _ => match self.undeclared_return.unwrap_or(self.signature.returns) {
                returned if relations::is_unknown(self.db, returned) => "T".to_owned(),
                returned => self.show(returned),
            },
        }
    }
}
