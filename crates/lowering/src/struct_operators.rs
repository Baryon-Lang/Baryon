//! Operators on structs, each of which the checker recorded as a call of the struct's own
//! method (decisions 0058 and 0081): `a + b` as `a.__add__(b)` or `b.__radd__(a)`, `-a` as
//! `a.__neg__()`, `a < b` as `a.__lt__(b)` or `b.__gt__(a)`, and `a += b` as `a.__iadd__(b)`.
//!
//! The call is on the operator's own node with the operands as its arguments, the method's
//! receiver first, so it is built as any call is (the `calls` module): each operand is
//! borrowed, or changed in place, as the method's parameters say, a temporary operand is
//! dropped after the call, and the operands are computed in source order, left before right,
//! even when the right one is the receiver.

use crate::builder::Builder;
use mir::{Operand, Place, Rvalue, UnaryOperator};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Callee, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether the checker recorded the operator, comparison link or in-place statement
    /// `node` as a call of a struct's operator method.
    pub(crate) fn is_operator_call(&self, node: NodeId) -> bool {
        self.operator_method(node).is_some()
    }

    /// Whether `node` is an operator or a comparison that calls a struct's operator method.
    pub(crate) fn is_struct_operator(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            // A property read, `t.jd`, is recorded as a call the same way (decision 0083).
            // So is an item of a struct, `x[i]`, that is a new value (decision 0101).
            SyntaxKind::BinaryOperation
            | SyntaxKind::UnaryOperation
            | SyntaxKind::Attribute
            | SyntaxKind::Subscript => self.is_operator_call(node) && !self.is_class_element(node),
            SyntaxKind::Compare => self.is_struct_comparison(node),
            _ => false,
        }
    }

    /// Writes the operator or comparison `node`, which [`Self::is_struct_operator`] holds
    /// for, to `place`. An operator on a struct is a call of its method (decision 0081),
    /// whatever it gives, so it comes before the forms chosen by the result's type.
    pub(crate) fn struct_operator(&mut self, place: Place, node: NodeId) {
        if self.tree.kind(node) == SyntaxKind::Compare {
            self.compare(&place, node);
        } else {
            self.call(place, node);
        }
    }

    /// Whether any link of the comparison chain `node` is a struct's operator method.
    pub(crate) fn is_struct_comparison(&self, node: NodeId) -> bool {
        self.tree
            .children_with(node, Role::Item)
            .any(|link| self.is_operator_call(link))
    }

    /// The name of the operator method the checker recorded for `node`, such as `__add__`, or
    /// `None` when it recorded no method call there.
    pub(crate) fn operator_method(&self, node: NodeId) -> Option<&'db str> {
        let Callee::Method(item) = self.typed.call(node)?.callee else {
            return None;
        };
        let file = item.file(self.db);
        let tree = self.db.parse(file).tree();
        Some(tree.text(item.name(self.db), file.source(self.db).text()))
    }

    /// The comparison link `node`, with operator `operator`, on a struct, into `place`: the
    /// call of its method, whatever that gives. `a != b` whose classes define no `__ne__`
    /// was recorded as a call of `__eq__`, and is `not` of what that gives, as in Python. So
    /// is `a not in b`, recorded as a call of `b.__contains__(a)` (decision 0101).
    pub(crate) fn struct_comparison(&mut self, place: Place, operator: Operator, node: NodeId) {
        let negated = operator == Operator::NotIn
            || operator == Operator::NotEqual && self.operator_method(node) == Some("__eq__");
        if !negated {
            return self.call(place, node);
        }
        let equal = self.temporary(self.boolean_type(), node);
        self.call(Place::from(equal), node);
        let equal = Operand::Copy(Place::from(equal));
        self.assign(place, Rvalue::Unary(UnaryOperator::Not, equal), node);
    }

    /// Whether the method the checker recorded for the in-place operator `statement` is one that
    /// changes its target, such as `__iadd__`.
    pub(crate) fn changes_in_place(&self, statement: NodeId) -> bool {
        self.operator_method(statement)
            .is_some_and(|name| name.starts_with("__i"))
    }

    /// `target op= value` on a struct, the statement `statement`. An in-place method, such as
    /// `__iadd__`, changes the target where it is and gives nothing. Any other method the
    /// checker recorded is the binary one: its result replaces the target's value, which is
    /// dropped first when it owns memory, after the result was computed from it. The target is
    /// read by the call and then written, so the call it starts from, `load()` in
    /// `load().speed += b`, and the indices in it, `next()` in `items[next()] += b`, are
    /// computed once, first (roadmap 1.9.2237); each of the two checks the indices against the
    /// target's length, which the value may have changed in between.
    pub(crate) fn struct_augmented(&mut self, statement: NodeId, target: NodeId) {
        if self.changes_in_place(statement) {
            let nothing = Type::new(self.db, TypeKind::None);
            let result = self.temporary(nothing, statement);
            return self.call(Place::from(result), statement);
        }
        let ty = self.ty(target);
        let early = self.compute_target(target);
        let result = self.temporary(ty, statement);
        self.call(Place::from(result), statement);
        let Some(place) = self.place(target) else {
            return self.unsupported(statement, "this target of an in-place operator");
        };
        let value = Operand::Move(Place::from(result));
        if self.needs_drop(ty) {
            self.replace(place, value, target);
        } else {
            self.assign(place, Rvalue::Use(value), statement);
        }
        self.forget_evaluated(&early);
    }
}
