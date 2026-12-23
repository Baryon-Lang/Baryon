//! Conditional expressions, `value if condition else other`: their type, and lending through
//! one (language reference, "Values and references",
//! "Moves"). A conditional of a type that moves, such as a `str`, is computed
//! into a temporary that the statement frees. When the value is kept, by an assignment, a
//! return or an `Owned` argument, a branch that names a variable moves out of it, and the
//! `moves` module checks that move. When the value is only lent, to a read-only parameter, a
//! method, an operator or `print`, a branch that names a variable would be freed with the
//! temporary while the variable still holds it. Until lowering can lend the branch that runs
//! in place, that is an error (roadmap 1.9.22):
//!
//! ```text
//! error: a conditional expression cannot lend `name` yet
//!   --> main.byn:10:40
//!    |
//! 10 |     return size(name[0:1] if long else name)
//!    |                                        ^^^^ freed with the conditional's value
//!    = note: lend a copy, `name.copy()`, or choose with an `if` statement and pass `name` itself
//! ```
//!
//! A part of a temporary, `names()[0]`, is the same: the list frees it too, so it is reported as
//! well (roadmap 1.9.1430). A branch that builds a new value, `name[0:1]`, `name + "s"` or a
//! literal, lends nothing and is never reported.

use super::{Body, relations};
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Key, Type, TypeKind};

impl<'db> Body<'db> {
    /// Reports each conditional expression of a type that moves that was only lent, not
    /// kept, and has a branch naming a variable or a part of a temporary. Runs once the body is
    /// checked, when every keeping use has been seen. A conditional inside a branch of another is
    /// judged with it.
    pub(super) fn lent_conditionals(&mut self) {
        let tree = self.tree;
        let nested: Vec<NodeId> = self
            .conditionals
            .iter()
            .flat_map(|&node| {
                [Role::Value, Role::Else]
                    .into_iter()
                    .filter_map(move |role| tree.child(node, role))
            })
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
            let text = self.tree.text(branch, self.text);
            let message = format!("a conditional expression cannot lend `{text}` yet");
            // A file has no copy, nor has a struct without a `copy` method.
            let file = self.typed.expressions.get(&Key(branch)).is_some_and(|ty| {
                ty.kind(self.db) == &TypeKind::Standard(types::StandardType::File)
            });
            let hint = match self.copy_of(branch) {
                Some(copy) if !file => format!(
                    "lend a copy, `{copy}`, or choose with an `if` statement and pass `{text}` \
                     itself"
                ),
                _ => format!("choose with an `if` statement and pass `{text}` itself"),
            };
            self.lowerer.error(
                branch,
                &message,
                "freed with the conditional's value",
                Some(&hint),
            );
        }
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
        let reason = self.function_note(value, other);
        self.lowerer
            .error(node, &message, "branches differ", reason.as_deref())
    }
}
