//! Places held to the end of a statement (decision 0075; language reference, "Values and
//! references", "One statement, one change").
//!
//! A display passed to a call that only reads it, `look([xs])`, moves `xs` into a temporary
//! that holds the value until the statement ends. No other part of the statement may change or
//! move an overlapping place, since the temporary would then hold a value that was replaced,
//! or one that a second owner frees too:
//!
//! ```text
//! error: `xs` is moved in this statement while a value made from it is held
//!  --> main.byn:9:15
//!   |
//! 9 |     print(eat(xs, look([xs])))
//!   |               ^^ `xs` is moved here
//! ```

use super::Body;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};

impl Body<'_> {
    /// Reports a place in `claimed`, changed by a call's `InOut` argument or receiver or by an
    /// assignment, or moved, that overlaps one of `held`, moved into a temporary that a call
    /// reads and that holds the value to the end of the statement, and returns whether it did.
    /// `xs.append(len_of([xs]))` would grow the list the display still holds, which then frees
    /// it again (roadmap 1.9.417). The change may be the call around the temporary: unlike a
    /// use, it is not the call's own business. A move gives the value a second owner beside the
    /// display: `eat(xs, look([xs]))` passed `xs` to `eat`, which freed it, and the display
    /// freed it again when the statement ended (roadmap 1.9.1195, Neon's issue #1652). A
    /// variable bound by the statement is no exemption for a move: in `xs = eat(xs,
    /// look([xs]))`, `eat` still frees the value the display holds.
    pub(super) fn changed_while_held(
        &mut self,
        statement: NodeId,
        claimed: &[(NodeId, bool)],
        held: &[NodeId],
        calls: &[NodeId],
    ) -> bool {
        for &kept in held {
            for &(node, changed) in claimed {
                let overlap = if changed {
                    !self.copy_element_store(statement, node)
                        && !self.rebound_name(statement, node)
                        // A narrowed field held takes all its variable (roadmap 1.9.1095).
                        && self.branches(node).into_iter().any(|branch| self.reaches(kept, branch))
                } else {
                    self.branches(node)
                        .into_iter()
                        .any(|branch| self.reaches(kept, branch) || self.reaches(branch, kept))
                };
                if !overlap {
                    continue;
                }
                if !changed {
                    self.moved_while_held(node, kept);
                    return true;
                }
                let name = self.tree.text(node, self.text);
                let kept_name = self.tree.text(kept, self.text);
                let reader = self.innermost_call(kept, calls).map_or_else(
                    || kept_name.to_owned(),
                    |call| self.tree.text(call, self.text).to_owned(),
                );
                let diagnostic = Diagnostic::error(format!(
                    "`{name}` is changed in this statement while a value made from it is held"
                ))
                .with_primary(self.tree.span(node), format!("`{name}` is changed here"))
                .with_secondary(
                    self.tree.span(kept),
                    format!("`{kept_name}` is moved into a value held to the end of the statement"),
                )
                .with_note(format!(
                    "the change would replace what that value still holds; compute it in a \
                     statement of its own: `value = {reader}`"
                ));
                self.lowerer.diagnostics.push(diagnostic);
                return true;
            }
        }
        false
    }

    /// Whether `node` is an element that `statement` stores a copy value into, `xs[0] = n` or
    /// `cat.lives[0] += n`: the store writes inside the buffer the held display shares, frees
    /// nothing and moves no buffer, so the display still holds what it held (roadmap 1.9.417).
    ///
    /// A dict's entry is not one: storing it may make the dict's table, grow it or add an owned
    /// key, so `d["b"] = len([d])` would change a dict the display already holds, whose table
    /// was then lost (roadmap 1.9.886, Neon's issue #1343).
    fn copy_element_store(&self, statement: NodeId, node: NodeId) -> bool {
        let in_dict = self
            .tree
            .child(node, Role::Value)
            .and_then(|value| self.typed.expressions.get(&types::Key(value)).copied())
            .is_some_and(|ty| matches!(ty.kind(self.db), types::TypeKind::Dict { .. }));
        if self.tree.kind(node) != SyntaxKind::Subscript
            || in_dict
            || !self
                .tree
                .children_with(statement, Role::Target)
                .any(|target| target == node)
        {
            return false;
        }
        let ty = (self.typed.expressions.get(&types::Key(node)).copied()).or_else(|| {
            let value = self.tree.child(statement, Role::Value)?;
            self.typed.expressions.get(&types::Key(value)).copied()
        });
        ty.is_some_and(|ty| !self.moves(ty))
    }

    /// Whether `node` is a plain variable that `statement` binds to its value, alone or in a
    /// tuple of targets, `best = longest([best, name])` or `for x in look([x]):`: the variable
    /// is bound after the value is made and changes nothing the display holds, which owns the
    /// old value (roadmap 1.9.422). An augmented assignment, `s += ...`, changes the value in
    /// place and is not a binding. A `with` item's `as` name is bound the same way, `with
    /// gate([name, g.label]) as g:` (roadmap 1.9.433).
    fn rebound_name(&self, statement: NodeId, node: NodeId) -> bool {
        if self.tree.kind(node) != SyntaxKind::Name {
            return false;
        }
        let holders: Vec<NodeId> = match self.tree.kind(statement) {
            SyntaxKind::Assign | SyntaxKind::AnnotatedAssign | SyntaxKind::For => vec![statement],
            SyntaxKind::With => self.tree.children_with(statement, Role::Item).collect(),
            _ => return false,
        };
        let mut targets = Vec::new();
        for target in holders
            .into_iter()
            .flat_map(|holder| self.tree.children_with(holder, Role::Target))
        {
            self.target_places(target, &mut targets);
        }
        targets.contains(&node)
    }

    /// Reports `node`, moved by the statement, beside `kept`, an overlapping place moved into a
    /// display that a call reads and that holds it to the end of the statement (roadmap
    /// 1.9.1195, Neon's issue #1652).
    fn moved_while_held(&mut self, node: NodeId, kept: NodeId) {
        let name = self.tree.text(node, self.text);
        let kept_name = self.tree.text(kept, self.text);
        let diagnostic = Diagnostic::error(format!(
            "`{name}` is moved in this statement while a value made from it is held"
        ))
        .with_primary(self.tree.span(node), format!("`{name}` is moved here"))
        .with_secondary(
            self.tree.span(kept),
            format!("`{kept_name}` is moved into a value held to the end of the statement"),
        )
        .with_note(format!(
            "both would own the same value and free it twice; move a copy into one of them: \
             `{kept_name}.copy()`"
        ));
        self.lowerer.diagnostics.push(diagnostic);
    }
}
