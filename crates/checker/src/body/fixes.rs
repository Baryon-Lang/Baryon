//! The fixes of the checker's diagnostics: what an editor writes when the reader picks a note's
//! advice (roadmap 1.16.5). A fix says the same as the note, so it stands where the note does,
//! and only where the note leaves nothing open.

use super::Body;
use diagnostics::Diagnostic;
use source::Span;
use syntax::{NodeId, Role, SyntaxKind};
use types::TypeKind;

impl Body<'_> {
    /// Offers, for the diagnostic reported last, to write `text` at `span`; the editor's menu
    /// says `title`.
    pub(super) fn offer(&mut self, title: String, span: Span, text: String) {
        if let Some(last) = self.lowerer.diagnostics.pop() {
            let offered = last.with_fix(title, [(span, text)]);
            self.lowerer.diagnostics.push(offered);
        }
    }

    /// Offers, for the diagnostic reported last, to write `replacement` in the place of `node`.
    /// The menu shows the program's line as it then reads.
    pub(super) fn offer_instead(&mut self, node: NodeId, replacement: String) {
        let title = format!("Write `{}`", self.line_with(node, &replacement));
        self.offer(title, self.tree.span(node), replacement);
    }

    /// Offers, for the diagnostic reported last, to copy the value `node` writes where it
    /// stands, as [`copy_advice`](Self::copy_advice) says in its note. Nothing is offered where
    /// that note asks for more than the copy: a conditional copy needs an annotated target, a
    /// bare `raise` has no value to copy, and some values have no copy.
    pub(super) fn offer_copy(&mut self, node: NodeId) {
        if self.tree.kind(node) == SyntaxKind::Raise {
            return;
        }
        if let Some(copy) = self.copy_of(node).filter(|copy| !copy.contains(" if ")) {
            self.offer_instead(node, copy);
        }
    }

    /// Whether `node` is part of a lambda. A copy made there reads the value each time the lambda
    /// is called, so it does not keep a call from reading what it changes.
    ///
    /// Cost: one look at each node of the file, so call it for an error only.
    pub(super) fn stands_in_lambda(&self, node: NodeId) -> bool {
        let inside = self.tree.span(node);
        self.tree.nodes().iter().any(|outer| {
            outer.kind() == SyntaxKind::Lambda
                && outer.start() <= inside.start()
                && inside.end() <= outer.end()
        })
    }

    /// `diagnostic` with a fix that declares the function to raise `errors`, as written in a
    /// `Raises`, beside what it returns, `returned`. The type it returns stays as the program
    /// wrote it, `int` for an `i64`. A function with no return type gets one after its
    /// parameters.
    pub(super) fn offer_raises(
        &self,
        diagnostic: Diagnostic,
        returned: &str,
        errors: &str,
    ) -> Diagnostic {
        let Some(parameters) = self.tree.child(self.function, Role::Parameters) else {
            return diagnostic;
        };
        let declared = matches!(
            self.signature.returns.kind(self.db),
            TypeKind::Fallible { .. }
        );
        let annotation = self.tree.child(self.function, Role::Returns);
        let value = match annotation {
            Some(node) if declared => self.fallible_value(node),
            annotation => annotation,
        };
        let value = value.map_or(returned, |node| self.tree.text(node, self.text));
        let raises = format!("Raises[{value}, {errors}]");
        let title = format!("Declare `-> {raises}`");
        let (span, text) = if let Some(node) = annotation {
            (self.tree.span(node), raises)
        } else {
            let end = self.tree.span(parameters).end();
            let span = Span::new(self.tree.file(), end, end);
            (span, format!(" -> {raises}"))
        };
        diagnostic.with_fix(title, [(span, text)])
    }

    /// The `T` of the annotation `Raises[T, E]` at `annotation`, or `None` for another spelling,
    /// such as the name of a type alias.
    fn fallible_value(&self, annotation: NodeId) -> Option<NodeId> {
        let index = self.tree.child(annotation, Role::Index)?;
        self.tree.child(index, Role::Item)
    }
}
