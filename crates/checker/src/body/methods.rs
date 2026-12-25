//! Method calls: `value.method(arguments)` on a struct, an array, a `Fixed` vector, a built-in
//! container, or a type parameter bounded by a user trait, checked against the method's
//! signature like any other call.

use super::calls::Arguments;
use super::exclusive::Passed;
use super::members::Member;
use super::{Body, relations};
use crate::forms::is_copy;
use crate::outline::{Base, Kind, outline};
use crate::properties::is_property;
use crate::traits::{self, Trait, UserTrait};
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{
    Callee, Declaration, Item, Key, Mode, Parameter, Primitive, Signature, Type, TypeKind,
};

impl<'db> Body<'db> {
    /// Whether the container method `callee` on a value of type `base` changes that value:
    /// `append`, `insert`, `extend`, `pop`, `remove`, `clear`, `sort` and `reverse` on a list,
    /// `fill` on an array.
    fn container_method_changes(&self, base: Type<'db>, callee: &str) -> bool {
        match base.kind(self.db) {
            TypeKind::List(_) => matches!(
                callee,
                "append" | "insert" | "extend" | "pop" | "remove" | "clear" | "sort" | "reverse"
            ),
            TypeKind::Array { .. } | TypeKind::Fixed { .. } => callee == "fill",
            _ => false,
        }
    }

    /// `value.method(arguments)` when `value`, of type `base`, is of a class of the standard
    /// library whose methods the checker types itself: a `Path`'s, a FITS `Header`'s `get`, `set`
    /// and `pop`, or a `NetCDF` or HDF5 file's; or is a `DeviceArray`. `None` for any other call.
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
        if self.is_header(base)
            && let Some(result) =
                self.header_method(node, (value, base), callee, arguments, expected)
        {
            return Some(result);
        }
        self.float_bits_method(node, (value, base), callee, arguments)
            .or_else(|| self.device_method(node, (value, base), callee, arguments))
            .or_else(|| self.netcdf_method(node, (value, base), callee, arguments, expected))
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
        let base = self.before_dot(value, self.h5by_receiver(value, &callee));
        if self.maybe_none(value, base) {
            self.untyped(arguments);
            return self.lowerer.unknown();
        }
        let converted = self.standing_quantity(function, (value, base), &callee);
        if let Some(result) = self
            .quantity_to(node, converted, &callee, arguments)
            .or_else(|| self.quantity_or_column(node, (value, base), &callee, arguments))
        {
            return result;
        }
        // A method of a quantity's array, such as `sum`, is the array's, in its unit (0078).
        let written = base;
        let Some((base, unit)) = self.unit_method_view(node, base, &callee) else {
            return self.untyped(arguments);
        };
        if base != written {
            let checked = self.method_units(node, written, &callee, arguments);
            let result = self
                .container_method(node, base, &callee, arguments)
                .unwrap_or_else(|| self.untyped(arguments));
            self.forget_early(&checked);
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
        if let Some(item) = base.set_item(self.db) {
            return self.set_method(node, (value, base), item, &callee, arguments);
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
        // A body checked for one choice of its type parameters still copies a number by
        // `value.copy()`, as the type parameter it is written with does.
        if callee == "copy" && self.lowerer.is_instance() && is_copy(self.db, base) {
            return self.parameter_copy(node, base, receiver, arguments);
        }
        let nominal = match base.kind(self.db) {
            TypeKind::Union(_) => return self.union_method(node, function, value, base, arguments),
            TypeKind::Primitive(Primitive::Complex(_)) => {
                return self.complex_method(node, function, receiver, &callee, arguments);
            }
            TypeKind::Str => {
                return self.text_method(node, function, receiver, &callee, arguments);
            }
            TypeKind::Struct(nominal) => nominal.clone(),
            TypeKind::Parameter { .. } if callee == "copy" => {
                return self.parameter_copy(node, base, receiver, arguments);
            }
            TypeKind::Enum(_) if callee == "name" || callee == "value" => {
                return self.property_called(node, &callee, arguments);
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

    /// The methods decided before the receiver's own: those of a quantity, `dot` of two quantity
    /// arrays, and `std` and `var` of a frame's column that do not name `ddof`. `None` for every
    /// other call.
    fn quantity_or_column(
        &mut self,
        node: NodeId,
        (value, base): (NodeId, Type<'db>),
        callee: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        self.unit_method(node, (value, base), callee, arguments)
            .or_else(|| self.quantity_dot(node, base, callee, arguments))
            .or_else(|| self.column_spread(node, (value, base), callee, arguments))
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
                let overloads = self.overloads_on_value(defines, &callee);
                let (item, signature) = match overloads.as_slice() {
                    // The method's type parameters are named in the file that defines it,
                    // which for one promoted from an embedded struct may be another file than
                    // `base`'s: substituted in `base`'s, `T` stayed open (roadmap 1.9.858).
                    [] => (
                        item,
                        relations::substitute_signature(
                            self.db,
                            signature,
                            item.file(self.db),
                            &parameters,
                            &type_arguments,
                        ),
                    ),
                    [only] => only.clone(),
                    [(item, _), ..]
                        if self
                            .refused_settings(item.file(self.db), arguments)
                            .is_some() =>
                    {
                        return self.lowerer.unknown();
                    }
                    _ => match self.choose_method(node, &callee, &overloads, 1, arguments) {
                        Ok(chosen) => chosen,
                        Err(error) => {
                            self.untyped(arguments);
                            return error;
                        }
                    },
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
                self.refuse_no_copy(node, base);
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
    /// `Array.zeros(n)` or `Array[f64, 1].zeros(n)`, `Fixed[f64, (3,)].zeros()` or `Vec3.zeros()`
    /// on an alias of a `Fixed` type, or a method of a struct called through its class,
    /// `Point.origin()` (the `struct_function` method), a generic struct's with its type arguments
    /// written, `Pair[f64].both(1.5)`, or found from the arguments, `Pair.both(1.5)` (the
    /// `generic_struct_function` method). Returns `None` when `value` is not a class.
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
            Some(Definition::Builtin("Array")) if matches!(callee, "zeros" | "ones" | "fill") => {
                Some(self.typed_array_function(node, value, callee, arguments))
            }
            Some(Definition::Builtin("Fixed")) if subscript => {
                let fixed = self.lowerer.lower(value);
                Some(self.fixed_function(node, fixed, callee, arguments))
            }
            Some(Definition::Builtin("DataFrame")) if !subscript => {
                Some(self.frame_function(node, callee, arguments, expected))
            }
            Some(&Definition::Builtin(owner))
                if matches!(owner, "Array" | "Fixed" | "list" | "dict" | "tuple" | "str")
                    || Primitive::from_name(owner).is_some() =>
            {
                Some(self.no_class_function(node, owner, callee, arguments))
            }
            Some(&Definition::Local(binding))
                if !subscript && self.lowerer.is_type_parameter(binding) =>
            {
                let base = self.lowerer.lower(value);
                let Some(Trait::User(bound)) = self.trait_of(base) else {
                    return None;
                };
                Some(self.trait_class_function(node, attribute, base, bound, arguments))
            }
            Some(&Definition::Item(file, name)) => {
                let parameters = match outline(self.db, file).get(name).map(|entry| &entry.kind) {
                    Some(Kind::Class(class)) if class.base == Base::Struct => {
                        class.type_parameters.clone()
                    }
                    // A method of a constant's value, `c.to(u.m / u.s)`, is an ordinary call.
                    Some(Kind::Constant) => return None,
                    Some(Kind::Function)
                        if !subscript
                            && self.makes_a_value(Item::new(
                                self.db,
                                self.lowerer.package,
                                file,
                                name,
                            )) =>
                    {
                        self.untyped(arguments);
                        return Some(self.member_of_function(value, attribute));
                    }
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
                        if let Some(result) =
                            self.table_function(node, ty, callee, arguments, expected)
                        {
                            return Some(result);
                        }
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
        let Some(found) = traits::find_method(self.db, package, &available, callee) else {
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
        let callee = callee.to_owned();
        self.call_of_trait(node, &callee, found, *receiver, arguments)
    }

    /// The call `node`, written as `callee`, of the method `item` that the trait `owner` lists, on
    /// `receiver`, whose type is a type parameter. The method is that of whatever type implements
    /// the trait, and so is each default the call leaves out.
    pub(super) fn call_of_trait(
        &mut self,
        node: NodeId,
        callee: &str,
        (owner, item): (UserTrait, Item<'db>),
        receiver: Passed<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let base = receiver.ty;
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return self.untyped(arguments);
        };
        let signature =
            relations::substitute_signature(self.db, signature, owner.file, &[owner.name], &[base]);
        let receiver = signature.parameters.first().map(|parameter| Passed {
            mode: parameter.mode,
            ..receiver
        });
        let method = Callee::Method(item);
        let returns = self.check_call(node, callee, &signature, receiver, method, arguments);
        // The trait's method is generic in the implementing type: each instance substitutes
        // `base` and finds that type's method (`types::Call::type_arguments`).
        if let Some(call) = self.typed.calls.get_mut(&Key(node)) {
            call.type_arguments = vec![base];
        }
        self.skipped_default(node, callee, &signature);
        returns
    }

    /// Reports a default that the call `node` of a trait's method leaves out before an argument it
    /// gives by name, `shape.area(unit=2)`. The type that implements the trait has the default,
    /// and only those at the end can be added once it is known.
    pub(super) fn skipped_default(
        &mut self,
        node: NodeId,
        callee: &str,
        signature: &Signature<'db>,
    ) {
        let Some(call) = self.typed.calls.get(&Key(node)) else {
            return;
        };
        let given = &call.arguments;
        let last = given.iter().rposition(Option::is_some).unwrap_or(0);
        let skipped = given[..last].iter().position(Option::is_none);
        let Some(parameter) = skipped.and_then(|skipped| signature.parameters.get(skipped)) else {
            return;
        };
        let name = &parameter.name;
        let message = format!(
            "`{callee}` is called through a trait without `{name}`, but with an argument after it"
        );
        let hint = format!(
            "the default of `{name}` is that of the type that implements the trait; give `{name}` \
             here too, or leave out every argument after it"
        );
        self.lowerer.error(
            node,
            &message,
            &format!("`{name}` is left out"),
            Some(&hint),
        );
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
        borrows: false,
    }
}
