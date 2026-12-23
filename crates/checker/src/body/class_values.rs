//! A generic class given type arguments but not called, `mk = Box[f64]`: a class is not yet a
//! value a program can hold (roadmap 1.9.897, Neon's issue #1355). The checker gave it no type
//! and said nothing, so lowering stopped on it with an error about indexing strings.
//!
//! The one place a class is a value is where a `type[...]` is expected (decision 0096): a
//! struct named for `kind: type[S]`, as in `argparse.parse_args(Options)`, is a value of type
//! `type[Options]`, which holds nothing and only tells a generic function what `S` is. Inside
//! that function, `S.fields()` calls a class function of the trait that bounds `S`. A number
//! type, `u16`, is a value there too, of type `type[u16]`, so that a library function with an
//! overload for each type it can give picks its result by the type named (the record's
//! amendment of 2026-12-23).

use super::calls::Arguments;
use super::{Body, relations};
use crate::outline::{Base, Kind, outline};
use crate::traits::{self, UserTrait};
use database::Definition;
use syntax::{NodeId, Role};
use types::{Callee, Declaration, Key, Nominal, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// `S.function(arguments)` where `S` is a type parameter bounded by the user trait `bound`,
    /// and the trait lists `function` as a class function, one with no receiver, such as
    /// `S.fields()` for `S: Fields` (decision 0096). As for a method through a bound, the call
    /// is recorded as calling the trait's function with `base` as its one type argument, and
    /// each instance of the generic function calls the function of the struct `base` stands
    /// for. A method that takes a receiver is an error here: it needs a value of `S`.
    pub(super) fn trait_class_function(
        &mut self,
        node: NodeId,
        attribute: NodeId,
        base: Type<'db>,
        bound: UserTrait,
        arguments: &Arguments,
    ) -> Type<'db> {
        let callee = self.tree.text(attribute, self.text).to_owned();
        let package = self.lowerer.package;
        let available = traits::closure(self.db, package, [bound]);
        let found = traits::find_method(self.db, package, &available, &callee);
        let signature = found.and_then(|(owner, item)| {
            let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
                return None;
            };
            let signature = relations::substitute_signature(
                self.db,
                signature,
                owner.file,
                &[owner.name],
                &[base],
            );
            let receives = signature
                .parameters
                .first()
                .is_some_and(|first| first.ty == base);
            (!receives).then_some((item, signature))
        });
        let Some((item, signature)) = signature else {
            self.untyped(arguments);
            let message = format!("`{}` has no class function `{callee}`", self.show(base));
            let hint = format!(
                "through a type parameter, a class can be asked only for the class functions \
                 its bound `{}` lists; a method needs a value: `value.{callee}()`",
                bound.name(self.db)
            );
            return self.lowerer.error(
                attribute,
                &message,
                "not a class function of the bound",
                Some(&hint),
            );
        };
        let returns = self.check_call(
            node,
            &callee,
            &signature,
            None,
            Callee::Method(item),
            arguments,
        );
        if let Some(call) = self.typed.calls.get_mut(&Key(node)) {
            call.type_arguments = vec![base];
        }
        returns
    }

    /// Reports the subscript `node` when what it indexes is a class, `Box[f64]` outside a call
    /// or an annotation, and returns the error type; `None` for any other subscript.
    pub(super) fn class_subscripted(&mut self, node: NodeId) -> Option<Type<'db>> {
        let value = self.tree.child(node, Role::Value)?;
        let &Definition::Item(file, name) = self.lowerer.definition(value)? else {
            return None;
        };
        let Some(Kind::Class(_)) = outline(self.db, file).get(name).map(|entry| &entry.kind) else {
            return None;
        };
        let shown = self.tree.text(node, self.text).to_owned();
        let message = format!("the class `{shown}` cannot be used as a value yet");
        let hint = format!(
            "call it where the value is made, `{shown}(...)`, or name the type at module level, \
             `Alias = {shown}`, and call that"
        );
        Some(
            self.lowerer
                .error(node, &message, "a class, not called", Some(&hint)),
        )
    }

    /// Whether `node` is the name of a class of a program or of the standard library.
    pub(super) fn names_class(&mut self, node: NodeId) -> bool {
        let Some(&Definition::Item(file, name)) = self.lowerer.definition(node) else {
            return false;
        };
        let entry = outline(self.db, file).get(name);
        entry.is_some_and(|entry| matches!(entry.kind, Kind::Class(_)))
    }

    /// Reports the class whose name is `node`, with the base `base`, read as a value, `gate = Gate`
    /// for `gate = Gate()`, and returns the error type. The check once took it for a value of any
    /// type, and the build then stopped (roadmap 1.9.2133).
    pub(super) fn class_not_called(&mut self, node: NodeId, base: Base) -> Type<'db> {
        let shown = self.tree.text(node, self.text).to_owned();
        let message = format!("the class `{shown}` cannot be used as a value yet");
        let hint = match base {
            Base::Struct | Base::Error => format!("call it to build a value: `{shown}(...)`"),
            Base::Enum => format!("name one of its members: `{shown}.NAME`"),
            Base::Protocol => format!("`{shown}` is a trait: name a type that implements it"),
        };
        self.lowerer
            .error(node, &message, "a class, not called", Some(&hint))
    }

    /// `type[C]` for the class `C`, declared at `name` in `file`, named where a `type[...]` is
    /// expected (decision 0096): the class passed as a value, `argparse.parse_args(Options)`.
    /// `None` for anything else: a class that is not a struct or takes type parameters, or a
    /// place that expects no `type[...]`.
    pub(super) fn class_value(
        &self,
        file: database::File,
        name: NodeId,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let expected = expected?;
        let TypeKind::Struct(wanted) = expected.kind(self.db) else {
            return None;
        };
        let Some(Kind::Class(class)) = outline(self.db, file).get(name).map(|entry| &entry.kind)
        else {
            return None;
        };
        if !crate::fields::is_class_type(self.db, expected)
            || class.base != Base::Struct
            || !class.type_parameters.is_empty()
        {
            return None;
        }
        let passed = Nominal {
            file,
            name,
            arguments: Vec::new(),
        };
        let passed = Type::new(self.db, TypeKind::Struct(passed));
        Some(Type::new(
            self.db,
            TypeKind::Struct(Nominal {
                arguments: vec![passed],
                ..wanted.clone()
            }),
        ))
    }

    /// `type[T]` for the built-in number type `name`, such as `u16`, named where a `type[...]`
    /// is expected (decision 0096, amendment of 2026-12-23). `bool` and `str` get one as well,
    /// so that passing one is the error for a type no parameter takes; `None` for any other
    /// name or place.
    pub(super) fn number_class_value(
        &self,
        name: &str,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let expected = expected?;
        let TypeKind::Struct(wanted) = expected.kind(self.db) else {
            return None;
        };
        if !crate::fields::is_class_type(self.db, expected) {
            return None;
        }
        let named = match name {
            "str" => TypeKind::Str,
            _ => TypeKind::Primitive(Primitive::from_name(name)?),
        };
        Some(Type::new(
            self.db,
            TypeKind::Struct(Nominal {
                arguments: vec![Type::new(self.db, named)],
                ..wanted.clone()
            }),
        ))
    }

    /// `type[T]` for an argument `node` that is only the name of a number type or of a struct,
    /// so that a call of an overloaded function can be matched to `type[...]` parameters before
    /// one is chosen; `None` for any other argument.
    pub(super) fn named_class(&self, node: NodeId) -> Option<Type<'db>> {
        let expected = self.library_class("type");
        match self.lowerer.definition(node) {
            Some(Definition::Builtin(name)) => self.number_class_value(name, expected),
            Some(&Definition::Item(file, name)) => self.class_value(file, name, expected),
            _ => None,
        }
    }
}
