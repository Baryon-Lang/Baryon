//! Fields that cannot be moved out on their own, for the `moves` module: a field of a list or
//! array element, `people[0].name`, and a field of a value whose class has `__del__`, which
//! needs the whole value when it runs (decision 0063, part 6), at any depth: `o.inner.s` is
//! part of `o` (roadmap 1.9.924).

use super::Body;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Key, TypeKind};

impl Body<'_> {
    /// Whether the field access `node` reads a field of an element, as `people[0].name` and
    /// `grid[i].cell.label` do: whether a subscript sits between it and its variable.
    pub(super) fn inside_element(&self, node: NodeId) -> bool {
        let mut place = node;
        while let Some(value) = self.tree.child(place, Role::Value) {
            match self.tree.kind(value) {
                SyntaxKind::Subscript => return true,
                SyntaxKind::Attribute => place = value,
                _ => return false,
            }
        }
        false
    }

    /// Whether the field access `node` reads a field of a value whose class has `__del__`, or
    /// of an embedded struct with `__del__` that the field was found through, which needs the
    /// whole value when it runs (decision 0063, part 6). Every value up the chain counts:
    /// `o.inner.s` is part of `o`, whose `__del__` reads it (roadmap 1.9.924). Before, only
    /// `o.inner`'s class was asked, and moving `o.inner.s` out let `Outer.__del__` read it
    /// after it was freed and free it again.
    pub(super) fn field_of_destructor(&self, node: NodeId) -> bool {
        let mut place = node;
        loop {
            if self.field_of_own_destructor(place) {
                return true;
            }
            match self.tree.child(place, Role::Value) {
                Some(value) if self.tree.kind(value) == SyntaxKind::Attribute => place = value,
                _ => return false,
            }
        }
    }

    /// Whether the field access `node` reads a field of its value directly, or through the
    /// embedded structs it was found through, where that value's class has `__del__`.
    pub(super) fn field_of_own_destructor(&self, node: NodeId) -> bool {
        let Some(value) = self.tree.child(node, Role::Value) else {
            return false;
        };
        let Some(ty) = self.typed.expressions.get(&Key(value)).copied() else {
            return false;
        };
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return false;
        };
        let package = self.lowerer.package;
        let mut current = nominal.clone();
        if crate::destructors::own_destructor(self.db, package, &current).is_some() {
            return true;
        }
        // `o.items` found through `inner: Embed[Inner]` is a field of `Inner` too, so moving
        // it out is moving out of an `Inner` whose `__del__` needs it (roadmap 1.9.148).
        for &position in self.typed.promotion(node) {
            let Some((_, inner)) = crate::embed::embedded(self.db, package, &current)
                .into_iter()
                .find(|&(index, _)| index == position)
            else {
                return false;
            };
            if crate::destructors::own_destructor(self.db, package, &inner).is_some() {
                return true;
            }
            current = inner;
        }
        false
    }

    /// Whether moving the field `moved` takes the whole value out of its variable, as moving
    /// `ob.a` after `if ob is not None:` does (lowering's `unwrapped_field`), and `other` is in
    /// that variable. Such a move overlaps every place in the variable, not only its own
    /// field: `p.a = take(p.b)` stored into a value the move had already freed (roadmap
    /// 1.9.1009, Neon's issue #1381).
    pub(super) fn takes_whole(&self, moved: NodeId, other: NodeId) -> bool {
        let Some((root, steps)) = self.place(moved) else {
            return false;
        };
        !steps.is_empty()
            && self.narrowed_root(moved, root)
            && (self.places(other).iter()).any(|&(other_root, _)| root == other_root)
    }

    /// Whether the place `node`, in the variable `root`, reads a value narrowed from `T | None`
    /// to `T`, so moving a field of it takes the whole value: after `if x is not None:`, or
    /// inside `x.a if x is not None else ...` or `x is not None and ...`. Such an expression
    /// ends its own narrowing, but lowering's `unwrapped_field` still takes the field out of
    /// the optional, by the type recorded for `x` there (roadmap 1.9.1188, Neon's issue #1637).
    pub(super) fn narrowed_root(&self, node: NodeId, root: NodeId) -> bool {
        if self.state.narrowed.contains_key(&root) {
            return true;
        }
        let mut name = node;
        while self.tree.kind(name) == SyntaxKind::Attribute {
            let Some(value) = self.tree.child(name, Role::Value) else {
                return false;
            };
            name = value;
        }
        let (Some(&read), Some(&held)) = (
            self.typed.expressions.get(&Key(name)),
            self.locals.get(&root),
        ) else {
            return false;
        };
        matches!(held.kind(self.db), &TypeKind::Optional(value) if value == read)
    }

    /// Whether `moved` overlaps `other`, or moves a narrowed field and so takes the whole
    /// variable `other` is in (`takes_whole`).
    pub(super) fn reaches(&self, moved: NodeId, other: NodeId) -> bool {
        self.overlaps(moved, other) || self.takes_whole(moved, other)
    }

    /// The first move a statement's calls make, `(argument, call, changed)` in `claims`, of a
    /// field that takes its whole narrowed variable (`takes_whole`), with its call and a
    /// target of the same statement in that variable. A field moved out of a narrowed variable
    /// takes its whole value, so an assignment into another part of it, `p.a = take(p.b)`,
    /// would store into the value the move took (roadmap 1.9.1009). A target that is the
    /// whole variable, `cur = cur.next`, stores into no part of the value the move took: it
    /// binds the variable afresh, as walking a linked list does (roadmap 1.9.481, Neon's
    /// issue #1650).
    pub(super) fn store_after_whole_move(
        &self,
        claims: &[(NodeId, NodeId, bool)],
        targets: &[NodeId],
    ) -> Option<(NodeId, NodeId, NodeId)> {
        claims
            .iter()
            .filter(|claim| !claim.2)
            .find_map(|&(argument, call, _)| {
                let target = targets.iter().find(|&&target| {
                    self.place(target)
                        .is_some_and(|(_, steps)| !steps.is_empty())
                        && self.takes_whole(argument, target)
                })?;
                Some((argument, call, *target))
            })
    }

    /// Reports `used`, another part of the narrowed variable whose field `argument` the call
    /// `call` moves, and with it the whole value (`takes_whole`). Splitting the statement
    /// would not help, since the variable stays moved, so the note offers a copy instead.
    pub(super) fn whole_taken(&mut self, argument: NodeId, call: NodeId, used: NodeId) {
        let name = self.tree.text(argument, self.text);
        let used_name = self.tree.text(used, self.text);
        let root = name.split('.').next().unwrap_or(name);
        let diagnostic = Diagnostic::error(format!(
            "`{name}` is moved by a call in this statement, and with it all of `{root}`, \
             which the statement also uses"
        ))
        .with_primary(self.tree.span(used), format!("`{used_name}` is used here"))
        .with_secondary(
            self.tree.span(call),
            format!("this call moves all of `{root}`"),
        )
        .with_note(format!(
            "moving a field out of `{root}` after a check for `None` takes the whole value; \
             to keep `{root}`, move a copy: `{name}.copy()`"
        ));
        self.lowerer.diagnostics.push(diagnostic);
        self.offer_copy(argument);
    }

    /// Reports a key or index of the statement's target that reads a narrowed variable the
    /// statement's own value moves, `d[up(n.name)] = n` after `if n is not None:`, and returns
    /// whether it did. A statement that holds a call computes its value before its target, as
    /// Python does, and moving out of a narrowed variable takes and frees its whole value, so
    /// the key read freed memory (roadmap 1.9.1152, Neon's issue #1571). A statement with no
    /// call computes its target's keys and indices first, where no one can tell the order
    /// apart, so `d[n.name] = n` stays allowed. So does one whose only calls are hidden, a
    /// property read or a struct's operator, and all on one side: `d[n.label] = n` computes the
    /// key first (roadmap 1.9.2102). This is the rule of lowering's `value_before_target`.
    pub(super) fn key_after_narrowed_move(
        &mut self,
        (statement, calls): (NodeId, &[NodeId]),
        claims: &[(NodeId, NodeId, bool)],
        targets: &[NodeId],
        uses: &[NodeId],
    ) -> bool {
        if calls.is_empty() && !self.hidden_calls_on_both_sides(statement) {
            return false;
        }
        let keys: Vec<_> = self
            .tree
            .children_with(statement, Role::Target)
            .map(|target| self.tree.span(target))
            .collect();
        for &(argument, call, changed) in claims {
            let Some((root, _)) = self.place(argument) else {
                continue;
            };
            if call != statement || changed || !self.narrowed_root(argument, root) {
                continue;
            }
            let read = uses.iter().copied().find(|&used| {
                let span = self.tree.span(used);
                !targets.contains(&used)
                    && keys
                        .iter()
                        .any(|key| key.start() <= span.start() && span.end() <= key.end())
                    && self.place(used).is_some_and(|(other, _)| other == root)
            });
            if let Some(used) = read {
                let hidden = self
                    .tree
                    .children_with(statement, Role::Target)
                    .find_map(|target| self.hidden_call_around(target, used));
                self.key_after_move(argument, hidden.unwrap_or(used));
                return true;
            }
        }
        false
    }

    /// Whether both the target and the value of the assignment `statement` hold a hidden call: a
    /// property read, a struct's operator or a library's subscript, which the checker records as
    /// a call though none is written.
    fn hidden_calls_on_both_sides(&self, statement: NodeId) -> bool {
        let mut targets = self.tree.children_with(statement, Role::Target);
        let mut values = self.tree.children_with(statement, Role::Value);
        targets.any(|target| self.holds_recorded_call(target))
            && values.any(|value| self.holds_recorded_call(value))
    }

    /// Whether the checker recorded a call at `node` or anywhere inside it.
    fn holds_recorded_call(&self, node: NodeId) -> bool {
        self.typed.calls.contains_key(&Key(node))
            || self
                .tree
                .children(node)
                .any(|child| self.holds_recorded_call(child))
    }

    /// The outermost hidden call in `node` that reads the place `used`, `n.tag` or `n + 1` for
    /// `n`, which an error names rather than the place alone; `None` when there is none.
    fn hidden_call_around(&self, node: NodeId, used: NodeId) -> Option<NodeId> {
        let (span, inner) = (self.tree.span(node), self.tree.span(used));
        if span.start() > inner.start() || inner.end() > span.end() {
            return None;
        }
        if self.tree.kind(node) != SyntaxKind::Call && self.typed.calls.contains_key(&Key(node)) {
            return Some(node);
        }
        self.tree
            .children(node)
            .find_map(|child| self.hidden_call_around(child, used))
    }

    /// Reports `used`, in a key or index of the target, which reads the narrowed variable
    /// that the statement's value `moved` takes (`key_after_narrowed_move`).
    fn key_after_move(&mut self, moved: NodeId, used: NodeId) {
        let name = self.tree.text(moved, self.text);
        let used_name = self.tree.text(used, self.text);
        let root = name.split('.').next().unwrap_or(name);
        let message = if name == root {
            format!("`{name}` is moved by this statement, and its target reads it after the move")
        } else {
            format!(
                "`{name}` is moved by this statement, and with it all of `{root}`, which its \
                 target reads after the move"
            )
        };
        let diagnostic = Diagnostic::error(message)
            .with_primary(self.tree.span(used), format!("`{used_name}` is read here"))
            .with_secondary(
                self.tree.span(moved),
                format!("`{name}` is moved here, first"),
            )
            .with_note(format!(
                "a statement with a call computes its value before its target, as Python does, \
             and after a check for `None` the move takes all of `{root}`; read the key in a \
             statement of its own first: `key = {used_name}`"
            ));
        self.lowerer.diagnostics.push(diagnostic);
    }

    /// Reports a field of a narrowed variable moved into a list, tuple, set or dict display,
    /// `[n.name, "x"][1]`, in a statement that also uses another part of that variable,
    /// `foo(n.tag, [n.name, "x"][1])`, and returns whether it did. The move takes and frees
    /// the whole value where the display stands, so the other use read freed memory, or
    /// reused memory that printed the wrong text (roadmap 1.9.1183, Neon's issue #1618). A
    /// display passed to a read-only parameter, or computed outside any call, is no claim for
    /// the statement rule, which checked only changes beside it.
    pub(super) fn display_takes_whole(
        &mut self,
        statement: NodeId,
        claimed: &[(NodeId, bool)],
        held: &[NodeId],
    ) -> bool {
        let moved = claimed
            .iter()
            .filter(|&&(_, changed)| !changed)
            .map(|&(node, _)| node)
            .chain(held.iter().copied());
        let displayed: Vec<NodeId> = moved
            .filter(|&node| self.displayed(statement, node))
            .collect();
        for node in displayed {
            let Some((root, steps)) = self.place(node) else {
                continue;
            };
            if steps.is_empty() || !self.narrowed_root(node, root) {
                continue;
            }
            let (mut calls, mut places) = (Vec::new(), Vec::new());
            self.statement_parts(statement, true, &mut calls, &mut places);
            // A store into the variable, `p.b = look([p.a])`, is the store rules' to report.
            let targets: Vec<NodeId> = self.tree.children_with(statement, Role::Target).collect();
            let span = self.tree.span(node);
            let used = places.into_iter().find(|&used| {
                let inner = self.tree.span(used);
                let inside = span.start() <= inner.start() && inner.end() <= span.end();
                !inside
                    && !targets.contains(&used)
                    && self.place(used).is_some_and(|(other, _)| other == root)
            });
            let Some(used) = used else {
                continue;
            };
            let name = self.tree.text(node, self.text);
            let used_name = self.tree.text(used, self.text);
            let root = name.split('.').next().unwrap_or(name);
            let diagnostic = Diagnostic::error(format!(
                "`{name}` is moved into a display in this statement, and with it all of \
                 `{root}`, which the statement also uses"
            ))
            .with_primary(self.tree.span(used), format!("`{used_name}` is used here"))
            .with_secondary(span, format!("this moves all of `{root}`"))
            .with_note(format!(
                "moving a field out of `{root}` after a check for `None` takes the whole value; \
                 to keep `{root}`, move a copy: `{name}.copy()`"
            ));
            self.lowerer.diagnostics.push(diagnostic);
            self.offer_copy(node);
            return true;
        }
        false
    }

    /// Whether `node` is an item of a list, tuple or set display, or a key or value of a dict
    /// display, inside `within`, a statement; nested statements are their own.
    fn displayed(&self, within: NodeId, node: NodeId) -> bool {
        let mut stack = vec![within];
        while let Some(parent) = stack.pop() {
            let kind = self.tree.kind(parent);
            if parent != within && kind.is_statement() {
                continue;
            }
            let display = matches!(
                kind,
                SyntaxKind::List
                    | SyntaxKind::Tuple
                    | SyntaxKind::Set
                    | SyntaxKind::DictionaryEntry
            );
            if display
                && self
                    .tree
                    .children(parent)
                    .any(|child| self.item_is(child, node))
            {
                return true;
            }
            stack.extend(self.tree.children(parent));
        }
        false
    }

    /// Whether `item`, a display item, is `node` or picks it: `[n.name if flag else "x"]`
    /// moves `n.name` into the display as surely as `[n.name]` when the condition holds.
    fn item_is(&self, item: NodeId, node: NodeId) -> bool {
        if item == node {
            return true;
        }
        self.tree.kind(item) == SyntaxKind::Conditional
            && [Role::Value, Role::Else].into_iter().any(|role| {
                self.tree
                    .children_with(item, role)
                    .any(|branch| self.item_is(branch, node))
            })
    }
}
