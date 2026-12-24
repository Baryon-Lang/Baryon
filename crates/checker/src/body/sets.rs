//! Sets (language reference, "Sets", roadmap 1.7.97): displays, comprehensions, `set(values)`,
//! the methods and the operators.
//!
//! A `set[T]` holds each element once, in insertion order. It is a `dict` with no values
//! ([`Type::set`]), so it follows the `dicts` module's rules: an element is what a key may be, a
//! display moves its elements in, and `s.add(x)`, a comprehension and `set(values)` copy an
//! element that a variable still holds. Loops, `in`, `len` and `print` are the `dict`'s own.
//!
//! ```text
//! error: `f64` cannot be an element of a set
//!  --> seen.byn:2:16
//!   |
//! 2 |     seen: set[f64] = set()
//!   |               ^^^ a float element
//! ```

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use super::keys::{Holder, key_error};
use super::relations;
use database::Definition;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Mode, Type, TypeKind};

/// The methods a `set` has, for the error on any other.
const SET_METHODS: &str = "`add`, `remove`, `discard`, `update`, `clear` and `copy`";

/// What to write for `set()` where nothing says what the set holds.
const WRITTEN: &str = "for example `seen: set[str] = set()`";

/// What to write for an element read by its position.
const SORTED_FIRST: &str = "put its elements in order first: `sorted(s)[0]`";

impl<'db> Body<'db> {
    /// `{a, b, ...}`: a `set` whose elements share one type, taken from the context or the first
    /// element. Each element moves in, as into a list.
    pub(super) fn set_display(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let written = expected.and_then(|ty| ty.set_item(self.db));
        let mut item = written;
        for element in self
            .tree
            .children_with(node, Role::Item)
            .collect::<Vec<_>>()
        {
            if self.tree.kind(element) == SyntaxKind::Starred {
                // The syntax check has reported it.
                continue;
            }
            let found = self.expression(element, item);
            self.consume(element, found);
            match item {
                None => {
                    if let Some(error) = self.element_refused(element, found) {
                        return error;
                    }
                    item = Some(found);
                }
                Some(first) if !relations::compatible(self.db, first, found) => {
                    let message = format!(
                        "the elements of a set must share one type, found {}",
                        self.found_pair(first, found)
                    );
                    self.lowerer
                        .error(element, &message, "a different type", None);
                }
                Some(_) => {}
            }
        }
        match item {
            Some(item) => Type::set(self.db, item),
            None => self.lowerer.unknown(),
        }
    }

    /// `{x for ...}`: a `set` whose element type comes from the context or from the element
    /// expression. The element is borrowed and copied in when it is new, as a dict
    /// comprehension's key is.
    pub(super) fn set_comprehension(
        &mut self,
        node: NodeId,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let written = expected.and_then(|ty| ty.set_item(self.db));
        let clauses: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let value = self.tree.child(node, Role::Value);
        let item = self.comprehension_clauses(&clauses, &mut |body| {
            let Some(value) = value else {
                return body.lowerer.unknown();
            };
            let found = body.expression(value, written);
            let Some(written) = written else {
                return found;
            };
            body.expect(value, written, found, "the set's elements are");
            written
        });
        let refused = value.and_then(|value| self.element_refused(value, item));
        refused.unwrap_or_else(|| Type::set(self.db, item))
    }

    /// `set()`, an empty set of the type the context gives, or `set(values)`, a set of a copy of
    /// each element a `for` loop over `values` gives.
    pub(super) fn set_call(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let expected = expected.map(|ty| match ty.kind(self.db) {
            TypeKind::Optional(value) => *value,
            _ => ty,
        });
        let (&[values], []) = (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) else {
            if arguments.positional.is_empty() && arguments.keywords.is_empty() {
                return match expected {
                    Some(ty)
                        if ty.set_item(self.db).is_some()
                            || matches!(ty.kind(self.db), TypeKind::Unknown) =>
                    {
                        ty
                    }
                    _ => self.lowerer.error(
                        node,
                        "an empty set needs its type written",
                        "the element type is unknown",
                        Some(WRITTEN),
                    ),
                };
            }
            self.untyped(arguments);
            let hint = "write the elements in braces, `{1, 2}`, or pass one collection";
            return self.lowerer.error(
                node,
                "`set` takes one collection",
                "wrong number of values",
                Some(hint),
            );
        };
        let ty = match self.walked_call(values) {
            Some(list) => list,
            None => self.expression(values, None),
        };
        if self.maybe_none(values, ty) || relations::is_unknown(self.db, ty) {
            return self.lowerer.unknown();
        }
        let made = self.made_from(values, ty).map(|list| list.kind(self.db));
        let Some(&TypeKind::List(item)) = made else {
            let message = format!("`set` of `{}` is not built yet", self.show(ty));
            let hint = "a set of one value is `{x}`; loop over a file or an iterator class and \
                        call `add`";
            return self
                .lowerer
                .error(values, &message, "not built yet", Some(hint));
        };
        let refused = self.element_refused(values, item);
        refused.unwrap_or_else(|| Type::set(self.db, item))
    }

    /// A method call on a `set` whose receiver is the expression `receiver` of type `base` and
    /// whose elements are of type `item`: the result's type. Every method but `copy` changes the
    /// receiver.
    pub(super) fn set_method(
        &mut self,
        node: NodeId,
        (receiver, base): (NodeId, Type<'db>),
        item: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let positional = arguments.positional.as_slice();
        let nothing = Type::new(self.db, TypeKind::None);
        match (name, positional, arguments.keywords.as_slice()) {
            ("add" | "remove" | "discard", &[element], []) => {
                let found = self.expression(element, Some(item));
                self.expect(element, item, found, "the set's elements are");
                self.change(receiver);
                nothing
            }
            ("update", &[other], []) => {
                let context = self.set_context(other, base).unwrap_or(base);
                let found = self.expression(other, Some(context));
                self.expect(other, base, found, "`update` takes a set of the same type,");
                self.set_changed_by((receiver, base), other);
                nothing
            }
            ("clear", [], []) => {
                self.change(receiver);
                nothing
            }
            ("copy", [], []) => base,
            _ => {
                self.untyped(arguments);
                let hint = match name {
                    "union" => "write `a | b`".to_owned(),
                    "intersection" => "write `a & b`".to_owned(),
                    "difference" => "write `a - b`".to_owned(),
                    "symmetric_difference" => "write `a ^ b`".to_owned(),
                    "issubset" => "write `a <= b`".to_owned(),
                    "issuperset" => "write `a >= b`".to_owned(),
                    "isdisjoint" => "write `len(a & b) == 0`".to_owned(),
                    "intersection_update" => "write `a &= b`".to_owned(),
                    "difference_update" => "write `a -= b`".to_owned(),
                    "symmetric_difference_update" => "write `a ^= b`".to_owned(),
                    _ => format!("a set has {SET_METHODS}"),
                };
                let message = format!(
                    "`{}` has no method `{name}` taking these arguments",
                    self.show(base)
                );
                self.lowerer
                    .error(node, &message, "not defined", Some(&hint))
            }
        }
    }

    /// The type of `left operator right` when both are sets of one type and `operator` is `|`,
    /// `&`, `-` or `^`: a new set. `None` for anything else, which other rules judge.
    pub(super) fn sets_combined(
        &self,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Type<'db>> {
        (left == right && left.set_item(self.db).is_some() && is_set_operator(operator))
            .then_some(left)
    }

    /// Checks `target op= value` on a set of type `current`, `value` having the type `found`,
    /// and returns whether the statement is that one. The target changes where it is, so the
    /// value must be another set.
    pub(super) fn set_changed_in_place(
        &mut self,
        operator: Operator,
        (target, current): (NodeId, Type<'db>),
        (value, found): (NodeId, Type<'db>),
    ) -> bool {
        if self.sets_combined(operator, current, found).is_none() {
            return false;
        }
        self.set_changed_by((target, current), value);
        true
    }

    /// Records that the set `receiver`, of type `ty`, changes while `other`, a set of the same
    /// type, is read: `s.update(s)` would step through the set it changes, so it is an overlap.
    fn set_changed_by(&mut self, (receiver, ty): (NodeId, Type<'db>), other: NodeId) {
        let passed = |node, mode| Passed { node, mode, ty };
        self.pass(&[passed(receiver, Mode::InOut), passed(other, Mode::Borrow)]);
    }

    /// Checks a comparison of two sets, `==`, `!=` and the four that ask whether one holds the
    /// other, and returns whether it is one.
    pub(super) fn compared_sets(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> bool {
        let (Some(_), Some(_)) = (left.set_item(self.db), right.set_item(self.db)) else {
            return false;
        };
        let compares = matches!(
            operator,
            Operator::Equal
                | Operator::NotEqual
                | Operator::Less
                | Operator::LessEqual
                | Operator::Greater
                | Operator::GreaterEqual
        );
        if compares && !relations::compatible(self.db, left, right) {
            let message = format!(
                "`{}` cannot compare `{}` and `{}`",
                operator.symbol(),
                self.show(left),
                self.show(right)
            );
            self.lowerer.error(node, &message, "different types", None);
        }
        compares
    }

    /// The type to give `node`, written beside a set of type `other`: that type for a display, a
    /// comprehension, a call of `set` or an operation on them, so `ids == {1, 2}` and
    /// `ids |= set()` take the type of `ids`. `None` for any other pair.
    pub(super) fn set_context(&self, node: NodeId, other: Type<'db>) -> Option<Type<'db>> {
        other.set_item(self.db)?;
        let written = match self.tree.kind(node) {
            SyntaxKind::Set | SyntaxKind::SetComprehension | SyntaxKind::BinaryOperation => true,
            SyntaxKind::Call => self.tree.child(node, Role::Function).is_some_and(|name| {
                matches!(
                    self.lowerer.definition(name),
                    Some(Definition::Builtin("set"))
                )
            }),
            _ => false,
        };
        written.then_some(other)
    }

    /// The type of `d[k]` at `node`, `base` being a `dict` with `entry`'s key and value types, or
    /// the error for a set, which looks the same to every other rule.
    pub(super) fn keyed_item(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        entry: (Type<'db>, Type<'db>),
        indices: &[NodeId],
    ) -> Type<'db> {
        if base.set_item(self.db).is_some() {
            return self.set_subscript(node, indices);
        }
        self.dict_subscript(node, entry, indices)
    }

    /// Reports `s[i]` at `node` on a set, which has no positions and no values.
    fn set_subscript(&mut self, node: NodeId, indices: &[NodeId]) -> Type<'db> {
        for &index in indices {
            if self.tree.kind(index) != SyntaxKind::Slice {
                self.expression(index, None);
            }
        }
        self.lowerer.error(
            node,
            "a set has no index",
            "a set is not read by position",
            Some(SORTED_FIRST),
        )
    }

    /// Reports `{}` at `node` where a set is expected: as in Python, it is an empty `dict`.
    pub(super) fn braces_for_set(&mut self, node: NodeId) -> Type<'db> {
        self.lowerer.error(
            node,
            "`{}` is an empty dict, not an empty set",
            "a dict",
            Some("write an empty set as `set()`"),
        )
    }

    /// Reports an element of type `item`, first seen at `node`, that a set cannot hold.
    fn element_refused(&mut self, node: NodeId, item: Type<'db>) -> Option<Type<'db>> {
        let (message, label, hint) = key_error(self.db, item, Holder::Set)?;
        Some(self.lowerer.error(node, &message, label, Some(&hint)))
    }
}

/// Whether `operator` makes a set of two: `|`, `&`, `-` and `^`.
pub(super) fn is_set_operator(operator: Operator) -> bool {
    matches!(
        operator,
        Operator::BitOr | Operator::BitAnd | Operator::Subtract | Operator::BitXor
    )
}
