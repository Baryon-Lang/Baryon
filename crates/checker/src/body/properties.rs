//! Reading a struct's `@property` (decision 0083, roadmap 3.34.2): `t.jd` calls the method
//! `jd` with `t` as its `self`, on every read, and has the method's return type.
//!
//! The read is recorded as a method call on the attribute's own node, as an operator on a
//! struct is (the `operator_methods` module), so lowering builds it as it builds any call. A
//! property gives a new value each time, so reading one moves nothing out of the struct, and
//! there is nothing to assign to: `t.jd = 2.0` and `t.jd()` are errors. A property that returns
//! `Raises[T, E]` is read under a call's rules (decision 0098, roadmap 1.7.42): the read has the
//! type `T`, and a `try` or the function's own `Raises` must cover `E`.

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use super::operator_methods::Operand;
use super::relations;
use crate::embed::{self, Lookup, Own};
use crate::properties::{copied_field, is_property};
use database::{Definition, File};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Declaration, Item, Key, Mode, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `value.name` at `node`, where the name is the property `item` of the
    /// struct `value` is, after recording the call of its method. `class` is the class's file,
    /// its type parameters and the struct's type arguments, which are substituted into the
    /// method's signature. A property of an embedded struct is read the same way, its path
    /// recorded at `node` by the member lookup, and lowering passes the embedded field as
    /// `self` (roadmap 1.7.37, card 202). The errors of a property that returns `Raises[T, E]`
    /// must be handled here as a call's are, and the read has the type `T` (decision 0098). A
    /// property that does not fit was reported where it is defined and gives an unknown type
    /// here.
    pub(super) fn property_read(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        item: Item<'db>,
        (file, parameters, arguments): (File, &[NodeId], &[Type<'db>]),
    ) -> Type<'db> {
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return self.lowerer.unknown();
        };
        let signature =
            relations::substitute_signature(self.db, signature, file, parameters, arguments);
        let reads_self = matches!(
            signature.parameters.as_slice(),
            [receiver] if receiver.mode == Mode::Borrow
        );
        if !reads_self || !signature.type_parameters.is_empty() {
            return self.lowerer.unknown();
        }
        self.typed.calls.insert(
            Key(node),
            Call {
                callee: Callee::Method(item),
                type_arguments: Vec::new(),
                arguments: vec![Some(Key(value.0))],
            },
        );
        self.overlapping(&[Passed {
            node: value.0,
            mode: Mode::Borrow,
            ty: value.1,
        }]);
        let name = self
            .tree
            .child(node, Role::Attribute)
            .map_or("this property", |name| self.tree.text(name, self.text));
        let what = format!("reading `{name}` can fail with");
        self.fallible_at(node, signature.returns, &what);
        self.operator_value(&signature)
    }

    /// Whether `node` is `value.name` where the name is a property of the struct `value` is, or
    /// is a `Card`'s `value`, `real` or `imag` of an array of complex numbers, or a part of a
    /// column of dates, `df.when.dt.month`.
    pub(super) fn is_property_read(&self, node: NodeId) -> bool {
        if self.tree.kind(node) != SyntaxKind::Attribute {
            return false;
        }
        if self.follows_dt(node) {
            return true;
        }
        let Some((ty, wanted)) = self.attribute_read(node) else {
            return false;
        };
        // An enum member's name and value are chosen by the member on every read (roadmap 1.7.52).
        if matches!(wanted, "name" | "value") && matches!(ty.kind(self.db), TypeKind::Enum(_)) {
            return true;
        }
        if self.is_complex_array_part(ty, wanted) {
            return true;
        }
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return false;
        };
        // A `Card`'s value is read by a call the context picks (decision 0044), as a property.
        if wanted == "value" && self.is_card(ty) || wanted == "data" && self.is_hdu(ty) {
            return true;
        }
        matches!(
            embed::lookup(self.db, self.lowerer.package, nominal, wanted),
            Lookup::Found { member: Own::Method { item, .. }, .. } if is_property(self.db, item)
        )
    }

    /// The type and the name an attribute `node` reads, `Time` and `jd` of `t.jd`, when the type
    /// is known: the one the checker recorded for the value, or, before it has typed the value,
    /// the type of the variable it names, so an assignment can be checked before its target is.
    fn attribute_read(&self, node: NodeId) -> Option<(Type<'db>, &str)> {
        let value = self.tree.child(node, Role::Value)?;
        let attribute = self.tree.child(node, Role::Attribute)?;
        let recorded = self.typed.expressions.get(&Key(value)).copied();
        let local = || match self.lowerer.definition(value) {
            Some(&Definition::Local(binding)) => self.locals.get(&binding).copied(),
            _ => None,
        };
        let ty = recorded.or_else(local)?;
        Some((ty, self.tree.text(attribute, self.text)))
    }

    /// Reports the place `node`, changed by an assignment to part of it, by a method or by a call
    /// that takes it as `InOut`, when it is what a property gives or part of that, as in
    /// `t.values[0] = 2.0`, `t.values.append(2.0)` or `grow(t.values)`, and returns whether it
    /// did. A property gives a new value on every read, so the change would be lost with it. An
    /// assignment to a whole property is [`property_changed`](Self::property_changed)'s.
    pub(super) fn property_value_changed(&mut self, node: NodeId) -> bool {
        let mut place = node;
        while !self.is_property_read(place) {
            if let Some(quantity) = self.numbers_of(place) {
                return self.quantity_value_changed(node, place, quantity);
            }
            let steps = matches!(
                self.tree.kind(place),
                SyntaxKind::Attribute | SyntaxKind::Subscript
            );
            match self.tree.child(place, Role::Value) {
                Some(value) if steps => place = value,
                _ => return false,
            }
        }
        let read = self.tree.text(place, self.text);
        let message = format!("`{read}` is a property, so a change to what it gives would be lost");
        let hint = match self.copied_field(place) {
            Some(field) => format!("change `{field}`, which it copies"),
            None => format!("name the value first, `value = {read}`, then change `value`"),
        };
        self.lowerer
            .error(node, &message, "a new value on every read", Some(&hint));
        true
    }

    /// The quantity `q` when `node` is its `q.value` or `q.to_value(unit)`. An `Angle`, or another
    /// class of the library that stands for a quantity, counts for `to_value` alone: its `value` is
    /// its own field, so a change to that is kept.
    fn numbers_of(&self, node: NodeId) -> Option<NodeId> {
        let (attribute, wanted) = match self.tree.kind(node) {
            SyntaxKind::Call => (self.tree.child(node, Role::Function)?, "to_value"),
            _ => (node, "value"),
        };
        let (ty, name) = self.attribute_read(attribute)?;
        // `angle.to_value(unit)` reads the quantity a library's class stands for at
        // `angle.to_value` (the `standing` module).
        let stands = self.typed.expression(attribute);
        let ty = stands.filter(|_| wanted == "to_value").unwrap_or(ty);
        let quantity = matches!(ty.kind(self.db), TypeKind::Quantity { .. });
        (quantity && name == wanted).then(|| self.tree.child(attribute, Role::Value))?
    }

    /// Reports the place `node`, changed though it is `place`, the number or the numbers of
    /// `quantity`, or part of them, as in `q.value[0] = 9.0`, and returns `true`. They are a copy
    /// without the unit, so the change would be lost, where the array `AstroPy` gives shares its
    /// numbers with the quantity.
    fn quantity_value_changed(&mut self, node: NodeId, place: NodeId, quantity: NodeId) -> bool {
        let read = self.tree.text(place, self.text);
        let message = format!("`{read}` is a copy, so a change to it would be lost");
        let named = format!("name the copy first, `value = {read}`");
        let array =
            (self.typed.expression(quantity)).is_some_and(|ty| self.unit_view(ty).1.is_some());
        let hint = if array {
            let quantity = self.tree.text(quantity, self.text);
            format!(
                "change `{quantity}` itself, with a value that has a unit, as in \
                 `{quantity}[0] = 9.0 * u.m`, or {named}"
            )
        } else {
            named
        };
        self.lowerer
            .error(node, &message, "a new value on every read", Some(&hint));
        true
    }

    /// The field the property read `node` gives a copy of, as the program would write it:
    /// `ccd.meta` for `ccd.header`, whose body is `return self.meta.copy()`. The change belongs
    /// there, and a named copy would lose it too (roadmap 4.2.19.30). `None` for any other place.
    fn copied_field(&self, node: NodeId) -> Option<String> {
        let (ty, wanted) = self.attribute_read(node)?;
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return None;
        };
        let Lookup::Found {
            member: Own::Method { item, .. },
            ..
        } = embed::lookup(self.db, self.lowerer.package, nominal, wanted)
        else {
            return None;
        };
        let field = copied_field(self.db, item)?;
        let value = self.tree.child(node, Role::Value)?;
        Some(format!("{}.{field}", self.tree.text(value, self.text)))
    }

    /// Reports the place `node` when it is a property, as in `t.jd = 2.0`, and returns
    /// whether it did: a property is computed, so there is nothing to assign to.
    pub(super) fn property_changed(&mut self, node: NodeId) -> bool {
        let property = self.is_property_read(node);
        if property {
            let read = self.attribute_read(node);
            let copied = self
                .copied_field(node)
                .map(|field| format!("assign `{field}`, which it copies"));
            let hint = if let Some(hint) = copied.as_deref() {
                hint
            } else if read.is_some_and(|(ty, _)| matches!(ty.kind(self.db), TypeKind::Enum(_))) {
                // An enum has no other property, and a struct's type is a struct.
                "assign another member to the variable; a member's name and value are written in its class"
            } else if read.is_some_and(|(ty, name)| name == "data" && self.is_hdu(ty)) {
                "an HDU's `data` is read on each use; change a named array, then set `hdu.data` to it"
            } else if read.is_some_and(|(ty, name)| self.is_complex_array_part(ty, name)) {
                "each read gives a new array; build a complex one: `z = x + 1j * z.imag`"
            } else if self.follows_dt(node) {
                "each read gives a new array; build the dates anew and assign the whole column"
            } else {
                "assign the fields it is computed from; a property has no setter"
            };
            self.lowerer.error(
                node,
                "a property cannot be assigned",
                "computed on every read",
                Some(hint),
            );
        }
        property
    }

    /// The type of the call `node` of `function`, the property `name` of a struct: that of calling
    /// what the property gives, `rotation.inverse(1.0, 2.0)`, when it is a function or a struct with
    /// a `__call__`, as in Python; else the error of [`Self::property_called`].
    pub(super) fn property_value_called(
        &mut self,
        (node, function): (NodeId, NodeId),
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let given = self.expression(function, None);
        let called = match given.kind(self.db) {
            TypeKind::Callable { .. } | TypeKind::Function { .. } => true,
            TypeKind::Struct(_) => self.dunder_method(given, "__call__").is_some(),
            _ => false,
        };
        if called {
            return self.call_value((node, function), name, given, arguments);
        }
        self.property_called(node, name, arguments)
    }

    /// Reports the call at `node` of the property `name` with parentheses, `t.jd()`, after
    /// checking its arguments.
    pub(super) fn property_called(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        self.untyped(arguments);
        let message = format!("`{name}` is a property, read without parentheses");
        let hint = format!("write `.{name}`, not `.{name}()`");
        self.lowerer
            .error(node, &message, "called as a method", Some(&hint))
    }
}
