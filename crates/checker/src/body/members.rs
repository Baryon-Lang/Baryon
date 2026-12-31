//! Names after a dot: a module's member, an enum's member, a struct's field or method, its own
//! or an embedded struct's (the `embed` module), and an array's attributes; and the errors for
//! a method used as a value or a struct value called as a function (decision 0026).

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use super::paths::is_path_property;
use crate::embed::{self, Lookup, Own};
use crate::outline::{Base, Kind, outline};
use crate::properties::is_property;
use database::Definition;
use syntax::{NodeId, Role};
use types::{Callee, Declaration, Item, Key, Nominal, StandardType, Type, TypeKind};

/// What a name after a dot refers to on a struct.
pub(super) enum Member<'db> {
    /// A field, with the struct's type arguments substituted into its type.
    Field(Type<'db>),
    /// A method, with the class's type parameters and the struct's type arguments, to
    /// substitute into its signature.
    Method {
        /// The method.
        item: Item<'db>,
        /// The `Name` nodes of the class's type parameters.
        parameters: Vec<NodeId>,
        /// The struct's type arguments.
        arguments: Vec<Type<'db>>,
        /// The struct that defines the method: the one named, or one it embeds.
        owner: Nominal<'db>,
    },
    /// `copy`, which every struct has unless it defines its own: a new struct holding a copy
    /// of each field. It is how to keep a struct and also move it (language reference,
    /// "Values and references", "Moves").
    Copy,
}

impl<'db> Body<'db> {
    /// The type of `value`, the part of `value.name` before the dot, where `name` stands for no
    /// member of a module. Of a module it is unknown and not an error: name resolution has said
    /// that the module has no such name.
    pub(super) fn before_dot(&mut self, value: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        self.note_accessor(value);
        match self.lowerer.definition(value) {
            Some(Definition::Module(_) | Definition::Standard { member: None, .. }) => {
                self.lowerer.unknown()
            }
            _ => self.expression(value, expected),
        }
    }

    /// `value.name`: a module's member, an enum's member, or a struct's field. `expected` is the
    /// type the context needs, which picks the overload a module's function stands for.
    pub(super) fn attribute(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let (Some(value), Some(attribute)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Attribute),
        ) else {
            return self.lowerer.unknown();
        };
        if self.lowerer.definition(attribute).is_some() {
            return self.name(attribute, expected);
        }
        if let Some(ty) = self.read_early(node) {
            return ty;
        }
        if let Some(&Definition::Item(file, class)) = self.lowerer.definition(value)
            && !self.is_unit_constant(file, class)
        {
            return self.class_attribute(node, file, class, attribute);
        }
        let base = self.before_dot(value, None);
        if self.maybe_none(value, base) {
            return self.lowerer.unknown();
        }
        let name = self.tree.text(attribute, self.text);
        if let Some(ty) = self
            .date_accessor(node, base, name)
            .or_else(|| self.date_part(node, value, name))
        {
            return ty;
        }
        if let Some(ty) = self.fits_attribute(node, (value, base), name, expected) {
            return ty;
        }
        let own = self.quantity_attribute(node, (value, base), name);
        if let Some(ty) = own.or_else(|| self.unit_attribute(node, (value, base), name)) {
            return ty;
        }
        // `shape`, `size` and `T` of a quantity's array; `T` keeps the unit (0078).
        let written = base;
        let (base, unit) = self.unit_view(base);
        if unit.is_some() {
            return match self.array_attribute(node, base, name) {
                Some(ty) => self.with_unit(ty, unit.filter(|_| name == "T")),
                None => self.no_member(node, written, name, false),
            };
        }
        if self.quantity_parts(base).is_some() || matches!(base.kind(self.db), TypeKind::Unit(_)) {
            return self.no_member(node, base, name, false);
        }
        if let Some(ty) = self.unbuilt_array_attribute(node, base, name) {
            return ty;
        }
        if let Some(ty) = self.array_attribute(node, base, name) {
            return ty;
        }
        if let Some(ty) = self.device_attribute(node, base, name) {
            return ty;
        }
        if name == "unchecked" {
            return self.unchecked_elsewhere(node, base);
        }
        if let Some(ty) = self.complex_attribute(node, base, name) {
            return ty;
        }
        let name = name.to_owned();
        if let Some(ty) = self.frame_attribute(node, base, &name) {
            return ty;
        }
        let name = name.as_str();
        if self.is_path(base) && !is_path_property(name) {
            return self.path_attribute(node, name);
        }
        if let Some(ty) = self.netcdf_attribute(node, base, name) {
            return ty;
        }
        let TypeKind::Struct(nominal) = base.kind(self.db) else {
            if self.has_no_attributes(base) {
                return self.fieldless_attribute(node, base, name);
            }
            if matches!(base.kind(self.db), TypeKind::Union(_)) {
                return self.union_attribute(node, base, name);
            }
            if matches!(base.kind(self.db), TypeKind::Parameter { .. }) {
                return self.parameter_attribute(node, base, name);
            }
            return self.lowerer.unknown();
        };
        match self.member(node, nominal, base, attribute) {
            Some(Member::Field(ty)) => ty,
            Some(Member::Method {
                item,
                parameters,
                arguments,
                ..
            }) if is_property(self.db, item) => self.property_read(
                node,
                (value, base),
                item,
                (nominal.file, &parameters, &arguments),
            ),
            Some(Member::Method { .. } | Member::Copy) => self.method_value(node, name),
            None => self.lowerer.unknown(),
        }
    }

    /// Reports the attribute `name` of `base`, a type parameter, and returns the unknown type.
    fn parameter_attribute(&mut self, node: NodeId, base: Type<'db>, name: &str) -> Type<'db> {
        self.lowerer.error(
            node,
            &format!("`{}` has no attribute `{name}`", self.show(base)),
            "not known for a type parameter",
            Some(
                "a type parameter has only what its bound allows, and a trait has methods only: \
                 call a method such as `body.mass()`",
            ),
        )
    }

    /// Reports the attribute `name` of `base`, an array of text or of optional elements, which
    /// have `shape`, `size` and `ndim` alone, and returns the unknown type; `None` for one of
    /// those three and for any other type.
    fn unbuilt_array_attribute(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
    ) -> Option<Type<'db>> {
        if matches!(name, "shape" | "size" | "ndim") {
            return None;
        }
        let what = format!("`{name}`");
        if self.is_text_array(base) {
            return Some(self.text_array_unbuilt(node, &what));
        }
        if self.is_optional_array(base) {
            return Some(self.optional_array_unbuilt(node, &what));
        }
        None
    }

    /// Reports the attribute `name` read from a union not narrowed to one member, such as
    /// `u.x` with `u: A | B` (roadmap 1.9.195). Before, it had no type and the build stopped
    /// in lowering with a message about something else.
    fn union_attribute(&mut self, node: NodeId, base: Type<'db>, name: &str) -> Type<'db> {
        let message = format!("`{}` has no attribute `{name}`", self.show(base));
        self.lowerer.error(
            node,
            &message,
            "may be any member of the union",
            Some(&format!(
                "narrow it to one member first: `match value:` with `case A() as a:`, then \
                 read `a.{name}`"
            )),
        )
    }

    /// Reports `value.unchecked` on a value that is not an `Array` or a `Fixed`, such as a list:
    /// unchecked access is for arrays only (the reference, "Unchecked access"). Before, the
    /// attribute had no type, so a list's element read through it escaped the move and
    /// exclusivity checks and freed a string twice (roadmap 1.9.143), and lowering failed with
    /// messages about an unknown type (roadmap 1.9.144).
    fn unchecked_elsewhere(&mut self, node: NodeId, base: Type<'db>) -> Type<'db> {
        let message = format!("`{}` has no attribute `unchecked`", self.show(base));
        self.lowerer.error(
            node,
            &message,
            "not an array",
            Some(
                "`.unchecked` reads an element of an `Array` or a `Fixed` with no bounds check; \
                 index anything else as usual, `xs[i]`",
            ),
        )
    }

    /// Reports the method `name` read as a value, `node`, such as `s.at` passed where a
    /// `Callable` is expected, or `Scale.double`. Version 0 passes only a module-level function
    /// as a value (decision 0026); a bound method would need its receiver kept with it at run
    /// time. Before, this failed in lowering or the backend.
    pub(super) fn method_value(&mut self, node: NodeId, name: &str) -> Type<'db> {
        let message = format!("the method `{name}` cannot be used as a value in version 0");
        self.lowerer.error(
            node,
            &message,
            "a method, not called",
            Some(
                "only a module-level function can be passed as a `Callable` (decision 0026); \
                 call the method inside one, or make the type implement a trait and pass the \
                 value",
            ),
        )
    }

    /// Whether a value of type `ty` has no fields or methods in version 0, so any name after a
    /// dot but an enum member's `name` and `value` is an error: a `str` (other than `copy`, which the caller
    /// handles), a real number, `bool`, an enum value, a tuple or `None`. A complex number's
    /// `real`, `imag` and `conjugate()` are checked before this (the `complex` module). `Array`,
    /// `Fixed`, `list`, structs and the standard library's types have their own.
    pub(super) fn has_no_members(&self, ty: Type<'db>) -> bool {
        matches!(
            ty.kind(self.db),
            TypeKind::Str
                | TypeKind::Primitive(_)
                | TypeKind::Enum(_)
                | TypeKind::Tuple(_)
                | TypeKind::None
                | TypeKind::Unit(_)
                | TypeKind::Quantity { .. }
        )
    }

    /// Whether a value of type `ty` has no attributes, so that `value.name` without a call is an
    /// error: one without [members](Self::has_no_members), a list, a dict, a function or a `File`.
    fn has_no_attributes(&self, ty: Type<'db>) -> bool {
        self.has_no_members(ty)
            || matches!(
                ty.kind(self.db),
                TypeKind::List(_)
                    | TypeKind::Dict { .. }
                    | TypeKind::Function { .. }
                    | TypeKind::Callable { .. }
                    | TypeKind::Standard(StandardType::File)
            )
    }

    /// `base.name` on a value whose type has no fields: an enum member's `name` or `value`
    /// (roadmap 1.7.52), and an error for anything else.
    fn fieldless_attribute(&mut self, node: NodeId, base: Type<'db>, name: &str) -> Type<'db> {
        match (name, base.kind(self.db)) {
            ("name", TypeKind::Enum(_)) => return Type::new(self.db, TypeKind::Str),
            ("value", TypeKind::Enum(nominal)) => return self.member_value(node, nominal),
            (_, TypeKind::Standard(StandardType::File)) => return self.file_attribute(node, name),
            _ => {}
        }
        self.no_member(node, base, name, false)
    }

    /// Reports `base.name`, or the call `base.name(...)` when `call`, on a value whose type
    /// has no fields or methods in version 0, such as `"abc".upper()` or `x.real`. Before,
    /// these were left unchecked and failed later as a call lowering does not handle.
    pub(super) fn no_member(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
        call: bool,
    ) -> Type<'db> {
        let what = if call { "method" } else { "attribute" };
        let message = format!("`{}` has no {what} `{name}`", self.show(base));
        let made = self.made_value_note(node, base, name);
        let advice = match base.kind(self.db) {
            _ if made.is_some() => made.as_deref().unwrap_or_default(),
            TypeKind::Str => "a `str` has no attributes, only methods such as `split` and `strip`",
            TypeKind::Quantity { .. } => {
                "a quantity has `value`, `unit`, `to(...)` and `to_value(...)`; an array's \
                 other members are reached through `.value`"
            }
            TypeKind::List(_) => {
                "a list has methods, which are called, and no attributes; `len(xs)` counts its \
                 items, and `Array(xs)` makes an array of them, which has `shape`"
            }
            TypeKind::Dict { .. } => {
                "a dict has methods, which are called, and no attributes; read the value of a key \
                 with `d[key]`"
            }
            TypeKind::Function { .. } | TypeKind::Callable { .. } => {
                "a function is called; it has no attributes"
            }
            TypeKind::Unit(_) => "a unit multiplies, divides and takes a power; it has no members",
            TypeKind::Enum(_) => {
                "an enum member has `name`, its name in the class, and `value`, what is written \
                 after it"
            }
            _ => "version 0 defines no methods or attributes on numbers, `bool` or tuples",
        };
        self.lowerer
            .error(node, &message, "not defined on this type", Some(advice))
    }

    /// The note for `name` after a value of type `base` in the expression `node`, where that value
    /// is a function that a call with no arguments runs: `cosmo.age` after `cosmo = Planck18`,
    /// which `AstroPy`'s users write for a cosmology. `None` for anything else.
    fn made_value_note(&self, node: NodeId, base: Type<'db>, name: &str) -> Option<String> {
        let callable = match base.kind(self.db) {
            TypeKind::Function { callable, .. } => *callable,
            _ => base,
        };
        let TypeKind::Callable { parameters, .. } = callable.kind(self.db) else {
            return None;
        };
        let value = self.quoted(self.tree.child(node, Role::Value)?);
        parameters.is_empty().then(|| {
            format!("it is a function: call it for the value it makes, as in `{value}().{name}`")
        })
    }

    /// `Class.name`: an enum member, checked to exist. Anything else on a class, such as
    /// `Vec3.zeros`, is typed by a later slice.
    fn class_attribute(
        &mut self,
        node: NodeId,
        file: database::File,
        class: NodeId,
        attribute: NodeId,
    ) -> Type<'db> {
        let is_enum = matches!(
            outline(self.db, file).get(class).map(|entry| &entry.kind),
            Some(Kind::Class(class)) if class.base == Base::Enum
        );
        let item = Item::new(self.db, self.lowerer.package, file, class);
        if !is_enum {
            return self.class_function_value(node, item, attribute);
        }
        let Declaration::Enum { variants, .. } = &self.db.declaration(item).declaration else {
            return self.lowerer.unknown();
        };
        let wanted = self.tree.text(attribute, self.text);
        if !variants.iter().any(|variant| variant == wanted) {
            let class_name = self
                .db
                .parse(file)
                .tree()
                .text(class, file.source(self.db).text());
            let message = format!("`{class_name}` has no member `{wanted}`");
            return self.lowerer.error(node, &message, "not a member", None);
        }
        let nominal = Nominal {
            file,
            name: class,
            arguments: Vec::new(),
        };
        Type::new(self.db, TypeKind::Enum(nominal))
    }

    /// The call `node` of `function`, a value of the struct type `ty` named `callee`: a call of
    /// its `__call__` method, with the value as `self`, as Python calls an object (decision 0058).
    /// `p(3.0)` is checked and recorded exactly as `p.__call__(3.0)`, so it costs what a method
    /// call costs, and an overloaded `__call__` is picked by the arguments as the method call
    /// picks it. A struct without `__call__` cannot be called.
    pub(super) fn called_struct(
        &mut self,
        (node, function): (NodeId, NodeId),
        callee: &str,
        ty: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let Some((item, signature)) = self.dunder_method(ty, "__call__") else {
            self.untyped(arguments);
            let message = format!(
                "`{callee}` has type `{}`, which cannot be called",
                self.show(ty)
            );
            let hint =
                "a struct is called through a `__call__` method, which this one does not define";
            return self
                .lowerer
                .error(node, &message, "not a function", Some(hint));
        };
        // A `__call__` defined more than once is picked by its arguments, as `p.__call__(3.0)`
        // picks it (decision 0086).
        let overloads = self.operator_methods(ty, "__call__");
        let (item, signature) = if overloads.len() > 1 {
            match self.choose_method(node, callee, &overloads, 1, arguments) {
                Ok(chosen) => chosen,
                Err(error) => {
                    self.untyped(arguments);
                    return error;
                }
            }
        } else {
            (item, signature)
        };
        let receiver = signature.parameters.first().map(|parameter| Passed {
            node: function,
            mode: parameter.mode,
            ty,
        });
        self.check_call(
            node,
            callee,
            &signature,
            receiver,
            Callee::Method(item),
            arguments,
        )
    }

    /// The note for a struct with `__call__` passed where a `Callable` is expected: such a value
    /// can be called, but a `Callable` parameter takes only a module-level function, and
    /// decision 0058 leaves callable values out, since one would act as a closure.
    pub(super) fn callable_struct_note(
        &self,
        expected: Type<'db>,
        found: Type<'db>,
    ) -> Option<&'static str> {
        let callable = matches!(expected.kind(self.db), TypeKind::Callable { .. });
        (callable && self.dunder_method(found, "__call__").is_some()).then_some(
            "a struct with `__call__` can be called, but a `Callable` takes only a module-level \
             function (decisions 0026 and 0058); pass a function that calls it",
        )
    }

    /// The field or method `attribute` names on a struct of type `base`, its own or one
    /// reached through embedded fields (decision 0031), or `None` after reporting that it has
    /// neither. A name found through embedded fields records their path for lowering, keyed by
    /// `node`. A name two embedded structs provide at one depth was reported at the class, so
    /// it gives no second error here.
    pub(super) fn member(
        &mut self,
        node: NodeId,
        nominal: &Nominal<'db>,
        base: Type<'db>,
        attribute: NodeId,
    ) -> Option<Member<'db>> {
        let wanted = self.tree.text(attribute, self.text);
        match embed::lookup(self.db, self.lowerer.package, nominal, wanted) {
            Lookup::Found {
                path,
                member,
                owner,
            } => {
                if !path.is_empty() {
                    self.typed.promotions.insert(Key(node), path);
                }
                Some(match member {
                    Own::Field(ty) => Member::Field(ty),
                    Own::Method {
                        item,
                        parameters,
                        arguments,
                    } => Member::Method {
                        item,
                        parameters,
                        arguments,
                        owner,
                    },
                })
            }
            Lookup::Ambiguous(_) => None,
            Lookup::Missing if wanted == "copy" => Some(Member::Copy),
            // `__init__` reports the field nobody declared (the `python_classes` module).
            Lookup::Missing if self.set_by_initializer(nominal.file, nominal.name, wanted) => None,
            Lookup::Missing => {
                let message = format!("`{}` has no field or method `{wanted}`", self.show(base));
                let package = self.lowerer.package;
                let why = crate::receivers::missing_note(self.db, package, nominal, wanted)
                    .or_else(|| self.library_value_note(nominal, wanted));
                self.lowerer
                    .error(node, &message, "not defined on this struct", why.as_deref());
                None
            }
        }
    }
}
