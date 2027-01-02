//! Conditional expressions, `value if condition else other`: their type, and lending through
//! one (language reference, "Values and references", "Moves").
//!
//! When the value of a conditional is kept, by an assignment, a return or an `Owned` argument, a
//! branch that names a variable moves out of it, and the `moves` module checks that move. When
//! the value is only lent, to a read-only parameter, a method, an operator or `print`, a branch
//! may name a value somebody else owns: a variable, or a part of a new value that frees it with
//! the rest, `names()[0]` (roadmap 1.9.22, 1.9.1430). The conditional then lends whichever branch
//! runs in place, and [`TypedBody::lent_conditionals`](types::TypedBody::lent_conditionals)
//! tells lowering so (roadmap 1.7.53). A branch that builds a new value, `name[0:1]`,
//! `name + "s"` or a literal, holds it in a temporary the statement drops.
//!
//! A lent value is only read. What changes it, a store into a field of it or a file's method, or
//! moves a part out of it, is an error:
//!
//! ```text
//! error: a conditional expression cannot lend `cat` here yet
//!   --> main.byn:10:6
//!    |
//! 10 |     (cat if first else dog).name = "Tom"
//!    |      ^^^ changed or moved through the conditional
//!    = note: choose with an `if` statement and use `cat` itself
//! ```

use super::{Body, relations};
use database::Definition;
use std::collections::BTreeSet;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Key, Type, TypeKind};

impl<'db> Body<'db> {
    /// Decides, for each conditional expression of a type that moves, whether it lends: it was
    /// only lent, not kept, and has a branch naming a variable or a part of a temporary. Lowering
    /// reads the decision. One that lends to a construct that changes what it is given is
    /// reported. Runs once the body is checked, when every keeping use has been seen. A
    /// conditional inside a branch of another is judged with it.
    pub(super) fn lent_conditionals(&mut self) {
        for node in std::mem::take(&mut self.changed_conditionals) {
            self.conditional_changed(node);
        }
        let nested: BTreeSet<NodeId> = self
            .conditionals
            .iter()
            .flat_map(|&node| self.inner_conditionals(node))
            .collect();
        let lent: Vec<NodeId> = self
            .conditionals
            .iter()
            .copied()
            .filter(|node| !self.kept.contains(node) && !nested.contains(node))
            .collect();
        for node in lent {
            let Some(branch) = self.lending_branch(node) else {
                continue;
            };
            if self.not_lendable.contains(&node) {
                self.cannot_lend(branch);
                continue;
            }
            let inner = self.inner_conditionals(node);
            let lending = inner.into_iter().chain([node]).map(Key);
            self.typed.lent_conditionals.extend(lending);
        }
    }

    /// The conditionals on the branches of the conditional `node`, at any depth.
    fn inner_conditionals(&self, node: NodeId) -> Vec<NodeId> {
        [Role::Value, Role::Else]
            .into_iter()
            .filter_map(|role| self.tree.child(node, role))
            .filter(|&branch| self.tree.kind(branch) == SyntaxKind::Conditional)
            .flat_map(|branch| {
                let mut found = self.inner_conditionals(branch);
                found.push(branch);
                found
            })
            .collect()
    }

    /// Reports the branch `branch` of a conditional that is changed or moved out of through a
    /// borrow, which lending in place does not cover.
    fn cannot_lend(&mut self, branch: NodeId) {
        let text = self.tree.text(branch, self.text);
        let message = format!("a conditional expression cannot lend `{text}` here yet");
        let hint = format!("choose with an `if` statement and use `{text}` itself");
        self.lowerer.error(
            branch,
            &message,
            "changed or moved through the conditional",
            Some(&hint),
        );
    }

    /// The conditional that the place `node` is, or is a part of, `a if c else b` for
    /// `(a if c else b).names[0]`.
    pub(super) fn lending_conditional(&self, node: NodeId) -> Option<NodeId> {
        match self.tree.kind(node) {
            SyntaxKind::Conditional => Some(node),
            SyntaxKind::Attribute | SyntaxKind::Subscript => {
                self.lending_conditional(self.tree.child(node, Role::Value)?)
            }
            SyntaxKind::Call if self.is_array_view(node) => {
                self.lending_conditional(self.tree.child(node, Role::Function)?)
            }
            _ => None,
        }
    }

    /// Records that the place `node` is changed or moved. When it is a part of what a
    /// conditional gives, `(a if c else b).name = "x"`, the conditional cannot lend in place:
    /// a lent value is only read.
    pub(super) fn reached_through(&mut self, node: NodeId) {
        let whole = self.lending_conditional(node);
        self.not_lendable
            .extend(whole.filter(|&whole| whole != node));
    }

    /// Records that `node` is changed, as [`change`](Self::change) does, by a construct that
    /// lowering builds through a borrow rather than a changed place: a file's methods and line
    /// loops, `print(file=...)` and a struct's `__next__`. A conditional there is computed into
    /// a temporary the statement frees, so it lends, and `lent_conditionals` reports it
    /// (roadmap 1.9.1000, Neon's issue #1370).
    pub(super) fn change_borrowed(&mut self, node: NodeId) {
        self.change(node);
        self.borrowed_while_changed(node);
    }

    /// Undoes the exemption [`change`](Self::change) gives a conditional, for the constructs
    /// [`change_borrowed`](Self::change_borrowed) lists.
    pub(super) fn borrowed_while_changed(&mut self, node: NodeId) {
        if self.tree.kind(node) == SyntaxKind::Conditional {
            self.kept.remove(&node);
            self.changed_conditionals.remove(&node);
            self.not_lendable.insert(node);
        }
    }

    /// The first branch of the conditional `node`, nested conditionals included, that names a
    /// variable's value or a part of a temporary rather than building a new value.
    fn lending_branch(&self, node: NodeId) -> Option<NodeId> {
        [Role::Value, Role::Else]
            .into_iter()
            .filter_map(|role| self.tree.child(node, role))
            .find_map(|branch| match self.tree.kind(branch) {
                SyntaxKind::Conditional => self.lending_branch(branch),
                _ if self.names_variable(branch) || self.part_of_temporary(branch) => Some(branch),
                _ => None,
            })
    }

    /// Whether `node` is a place that starts at a local variable or parameter, `name`,
    /// `atoms.label` or `names[0]`, and reading it gives that place's value rather than a new
    /// one. A slice of a `str` or list, a mask or positions, a frame's row, a part of a `Path`
    /// and `os.environ[...]` are new values, as the `moves` module counts them.
    fn names_variable(&self, node: NodeId) -> bool {
        let Some(root) = self.place_root(node) else {
            return false;
        };
        if !matches!(self.lowerer.definition(root), Some(Definition::Local(_))) {
            return false;
        }
        match self.tree.kind(node) {
            SyntaxKind::Name => true,
            SyntaxKind::Attribute => !self.is_path_part(node) && !self.is_property_read(node),
            SyntaxKind::Subscript => {
                let new_slice = self.is_view(node)
                    && self.typed.expressions.get(&Key(node)).is_some_and(|ty| {
                        matches!(ty.kind(self.db), TypeKind::List(_) | TypeKind::Str)
                    });
                !(new_slice
                    || self.is_selection(node)
                    || self.is_frame_row(node)
                    || self.typed.calls.contains_key(&Key(node)) && !self.is_class_element(node))
            }
            _ => false,
        }
    }

    /// Whether `node` reads a part of a value the branch computes, and that value still owns the
    /// part when the statement frees it: `names()[0]`, `people()[0].name`, `sys.argv[1]`, or a
    /// field of a class with `__del__`, `open_log().path`. The conditional's temporary would free
    /// the part a second time (roadmap 1.9.1430, Neon's issue #2283).
    ///
    /// A field of any other new struct, `person().name`, a column of a new frame and an item of a
    /// new tuple move out of it. A slice of a new array is a view, which frees nothing, and a
    /// character of a `str` or an element of a text array is a new `str`. So a branch may be any
    /// of these.
    fn part_of_temporary(&self, node: NodeId) -> bool {
        let mut part = node;
        while let Some(&ty) = self.typed.expressions.get(&Key(part))
            && !self.reads_new_value(part, ty)
            && let Some(whole) = self.tree.child(part, Role::Value)
        {
            match self.tree.kind(part) {
                SyntaxKind::Attribute if self.field_of_own_destructor(part) => return true,
                SyntaxKind::Attribute => {}
                SyntaxKind::Subscript if self.is_column_read(part) => {}
                SyntaxKind::Subscript if self.is_view(part) => return false,
                SyntaxKind::Subscript => {
                    let whole = self.typed.expressions.get(&Key(whole));
                    match whole.map(|ty| ty.kind(self.db)) {
                        Some(TypeKind::Str | TypeKind::TextArray) => return false,
                        Some(TypeKind::Tuple(_)) => {}
                        _ => return true,
                    }
                }
                _ => return false,
            }
            part = whole;
        }
        false
    }

    /// `value if condition else other`: both branches have one type, or, where the context
    /// needs a type, both fit it and the expression has that type. So `None if c else x`
    /// is an `f64 | None` where one is expected, as each branch alone would be.
    pub(super) fn conditional(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let condition = self.tree.child(node, Role::Condition);
        self.condition(condition);
        let (yes, no) = condition
            .map(|condition| self.facts(condition))
            .unwrap_or_default();
        let entry = self.state.narrowed.clone();
        self.assume(&yes);
        let first = self.tree.child(node, Role::Value);
        let value = first.map(|value| self.expression(value, expected));
        self.state.narrowed.clone_from(&entry);
        self.assume(&no);
        let second = self.tree.child(node, Role::Else);
        let other = second.map(|other| self.expression(other, expected.or(value)));
        self.state.narrowed = entry;
        let Some(value) = value else {
            return self.lowerer.unknown();
        };
        // Either branch, or the type the context gives, may move: `None if c else xs` lent as a
        // `list[i64] | None` moves `xs` into the temporary (roadmap 1.9.456, Neon's #1365).
        if [Some(value), other, expected]
            .into_iter()
            .flatten()
            .any(|ty| self.moves(ty))
        {
            self.conditionals.insert(node);
        }
        let Some(other) = other else {
            return value;
        };
        if let (Some(first), Some(second)) = (first, second)
            && self.chooses_function(node, (first, value), (second, other))
        {
            return self.lowerer.unknown();
        }
        if relations::compatible(self.db, value, other) {
            return value;
        }
        if let Some(expected) = expected
            && relations::compatible(self.db, expected, value)
            && relations::compatible(self.db, expected, other)
        {
            return expected;
        }
        let message = format!(
            "both branches must have one type, found {}",
            self.found_pair(value, other)
        );
        let missing = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::None);
        let reason = match (missing(value), missing(other)) {
            (true, _) | (_, true) => {
                let some = if missing(value) { other } else { value };
                if matches!(some.kind(self.db), TypeKind::Function { .. }) {
                    return self.lowerer.error(
                        node,
                        &message,
                        "branches differ",
                        Some(
                            "a function or `None` cannot be chosen by a condition yet: write the \
                             call with it and the call without it in an `if` and its `else`",
                        ),
                    );
                }
                let some = self.show(some);
                Some(format!(
                    "a value or `None` needs its type written where it is assigned: \
                     `name: {some} | None = ...`"
                ))
            }
            _ => self.function_note(value, other),
        };
        self.lowerer
            .error(node, &message, "branches differ", reason.as_deref())
    }
}
