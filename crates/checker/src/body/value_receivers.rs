//! A method called through a value, `s.deref()`, takes that value as its first parameter
//! whatever the parameter is called. The checker compared the first parameter with the class
//! only when it was named `self`, so `def deref(this: list[i64])` read the struct's bytes as a
//! list (roadmap 1.9.1036, Neon's issue #1433). A method whose first parameter is another type
//! is a function of the class, called through the class, `S.deref(...)`. Where both share a name,
//! a call through a value looks only at the methods (roadmap 1.9.2121).

use super::Body;
use super::operator_methods::Method;
use super::relations;
use crate::embed::{self, Lookup};
use syntax::NodeId;
use types::{Nominal, Signature, Type, TypeKind};

impl<'db> Body<'db> {
    /// The definitions of the method `callee` of the struct type `owner` that a call through a
    /// value can run, where it has several: those whose first parameter takes the value. Without
    /// one, the first definition, which [`wrong_value_receiver`](Self::wrong_value_receiver) then
    /// reports. Empty where it has one definition.
    pub(super) fn overloads_on_value(&self, owner: Type<'db>, callee: &str) -> Vec<Method<'db>> {
        let mut overloads = self.operator_methods(owner, callee);
        let TypeKind::Struct(nominal) = owner.kind(self.db) else {
            return overloads;
        };
        if overloads.len() < 2 {
            return Vec::new();
        }
        if overloads
            .iter()
            .any(|(_, signature)| self.takes_value(signature, nominal))
        {
            overloads.retain(|(_, signature)| self.takes_value(signature, nominal));
        } else {
            overloads.truncate(1);
        }
        overloads
    }

    /// Whether the first parameter of `signature` takes a value of the struct `owner`.
    fn takes_value(&self, signature: &Signature<'db>, owner: &Nominal<'db>) -> bool {
        signature.parameters.first().is_some_and(|first| {
            relations::is_unknown(self.db, first.ty)
                || matches!(
                    first.ty.kind(self.db),
                    TypeKind::Struct(own) if (own.file, own.name) == (owner.file, owner.name)
                )
        })
    }

    /// Reports the call through a value of type `base`, a struct `nominal`, of the method
    /// `callee` with `signature`, when its first parameter cannot take that value, and returns
    /// the error type; `None` when it can. `function` is the callee's node. A method found
    /// through an embedded field takes that field, so it is compared with the struct that
    /// declares the method.
    pub(super) fn wrong_value_receiver(
        &mut self,
        function: NodeId,
        callee: &str,
        signature: &Signature<'db>,
        (base, nominal): (Type<'db>, &Nominal<'db>),
    ) -> Option<Type<'db>> {
        let owner = match embed::lookup(self.db, self.lowerer.package, nominal, callee) {
            Lookup::Found { owner, .. } => owner,
            _ => nominal.clone(),
        };
        if self.takes_value(signature, &owner) {
            return None;
        }
        let first = signature.parameters.first();
        let class = self.show(base);
        let file = owner.file;
        let declaring = self
            .db
            .parse(file)
            .tree()
            .text(owner.name, file.source(self.db).text());
        let label = match first {
            Some(first) => format!("`{}` takes a `{}`", first.name, self.show(first.ty)),
            None => "takes no value to call it on".to_owned(),
        };
        let message = format!("`{callee}` cannot be called on a `{class}`");
        let hint = format!(
            "a method called through a value takes it as its first parameter; call this one \
             through the class, `{declaring}.{callee}(...)`, or make its first parameter `self`"
        );
        Some(self.lowerer.error(function, &message, &label, Some(&hint)))
    }
}
