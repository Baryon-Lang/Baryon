//! What to write where Python tests a value for being empty, zero or `None` by naming it alone,
//! `if word:` or `while queue:`. A condition here is a `bool`, so each error shows the
//! comparison for the type at hand. A variable set to `None` and used as something else has its
//! note here too.
//!
//! ```text
//! error: a condition must be a `bool`, found `str`
//!   = note: compare explicitly: `word != ""`
//! ```

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Primitive, Type, TypeKind};

/// The longest expression a note repeats; for a longer one it writes `x`.
const LONGEST: usize = 40;

impl<'db> Body<'db> {
    /// The note for `node`, of type `found`, where a `bool` is needed: the comparison that asks
    /// what Python's truth of such a value does, or what `not` does when `negated`.
    pub(super) fn truth_note(&self, node: NodeId, found: Type<'db>, negated: bool) -> String {
        let (equal, different) = if negated {
            ("==", "is")
        } else {
            ("!=", "is not")
        };
        let written = self.tree.text(node, self.text);
        let whole = matches!(
            self.tree.kind(node),
            SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript | SyntaxKind::Call
        );
        let shown = if whole && !written.contains('\n') && written.len() <= LONGEST {
            written
        } else {
            "x"
        };
        let test = match found.kind(self.db) {
            TypeKind::Str => format!("{shown} {equal} \"\""),
            TypeKind::Primitive(Primitive::Integer(_)) => format!("{shown} {equal} 0"),
            TypeKind::Primitive(Primitive::Float(_)) => format!("{shown} {equal} 0.0"),
            TypeKind::Optional(_) | TypeKind::OptionalArray(_) => {
                format!("{shown} {different} None")
            }
            TypeKind::Union(members)
                if members
                    .iter()
                    .any(|member| matches!(member.kind(self.db), TypeKind::None)) =>
            {
                format!("{shown} {different} None")
            }
            TypeKind::List(_) | TypeKind::Dict { .. } => length_test(shown, negated),
            TypeKind::Struct(_) if self.dunder_method(found, "__len__").is_some() => {
                length_test(shown, negated)
            }
            _ => return "compare explicitly, such as `n != 0` or `x is not None`".to_owned(),
        };
        format!("compare explicitly: `{test}`")
    }

    /// The note for `item`, a number or text among the operands `items` of `and` or `or` after a
    /// comparison, as in `color == "red" or "blue"`: the question written whole.
    pub(super) fn repeated_question(&self, items: &[NodeId], item: NodeId) -> Option<String> {
        if !matches!(
            self.tree.kind(item),
            SyntaxKind::StringLiteral | SyntaxKind::Integer | SyntaxKind::Float
        ) {
            return None;
        }
        let question = items
            .iter()
            .copied()
            .take_while(|&other| other != item)
            .find(|&other| self.tree.kind(other) == SyntaxKind::Compare)?;
        let comparator = self.tree.children(question).last()?;
        let compared = self.tree.children(comparator).last()?;
        let written = self.tree.text(question, self.text);
        let start = self.tree.node(question).start();
        let before = usize::try_from(self.tree.node(compared).start() - start).ok()?;
        Some(format!(
            "write the whole question again: `{}{}`",
            written.get(..before)?,
            self.tree.text(item, self.text)
        ))
    }

    /// The note for the subscript `node` of a value of type `base` that holds no items.
    pub(super) fn no_items_hint(&self, node: NodeId, base: Type<'db>) -> Option<String> {
        self.class_hint(base, "__getitem__")
            .map(str::to_owned)
            .or_else(|| self.later_note(self.tree.child(node, Role::Value)?, base))
    }

    /// The note for a variable `node` that only ever holds `None`, its type `found`, used as the
    /// value it was to hold later.
    fn later_note(&self, node: NodeId, found: Type<'db>) -> Option<String> {
        let variable = self.tree.kind(node) == SyntaxKind::Name;
        (variable && matches!(found.kind(self.db), TypeKind::None)).then(|| {
            format!(
                "a variable filled in later is declared with what it will hold, such as \
                 `{}: list[f64] | None = None`",
                self.tree.text(node, self.text)
            )
        })
    }
}

/// The test for a value with a length, written `shown`: that it holds something, or that it is
/// empty when `negated`.
fn length_test(shown: &str, negated: bool) -> String {
    format!("len({shown}) {} 0", if negated { "==" } else { ">" })
}
