//! `Owned` arguments that move where they stand among a call's arguments, not when the call
//! starts.
//!
//! Lowering computes every argument in source order and builds the temporary of an `Owned`
//! argument, a conversion to a wider type or the branch a conditional takes, only once all of
//! them are computed, so the argument moves when the call starts, as `pass` records (roadmap
//! 1.9.403). One form is built where it stands: a conditional with a branch that runs
//! something, `Cat(name) if fresh else cat`, since that branch must run in its place among
//! the arguments, as Python runs it. Its variables move there: a later argument that fails
//! hands its handler the moved value, and a later argument that uses one is refused.
//! A field of a variable narrowed from `T | None`, `ob.s` after `if ob is not None:`, is built
//! where it stands too: lowering takes the whole value out of `ob` into a temporary the
//! statement frees, so a later argument that fails hands its handler `ob` moved (roadmap
//! 1.9.458, Neon's issue #1367).

use super::Body;
use super::exclusive::Passed;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::Mode;

impl<'db> Body<'db> {
    /// Records the moves of each argument in `passed` that moves where it stands, before the
    /// arguments after it in the source: each later argument's calls that can fail are
    /// recorded again with it moved, and a later use of one of its variables is reported.
    /// Returns the positions of those arguments in `passed`, which `pass` does not move again.
    pub(super) fn early_moves(&mut self, passed: &[Passed<'db>]) -> Vec<usize> {
        let early: Vec<usize> = passed
            .iter()
            .enumerate()
            .filter(|(_, argument)| {
                argument.mode == Mode::Owned
                    && self.moves(argument.ty)
                    && self.built_where_it_stands(argument.node)
            })
            .map(|(index, _)| index)
            .collect();
        for &index in &early {
            let first = &passed[index];
            self.consume(first.node, first.ty);
            let roots = self.branch_roots(first.node);
            let start = self.tree.span(first.node).start();
            for later in passed {
                if self.tree.span(later.node).start() <= start {
                    continue;
                }
                self.raise_again(later.node);
                // A later argument that is a place of a narrowed field's variable, `ob.b`, is
                // the `overlaps` rule's to report. One that computes a value from it, `ob.b +
                // "x"`, has no place for that rule, so its uses are reported here (roadmap
                // 1.9.1176, Neon's issue #1609): before, it read the freed value. A call inside
                // it that moves part of the variable, `take(ob.b)`, is the statement rule's.
                // A place of another variable, `d[ob.b]` or a view `xs.reshape((ob.i, 2))`,
                // reads the variable in its keys, indices or arguments, which that rule does not
                // look at (roadmap 1.9.1180, Neon's issue #1615).
                let conditional = self.tree.kind(first.node) == SyntaxKind::Conditional;
                let other_place = self
                    .place(later.node)
                    .is_none_or(|(root, _)| !roots.contains(&root));
                if conditional || other_place && !self.moves_inside(later.node, &roots) {
                    self.report_uses(later.node, &roots, conditional);
                }
            }
        }
        early
    }

    /// Whether lowering builds the `Owned` argument `node` where it stands: a field of a
    /// narrowed variable, or a conditional with a branch that is not plain. Lowering's
    /// `owned_argument` defers a conditional whose branches are both plain; every branch plain
    /// here is plain there too.
    fn built_where_it_stands(&self, node: NodeId) -> bool {
        if self.narrowed_field(node) {
            return true;
        }
        if self.tree.kind(node) != SyntaxKind::Conditional {
            return false;
        }
        ![Role::Value, Role::Else].into_iter().all(|role| {
            self.tree
                .child(node, role)
                .is_some_and(|branch| self.plain_branch(branch))
        })
    }

    /// Whether `node` is a field of a variable narrowed from `T | None`, which lowering's
    /// `unwrapped_field` takes out whole where it stands.
    fn narrowed_field(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Attribute
            && self.place(node).is_some_and(|(root, steps)| {
                !steps.is_empty() && self.state.narrowed.contains_key(&root)
            })
    }

    /// Whether `node` reads a value and runs nothing: a name, a field of one, or a literal. A
    /// property runs its getter, so it is not plain (roadmap 1.9.1102, Neon's issue #1517).
    fn plain_branch(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Name => true,
            SyntaxKind::Attribute if self.is_property_read(node) => false,
            SyntaxKind::Attribute => self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.plain_branch(value)),
            kind => matches!(
                kind,
                SyntaxKind::Integer
                    | SyntaxKind::Float
                    | SyntaxKind::Imaginary
                    | SyntaxKind::True
                    | SyntaxKind::False
                    | SyntaxKind::None
                    | SyntaxKind::StringLiteral
            ),
        }
    }

    /// The variables the branches of the conditional `node` name, through any field. A
    /// property's getter gives a value of its own and moves nothing, so its branch names none.
    fn branch_roots(&self, node: NodeId) -> Vec<NodeId> {
        let mut roots = Vec::new();
        for mut branch in self.branches(node) {
            if self.is_property_read(branch) {
                continue;
            }
            while self.tree.kind(branch) == SyntaxKind::Attribute {
                let Some(value) = self.tree.child(branch, Role::Value) else {
                    break;
                };
                branch = value;
            }
            if self.tree.kind(branch) == SyntaxKind::Name
                && let Some(&Definition::Local(binding)) = self.lowerer.definition(branch)
            {
                roots.push(binding);
            }
        }
        roots
    }

    /// Whether a call inside `node` moved a place of a variable among `roots`, which
    /// `exclusive_statement` reports with the statement.
    fn moves_inside(&self, node: NodeId, roots: &[NodeId]) -> bool {
        let span = self.tree.span(node);
        self.claimed.iter().any(|&(claimed, changed)| {
            let inner = self.tree.span(claimed);
            !changed
                && span.start() <= inner.start()
                && inner.end() <= span.end()
                && self
                    .place(claimed)
                    .is_some_and(|(root, _)| roots.contains(&root))
        })
    }

    /// Reports each use inside `node` of a variable among `roots`, which an earlier argument
    /// of the same call moved: a conditional, when `conditional`, or a narrowed field.
    fn report_uses(&mut self, node: NodeId, roots: &[NodeId], conditional: bool) {
        let mut stack = vec![node];
        while let Some(node) = stack.pop() {
            if self.tree.kind(node) == SyntaxKind::Name
                && let Some(&Definition::Local(binding)) = self.lowerer.definition(node)
                && roots.contains(&binding)
            {
                let name = self.tree.text(node, self.text).to_owned();
                let message = format!(
                    "`{name}` is moved by an earlier argument of this call, so this one cannot \
                     use it"
                );
                self.lowerer.error(
                    node,
                    &message,
                    "used after the earlier argument",
                    Some(if conditional {
                        "a conditional with a branch that calls something moves its value where \
                         it stands; compute this argument before the call"
                    } else {
                        "a field of a variable narrowed from `None` moves all of it where it \
                         stands; compute this argument before the call"
                    }),
                );
            }
            stack.extend(self.tree.children(node));
        }
    }
}
