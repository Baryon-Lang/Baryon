//! The fixes of the resolver's diagnostics: the imports and names an editor writes when the
//! reader picks a note's advice (roadmap 1.16.5).

use crate::numpy_names::{import_line, own_name};
use crate::walk::Walker;
use diagnostics::Diagnostic;
use source::Span;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};

/// The edit that adds the import `line` to `tree`: after the file's documentation string, or
/// before the first statement, with the empty lines that set imports apart.
fn import_edit(tree: &SyntaxTree, line: &str) -> Option<(Span, String)> {
    let mut statements = tree.children_with(tree.root(), Role::Body);
    let first = statements.next()?;
    let documented = tree.kind(first) == SyntaxKind::ExpressionStatement
        && tree
            .children(first)
            .all(|value| tree.kind(value) == SyntaxKind::StringLiteral);
    let next = if documented {
        statements.next()?
    } else {
        first
    };
    let imports = matches!(tree.kind(next), SyntaxKind::Import | SyntaxKind::ImportFrom);
    let (at, text) = match (imports, documented) {
        (true, _) => (tree.span(next).start(), format!("{line}\n")),
        (false, true) => (tree.span(first).end(), format!("\n\n{line}")),
        (false, false) => (tree.span(next).start(), format!("{line}\n\n\n")),
    };
    Some((Span::new(tree.file(), at, at), text))
}

impl Walker<'_> {
    /// `diagnostic`, which says that nothing defines the name at `node`, with the fix its note
    /// describes: the import the name lacks, or, for `np.isnan` with its `member`, the import of
    /// `isnan` and the name without its prefix. As it is when the note asks for anything else.
    pub(crate) fn with_import(
        &self,
        diagnostic: Diagnostic,
        node: NodeId,
        member: Option<NodeId>,
    ) -> Diagnostic {
        let name = self.name(node);
        let Some(member) = member.filter(|_| name == "np" || name == "numpy") else {
            let Some(line) = import_line(name) else {
                return diagnostic;
            };
            return match import_edit(self.tree, &line) {
                Some(edit) => diagnostic.with_fix(format!("Add `{line}`"), [edit]),
                None => diagnostic,
            };
        };
        let whole = Span::new(
            self.tree.file(),
            self.tree.span(node).start(),
            self.tree.span(member).end(),
        );
        let (member, old) = (self.name(member), format!("{name}.{}", self.name(member)));
        if let Some(own) = own_name(member) {
            return diagnostic.with_fix(format!("Write `{own}` for `{old}`"), [(whole, own)]);
        }
        let line = import_line(member).filter(|line| line.starts_with("from "));
        match line.and_then(|line| Some((import_edit(self.tree, &line)?, line))) {
            Some((edit, line)) => diagnostic.with_fix(
                format!("Add `{line}` and write `{member}` for `{old}`"),
                [edit, (whole, member.to_owned())],
            ),
            None => diagnostic,
        }
    }
}
