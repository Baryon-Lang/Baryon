//! Method calls: `value.method(arguments)` on a struct, an array, a `Fixed` vector, a built-in
//! container, or a type parameter bounded by a user trait, checked against the method's
//! signature like any other call.

use super::calls::Arguments;
use super::exclusive::Passed;
use super::members::Member;
use super::{Body, relations};
use crate::outline::{Base, Kind, outline};
use crate::properties::is_property;
use crate::traits::{self, Trait, UserTrait};
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Declaration, Key, Mode, Parameter, Signature, Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether the container method `callee` on a value of type `base` changes that value:
    /// `append` and `pop` on a list, `fill` on an array.
    fn container_method_changes(&self, base: Type<'db>, callee: &str) -> bool {
        match base.kind(self.db) {
            TypeKind::List(_) => matches!(callee, "append" | "pop"),
            TypeKind::Array { .. } | TypeKind::Fixed { .. } => callee == "fill",
            _ => false,
        }
    }

    /// `value.method(arguments)` when `value`, of type `base`, is of a class of the standard
    /// library whose methods the checker types itself: a `Path`'s, a FITS `Header`'s `get`, or
    /// a `NetCDF` or HDF5 file's. `None` for any other call.
    fn library_class_method(
        &mut self,
        node: NodeId,
        (value, base): (NodeId, Type<'db>),
        callee: &str,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        if self.is_path(base)
            && let Some(result) = self.path_method(node, value, callee, arguments)
        {
            return Some(result);
        }
        if self.is_header(base) && callee == "get" {
            return Some(self.header_get(node, value, base, arguments));
        }
        self.netcdf_method(node, (value, base), callee, arguments, expected)
            .or_else(|| self.h5by_method(node, (value, base), callee, arguments))
    }

    /// `value.method(arguments)` on a struct.
    pub(super) fn method_call(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let (Some(value), Some(attribute)) = (
            self.tree.child(function, Role::Value),
            self.tree.child(function, Role::Attribute),
        ) else {
            return self.untyped(arguments);
        };
        let callee = self.tree.text(attribute, self.text).to_owned();
        if callee == "__init__" {
            return self.called_initializer(function, arguments);
        }
        if let Some(result) = self
            .class_function(node, (value, attribute), &callee, arguments, expected)
            .or_else(|| self.h5by_attrs_method(node, value, &callee, arguments))
            .or_else(|| self.h5by_create(node, value, &callee, arguments))
        {
            return result;
        }
        let base = self.expression(value, self.h5by_receiver(value, &callee));
        if self.maybe_none(value, base) {
            self.untyped(arguments);
            return self.lowerer.unknown();
        }
        if self.quantity_parts(base).is_some() && matches!(callee.as_str(), "to" | "to_value") {
            let target = if let (&[unit], true) = (
                arguments.positional.as_slice(),
                arguments.keywords.is_empty(),
            ) {
                Some((unit, self.expression(unit, None)))
            } else {
                self.untyped(arguments);
                None
            };
            if let Some(result) = self.quantity_conversion(node, (value, base), &callee, target) {
                return result;
            }
        }
        // A method of a quantity's array, such as `sum`, is the array's, in its unit (0078).
        let written = base;
        let Some((base, unit)) = self.unit_method_view(node, base, &callee) else {
            self.untyped(arguments);
            return self.lowerer.unknown();
        };
        if base != written {
            let result = match self.container_method(node, base, &callee, arguments) {
                Some(result) => result,
                None => self.untyped(arguments),
            };
            return self.with_unit(result, unit);
        }
        if let Some(result) =
            self.library_class_method(node, (value, base), &callee, arguments, expected)
        {
            return result;
        }
        if let &TypeKind::Standard(standard) = base.kind(self.db) {
            let result = self.standard_method(node, standard, &callee, arguments);
            self.used_receiver(value, base, &callee);
            return result;
        }
        if let &TypeKind::Dict { key, value: held } = base.kind(self.db) {
            return self.dict_method(node, (value, base), (key, held), &callee, arguments);
        }
        if let Some(result) = self.container_method(node, base, &callee, arguments) {
            if self.container_method_changes(base, &callee) {
                self.change(value);
            }
            return result;
        }
        let receiver = Passed {
            node: value,
            mode: Mode::Borrow,
            ty: base,
        };
        if let Some(Trait::User(bound)) = self.trait_of(base) {
            return self.trait_method_call(node, function, base, bound, &receiver, arguments);
        }
        let nominal = match base.kind(self.db) {
            TypeKind::Union(_) => return self.union_method(node, function, value, base, arguments),
            TypeKind::Primitive(types::Primitive::Complex(_)) => {
                return self.complex_method(node, function, receiver, &callee, arguments);
            }
            TypeKind::Str => {
                return self.text_method(node, function, receiver, &callee, arguments);
            }
            TypeKind::Struct(nominal) => nominal.clone(),
            TypeKind::Parameter { .. } if callee == "copy" => {
                return self.parameter_copy(node, base, receiver, arguments);
            }
            _ if self.has_no_members(base) => {
                return self.no_method(function, base, &callee, arguments);
            }
            TypeKind::Parameter { .. } => return self.parameter_method(function, base, arguments),
            _ => return self.untyped(arguments),
        };
        if callee == "__del__" {
            return self.called_destructor(function, arguments);
        }
        self.struct_member_call(node, function, attribute, &nominal, receiver, arguments)
    }

    /// The call `node` of the member `attribute` of a struct `nominal`, the callee `function`,
    /// with `receiver` the value it is called on: one of its methods, a field holding a
    /// function, or `copy` where the struct does not define its own, a built-in method.
    fn struct_member_call(
        &mut self,
        node: NodeId,
        function: NodeId,
        attribute: NodeId,
        nominal: &types::Nominal<'db>,
        receiver: Passed<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let callee = self.tree.text(attribute, self.text).to_owned();
        let base = receiver.ty;
        match self.member(function, nominal, base, attribute) {
            Some(Member::Method {
                item,
                parameters,
                arguments: type_arguments,
                owner,
            }) => {
                let Declaration::Function(signature) = &self.db.declaration(item).declaration
                else {
                    return self.untyped(arguments);
                };
                if is_property(self.db, item) {
                    return self.property_called(node, &callee, arguments);
                }
                // A method defined more than once is picked by its arguments (decision 0086),
                // among those of the struct that defines it, which may be one `base` embeds
                // (roadmap 1.9.988).
                let defines = Type::new(self.db, TypeKind::Struct(owner));
                let overloads = self.operator_methods(defines, &callee);
                let (item, signature) = if overloads.len() > 1 {
                    match self.choose_method(node, &callee, &overloads, 1, arguments) {
                        Ok(chosen) => chosen,
                        Err(error) => {
                            self.untyped(arguments);
                            return error;
                        }
                    }
                } else {
                    // The method's type parameters are named in the file that defines it,
                    // which for one promoted from an embedded struct may be another file than
                    // `base`'s: substituted in `base`'s, `T` stayed open (roadmap 1.9.858).
                    let signature = relations::substitute_signature(
                        self.db,
                        signature,
                        item.file(self.db),
                        &parameters,
                        &type_arguments,
                    );
                    (item, signature)
                };
                if let Some(error) =
                    self.wrong_value_receiver(function, &callee, &signature, (base, nominal))
                {
                    self.untyped(arguments);
                    return error;
                }
                let receiver = signature.parameters.first().map(|parameter| Passed {
                    mode: parameter.mode,
                    ..receiver
                });
                let promotion =
                    self.owned_promotion(function, &callee, receiver.as_ref(), arguments);
                if let Some(error) = promotion {
                    return error;
                }
                let method = Callee::Method(item);
                self.check_call(node, &callee, &signature, receiver, method, arguments)
            }
            Some(Member::Field(ty)) => {
                self.typed.expressions.insert(Key(function), ty);
                self.call_value((node, function), &callee, ty, arguments)
            }
            Some(Member::Copy) => {
                let builtin = Callee::Builtin("struct.copy".to_owned());
                self.check_call(
                    node,
                    &callee,
                    &copy_signature(base),
                    Some(receiver),
                    builtin,
                    arguments,
                )
            }
            None => self.untyped(arguments),
        }
    }

    /// Reports `function`, a call of `__del__` by name, which would run it a second time
    /// (decision 0063, part 6), after checking its `arguments`.
    fn called_destructor(&mut self, function: NodeId, arguments: &Arguments) -> Type<'db> {
        self.untyped(arguments);
        self.lowerer.error(
            function,
            "`__del__` is called when the value is dropped, never by name",
            "called here",
            Some(
                "calling it here would run it twice; put the work in a method such as \
                 `close()`, call that, and call it from `__del__` too (decision 0063)",
            ),
        )
    }
    /// `Class.function(arguments)`, where `value` names a class rather than a value:
    /// `Array.zeros(n)`, `Vec3.zeros()` on an alias of a `Fixed` type, or a method of a struct
    /// called through its class, `Point.origin()` (the `struct_function` method), a generic
    /// struct's with its type arguments written, `Pair[f64].both(1.5)`, or found from the
    /// arguments, `Pair.both(1.5)` (the `generic_struct_function` method). Returns `None` when
    /// `value` is not a class.
    fn class_function(
        &mut self,
        node: NodeId,
        (value, attribute): (NodeId, NodeId),
        callee: &str,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let subscript = self.tree.kind(value) == SyntaxKind::Subscript;
        let class = if subscript {
            self.tree.child(value, Role::Value)?
        } else {
            value
        };
        match self.lowerer.definition(class) {
            Some(Definition::Builtin("Array")) if !subscript => {
                Some(self.array_function(node, callee, arguments, expected))
            }
            Some(Definition::Builtin("DataFrame")) if !subscript => {
                Some(self.frame_function(node, callee, arguments, expected))
            }
            Some(&Definition::Item(file, name)) => {
                let parameters = match outline(self.db, file).get(name).map(|entry| &entry.kind) {
                    Some(Kind::Class(class)) if class.base == Base::Struct => {
                        class.type_parameters.clone()
                    }
                    // A method of a constant's value, `c.to(u.m / u.s)`, is an ordinary call.
                    Some(Kind::Constant) => return None,
                    _ if subscript => return None,
                    _ => Vec::new(),
                };
                if !subscript && !parameters.is_empty() {
                    let class = (value, file, name, parameters.as_slice());
                    return Some(self.generic_struct_function(node, class, attribute, arguments));
                }
                let ty = self.lowerer.lower(value);
                Some(match ty.kind(self.db) {
                    TypeKind::Fixed { .. } => self.fixed_function(node, ty, callee, arguments),
                    TypeKind::Struct(nominal) => {
                        let nominal = nominal.clone();
                        if !nominal.arguments.is_empty() {
                            // Lowering finds the class's type arguments here (`Call`).
                            self.typed.expressions.insert(Key(value), ty);
                        }
                        self.struct_function(node, (&nominal, ty), attribute, arguments)
                    }
                    _ => self.untyped(arguments),
                })
            }
            _ => None,
        }
    }

    /// `Point.origin()` or `Point.at(2.5)`: a method of the struct `nominal`, of type `ty`,
    /// called through its class, as Python calls a function found on a class. No receiver is
    /// passed, so each argument goes to the parameter at its position, `self` included when
    /// the method has one: `Point.norm(p)` is `p.norm()`. The struct's type arguments, written
    /// as in `Pair[f64].both(1.5)`, are substituted into the method's signature. A method
    /// reached through an embedded struct is reported, since its class is not the one named.
    fn struct_function(
        &mut self,
        node: NodeId,
        (nominal, ty): (&types::Nominal<'db>, Type<'db>),
        attribute: NodeId,
        arguments: &Arguments,
    ) -> Type<'db> {
        let callee = self.tree.text(attribute, self.text).to_owned();
        let (item, parameters, type_arguments) =
            match self.member(attribute, nominal, ty, attribute) {
                Some(Member::Method {
                    item,
                    parameters,
                    arguments,
                    ..
                }) if self.typed.promotion(attribute).is_empty() => (item, parameters, arguments),
                Some(Member::Method { .. } | Member::Field(_) | Member::Copy) => {
                    self.untyped(arguments);
                    let message = format!("`{callee}` is not a function of `{}`", self.show(ty));
                    return self.lowerer.error(
                        attribute,
                        &message,
                        "not defined by this class",
                        Some("a class's own methods can be called through it, as `Point.origin()`"),
                    );
                }
                None => return self.untyped(arguments),
            };
        if is_property(self.db, item) {
            // A property through its class is Python's `property` object, which cannot be
            // called; it ran as a method instead (roadmap 1.9.895).
            self.untyped(arguments);
            let message =
                format!("`{callee}` is a property, which cannot be called through its class");
            let hint = format!("read it from a value: `value.{callee}`");
            return self
                .lowerer
                .error(attribute, &message, "a property", Some(&hint));
        }
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return self.untyped(arguments);
        };
        // Through the class, each argument is matched from `self` on (decision 0086, point 6).
        let overloads = self.operator_methods(ty, &callee);
        let (item, signature) = if overloads.len() > 1 {
            match self.choose_method(node, &callee, &overloads, 0, arguments) {
                Ok(chosen) => chosen,
                Err(error) => {
                    self.untyped(arguments);
                    return error;
                }
            }
        } else {
            let signature = relations::substitute_signature(
                self.db,
                signature,
                nominal.file,
                &parameters,
                &type_arguments,
            );
            (item, signature)
        };
        self.check_call(
            node,
            &callee,
            &signature,
            None,
            Callee::Method(item),
            arguments,
        )
    }

    /// Reports the call of a method reached through an embedded field, `function`, that takes
    /// its struct as `Owned`: it would move the field out and leave the outer struct with a
    /// hole. Returns the unknown type after reporting, and `None` for any other call.
    fn owned_promotion(
        &mut self,
        function: NodeId,
        callee: &str,
        receiver: Option<&Passed<'db>>,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if receiver.is_none_or(|receiver| receiver.mode != Mode::Owned)
            || self.typed.promotion(function).is_empty()
        {
            return None;
        }
        let message = format!("`{callee}` takes its embedded struct as `Owned`");
        self.untyped(arguments);
        Some(self.lowerer.error(
            function,
            &message,
            "would move a field out of the struct",
            Some(
                "call it on the embedded field by name, `value.field.method()`, which moves the \
                 whole struct",
            ),
        ))
    }

    /// `value.method(arguments)` where `value` has the type `base`, a type parameter bounded by
    /// the user trait `bound` (decision 0031): the method `bound`, or a trait it requires,
    /// lists, with `Self` in its signature replaced by `base`. The call is recorded as calling
    /// the trait's method with `base` as its one type argument; each instance of the generic
    /// function calls the method of the type `base` stands for.
    fn trait_method_call(
        &mut self,
        node: NodeId,
        function: NodeId,
        base: Type<'db>,
        bound: UserTrait,
        receiver: &Passed<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let Some(attribute) = self.tree.child(function, Role::Attribute) else {
            return self.untyped(arguments);
        };
        let callee = self.tree.text(attribute, self.text);
        let package = self.lowerer.package;
        let available = traits::closure(self.db, package, [bound]);
        let Some((owner, item)) = traits::find_method(self.db, package, &available, callee) else {
            if callee == "copy" {
                let receiver = Passed { ..*receiver };
                return self.parameter_copy(node, base, receiver, arguments);
            }
            self.untyped(arguments);
            let message = format!("`{}` has no method `{callee}`", self.show(base));
            let hint = format!(
                "`{}` has only the methods its bound `{}` and the traits it requires list",
                self.show(base),
                bound.name(self.db)
            );
            return self
                .lowerer
                .error(function, &message, "not in the trait", Some(&hint));
        };
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return self.untyped(arguments);
        };
        let signature =
            relations::substitute_signature(self.db, signature, owner.file, &[owner.name], &[base]);
        let receiver = signature.parameters.first().map(|parameter| Passed {
            mode: parameter.mode,
            ..*receiver
        });
        let callee = callee.to_owned();
        let method = Callee::Method(item);
        let returns = self.check_call(node, &callee, &signature, receiver, method, arguments);
        // The trait's method is generic in the implementing type: each instance substitutes
        // `base` and finds that type's method (`types::Call::type_arguments`).
        if let Some(call) = self.typed.calls.get_mut(&Key(node)) {
            call.type_arguments = vec![base];
        }
        returns
    }

    /// Checks the arguments of the call of `name` on `base`, a type with no methods, then
    /// reports the call.
    fn no_method(
        &mut self,
        function: NodeId,
        base: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        self.untyped(arguments);
        self.no_member(function, base, name, true)
    }
}

/// The signature of the built-in `copy` of a `str` or a struct of type `base`, and of
/// `conjugate` of a complex number: it borrows the value and returns a new one of the same type.
pub(super) fn copy_signature(base: Type<'_>) -> Signature<'_> {
    Signature {
        type_parameters: Vec::new(),
        parameters: vec![Parameter {
            name: "self".to_owned(),
            ty: base,
            mode: Mode::Borrow,
            default: false,
        }],
        returns: base,
    }
}
