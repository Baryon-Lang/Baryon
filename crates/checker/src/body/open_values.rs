//! Built-ins and loops on a value whose type parameter's bound does not promise them (language
//! reference, "Generics", roadmap 1.7.32): errors inside the function, which name the bound or
//! the parameter to write, as those of `+` and `<` do.
//!
//! ```text
//! error: `sorted` needs an order, which `T` does not promise
//! ```

use super::{Body, relations};
use syntax::{NodeId, Operator};
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// Reports the built-in `name` of `argument`, of type `ty`, when that is a type parameter
    /// not known to be a number, or holds one where `name` needs an order, and returns the error
    /// type. `None` for a built-in every value has, such as `print`, and for one that another
    /// check judges.
    pub(super) fn outside_bound(
        &mut self,
        name: &str,
        argument: NodeId,
        ty: Type<'db>,
    ) -> Option<Type<'db>> {
        let ordered = matches!(name, "min" | "max" | "sorted");
        match ty.kind(self.db) {
            TypeKind::Parameter { .. } if name == "abs" => {
                let shown = self.show(ty);
                let message = format!("`abs` needs a number, which `{shown}` does not promise");
                let hint = format!("bound the type parameter: `[{shown}: Number]`");
                Some(self.lowerer.error(
                    argument,
                    &message,
                    "not allowed by the bound",
                    Some(&hint),
                ))
            }
            TypeKind::Parameter { .. } if ordered || matches!(name, "sum" | "list") => {
                Some(self.not_walked_parameter(argument, &format!("`{name}`"), ty))
            }
            &TypeKind::List(element) if ordered => self.without_order(name, argument, element),
            _ => None,
        }
    }

    /// Reports the built-in `name` at `node`, which orders values of type `ty`, when that is a
    /// type parameter whose bound gives no order, or a tuple that holds one.
    pub(super) fn without_order(
        &mut self,
        name: &str,
        node: NodeId,
        ty: Type<'db>,
    ) -> Option<Type<'db>> {
        let shown = self.show(self.unordered_parameter(ty)?);
        let message = format!("`{name}` needs an order, which `{shown}` does not promise");
        let hint = format!("bound the type parameter by `Number` or `Float`: `[{shown}: Number]`");
        Some(
            self.lowerer
                .error(node, &message, "not allowed by the bound", Some(&hint)),
        )
    }

    /// The type parameter without an order that `ty` is, or that a tuple `ty` holds.
    fn unordered_parameter(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Parameter { .. } => (!self.is_ordered_parameter(ty)).then_some(ty),
            TypeKind::Tuple(items) => items
                .iter()
                .find_map(|&item| self.unordered_parameter(item)),
            _ => None,
        }
    }

    /// Reports `what`, such as "a `for` loop", at `node`, over a value whose type is the type
    /// parameter `ty`: nothing says that it holds items.
    pub(super) fn not_walked_parameter(
        &mut self,
        node: NodeId,
        what: &str,
        ty: Type<'db>,
    ) -> Type<'db> {
        let shown = self.show(ty);
        let message = format!("{what} needs a sequence, which `{shown}` does not promise");
        let hint = format!("take the sequence as one: `values: list[{shown}]`");
        self.lowerer
            .error(node, &message, "not allowed by the bound", Some(&hint))
    }

    /// Reports `left / right` at `node` for two values of a type parameter bound by `Number`,
    /// whose quotient is an `f64` where the type is whole, and returns the error type. `None`
    /// for any other operator and bound.
    pub(super) fn whole_division(
        &mut self,
        node: NodeId,
        operator: Operator,
        ty: Type<'db>,
    ) -> Option<Type<'db>> {
        if operator != Operator::Divide
            || self.trait_of(ty) != Some(crate::traits::Trait::Number)
            || relations::is_unknown(self.db, ty)
        {
            return None;
        }
        let shown = self.show(ty);
        let message =
            format!("`/` of two `{shown}` values is not a `{shown}` where that is a whole number");
        let hint =
            format!("bound the type parameter by `Float`, `[{shown}: Float]`, or divide with `//`");
        Some(
            self.lowerer
                .error(node, &message, "not allowed by the bound", Some(&hint)),
        )
    }
}
