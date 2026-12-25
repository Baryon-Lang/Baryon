//! Operators on structs: each becomes a call of the struct's own method, found before the
//! program runs, so it costs what the call costs (decisions 0058 and 0081, roadmap 3.34).
//!
//! - `a + b` calls `a.__add__(b)` when `a`'s class defines an `__add__` that takes `b`, or
//!   else `b.__radd__(a)`, the reflected form, so `2.0 * v` reaches `v.__rmul__(2.0)`. The
//!   left operand's method comes first, as in Python.
//! - `-a` calls `a.__neg__()`, and `abs(a)` calls `a.__abs__()`.
//! - `a < b` calls `a.__lt__(b)`, or else `b.__gt__(a)`. `a != b` with no `__ne__` on either
//!   side is `not (a == b)`. In a chain, `a < b < c`, each link must give a `bool`.
//! - `a += b` calls `a.__iadd__(b)`, which changes `a` where it is, or with no `__iadd__`
//!   that takes `b` it is `a = a + b`.
//!
//! Each is recorded as a method call on the operator's own node, which lowering builds as it
//! builds any call (the `operator_methods` module finds the method and records the call).
//!
//! A value of a type parameter bounded by one of the program's own traits, `[T: Ring]`,
//! answers the operators whose methods the trait lists, the same way: each instance calls the
//! method of the type it is given (point 7).

use super::operator_methods::{Operand, binary_dunders, comparison_dunders, unary_dunder};
use super::{Body, relations};
use database::Definition;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Mode, Parameter, Primitive, Signature, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `left op right` at `node` when either operand is a struct, after recording
    /// the call of the method that computes it; `None` when neither is, so the built-in
    /// operators apply. No method on either side is an error.
    pub(super) fn struct_binary(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Option<Type<'db>> {
        if !self.has_operators(left.1) && !self.has_operators(right.1) {
            return None;
        }
        let symbol = operator.symbol();
        let Some((forward, reflected)) = binary_dunders(operator) else {
            let message = format!(
                "`{symbol}` cannot combine `{}` and `{}`",
                self.show(left.1),
                self.show(right.1)
            );
            return Some(
                self.lowerer
                    .error(node, &message, "no such operation", None),
            );
        };
        if let Some(method) = self.operator_method(left.1, forward, right) {
            return Some(self.operator_call(node, forward, method, &[left, right]));
        }
        if let Some(method) = self.operator_method(right.1, reflected, left) {
            return Some(self.operator_call(node, reflected, method, &[right, left]));
        }
        Some(self.no_operator_method(
            node,
            (symbol, "combine"),
            (left.1, right.1),
            (forward, reflected),
        ))
    }

    /// The type of `op value` at `node` when `value`, of type `ty`, is a struct, after
    /// recording the call of the method that computes it; `None` for any other operand, and
    /// for `not`.
    pub(super) fn struct_unary(
        &mut self,
        node: NodeId,
        operator: Operator,
        ty: Type<'db>,
    ) -> Option<Type<'db>> {
        if !self.has_operators(ty) {
            return None;
        }
        let name = unary_dunder(operator)?;
        let value = self.tree.child(node, Role::Value)?;
        let Some(method) = self.operator_methods(ty, name).into_iter().next() else {
            let message = format!(
                "`{}` does not apply to `{}`",
                operator.symbol(),
                self.show(ty)
            );
            let hint = self.lacks_method(ty, name, None);
            return Some(
                self.lowerer
                    .error(node, &message, "no such operation", Some(&hint)),
            );
        };
        Some(self.operator_call(node, name, method, &[(value, ty)]))
    }

    /// The type of the call `node` of the built-in `called` when it is `abs(value)` and `value`
    /// is a struct or a type parameter bounded by a trait, after recording the call of its
    /// `__abs__`; `None` for any other call. `arguments` are the call's arguments and their
    /// types.
    pub(super) fn struct_absolute(
        &mut self,
        node: NodeId,
        called: &str,
        arguments: (&[NodeId], &[Type<'db>]),
    ) -> Option<Type<'db>> {
        let ("abs", &[value], &[ty]) = (called, arguments.0, arguments.1) else {
            return None;
        };
        if !self.has_operators(ty) {
            return None;
        }
        let name = "__abs__";
        if let Some(method) = self.operator_methods(ty, name).into_iter().next() {
            return Some(self.operator_call(node, name, method, &[(value, ty)]));
        }
        let message = format!("a value of type `{}` has no absolute value", self.show(ty));
        let hint = self.lacks_method(ty, name, None);
        Some(
            self.lowerer
                .error(value, &message, "no `__abs__`", Some(&hint)),
        )
    }

    /// Checks the comparison `left op right`, the link `link` of the chain `chain`, when
    /// either operand is a struct, recording the call of the method that
    /// computes it. Returns the type of what the method gives, which may be anything, such as
    /// one `bool` for each element (decision 0081, point 3), or `None`, doing nothing, when
    /// neither is, for `is`, and for `in` a struct with no `__contains__`
    /// ([`class_contains`](Self::class_contains)). After an error it returns `bool`.
    ///
    /// `!=` with no `__ne__` on either side calls `__eq__`; lowering negates what it gives,
    /// which must then be a `bool`.
    pub(super) fn struct_comparison(
        &mut self,
        (chain, link): (NodeId, NodeId),
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Option<Type<'db>> {
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let Some(dunders) = comparison_dunders(operator) else {
            return self
                .class_contains(link, operator, left, right)
                .then_some(boolean);
        };
        if !self.has_operators(left.1) && !self.has_operators(right.1) {
            return None;
        }
        let symbol = operator.symbol();
        let mut found = self.comparison_method(dunders, left, right);
        if found.is_none() && operator == Operator::NotEqual {
            found = self.comparison_method(("__eq__", "__eq__"), left, right);
        }
        let Some((name, method, operands)) = found else {
            self.no_operator_method(link, (symbol, "compare"), (left.1, right.1), dunders);
            return Some(boolean);
        };
        let given = self.operator_value(&method.1);
        if operator == Operator::NotEqual && name == "__eq__" && given != boolean {
            let message = format!(
                "`!=` needs a `__ne__` here: `__eq__` gives `{}`, which has no opposite",
                self.show(given)
            );
            let hint = "with no `__ne__`, `a != b` is `not (a == b)`, and `not` takes a `bool`";
            self.lowerer
                .error(link, &message, "no `__ne__`", Some(hint));
            return Some(boolean);
        }
        if self.tree.children_with(chain, Role::Item).count() > 1
            && !self.links_chain(link, name, &method.1)
        {
            return Some(boolean);
        }
        Some(self.operator_call(link, name, method, &operands))
    }

    /// Whether the comparison method `name` with `signature` can compute the link `link` of a
    /// chain, reporting it when it cannot. `a < b < c` is `a < b and b < c`, so each link gives
    /// a `bool`; and a method reads its operands, since the next link reads one of them again,
    /// and a link that does not run must leave its own unchanged.
    fn links_chain(&mut self, link: NodeId, name: &str, signature: &Signature<'db>) -> bool {
        let given = self.operator_value(signature);
        if !matches!(given.kind(self.db), TypeKind::Primitive(Primitive::Bool)) {
            let message = format!(
                "a chain of comparisons needs a `bool` from each, but `{name}` gives `{}`",
                self.show(given)
            );
            let hint = "`a < b < c` is `a < b and b < c`, and `and` takes `bool`s; compare one \
                        pair at a time and combine the results";
            self.lowerer
                .error(link, &message, "not a `bool`", Some(hint));
            return false;
        }
        let reads = |parameter: &Parameter<'db>| parameter.mode == Mode::Borrow;
        if !signature.parameters.iter().all(reads) {
            let message =
                format!("a chain of comparisons reads its operands, but `{name}` takes one over");
            let hint = "`a < b < c` reads `b` twice; compare one pair at a time and join them \
                        with `and`";
            self.lowerer
                .error(link, &message, "`Owned` or `InOut`", Some(hint));
            return false;
        }
        true
    }

    /// The comparison method for `left` and `right`: `forward` on the left operand's class
    /// when it takes the right one, or else `reflected` on the right operand's class. Gives
    /// the method's name, the method, and the operands with its receiver first.
    fn comparison_method(
        &mut self,
        (forward, reflected): (&'static str, &'static str),
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Option<(
        &'static str,
        super::operator_methods::Method<'db>,
        [Operand<'db>; 2],
    )> {
        if let Some(method) = self.operator_method(left.1, forward, right) {
            return Some((forward, method, [left, right]));
        }
        let method = self.operator_method(right.1, reflected, left)?;
        Some((reflected, method, [right, left]))
    }

    /// Checks `target op= value`, the statement `statement`, when either side is a struct.
    /// Returns `false`, doing nothing, when neither is.
    ///
    /// The target's in-place method, `__iadd__` for `+=`, changes the target where it is and
    /// returns nothing: Python's `return self` is left out, since the method already holds
    /// the caller's value through `self: InOut[Self]`. With no in-place method that takes
    /// `value`, the statement is `target = target op value`, as in Python, and the result must
    /// keep the target's type.
    pub(super) fn struct_augmented(
        &mut self,
        statement: NodeId,
        operator: Operator,
        target: Operand<'db>,
        value: Operand<'db>,
    ) -> bool {
        if !self.has_operators(target.1) && !self.has_operators(value.1) {
            return false;
        }
        let in_place = binary_dunders(operator).map(|(forward, _)| format!("__i{}", &forward[2..]));
        if let Some(name) = in_place
            && let Some(method) = self.operator_method(target.1, &name, value)
        {
            if method.1.parameters[0].mode != Mode::InOut {
                let message = format!("`{name}` cannot change its target, which it only reads");
                let hint = "an in-place operator method takes `self: InOut[Self]` and changes it";
                self.lowerer
                    .error(statement, &message, "changes nothing", Some(hint));
            } else if matches!(self.operator_value(&method.1).kind(self.db), TypeKind::None) {
                self.operator_call(statement, &name, method, &[target, value]);
            } else {
                let message = format!("an in-place operator method returns nothing: `{name}`");
                let hint = "it changes `self` where it is, through `self: InOut[Self]`, so \
                            Python's `return self` is left out";
                self.lowerer
                    .error(statement, &message, "returns a value", Some(hint));
            }
            return true;
        }
        let symbol = operator.symbol();
        if self.dated(target.1).is_some_and(|(_, many)| many) {
            let message = format!(
                "`{symbol}=` does not change `{}` in place yet",
                self.show(target.1)
            );
            let hint = format!("write the target twice, as in `x = x {symbol} y`");
            self.lowerer
                .error(statement, &message, "not built yet", Some(&hint));
            return true;
        }
        let Some(result) = self.struct_binary(statement, operator, target, value) else {
            return true;
        };
        if !relations::compatible(self.db, target.1, result) {
            let message = format!(
                "`{symbol}=` gives `{}`, but the target has type `{}`",
                self.show(result),
                self.show(target.1)
            );
            let hint = "a variable keeps one type for its whole scope; use a new name";
            self.lowerer.error(
                statement,
                &message,
                "would change the target's type",
                Some(hint),
            );
        }
        self.assigned_again(target.0);
        true
    }

    /// Marks the variable `target` as holding a value again, once `target = target op value` is
    /// checked: a method that takes its `self` as `Owned` moved the old one out.
    fn assigned_again(&mut self, target: NodeId) {
        if self.tree.kind(target) == SyntaxKind::Name
            && let Some(&Definition::Local(binding)) = self.lowerer.definition(target)
        {
            self.state.moved.remove(&binding);
        }
    }
}
