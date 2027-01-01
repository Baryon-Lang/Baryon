//! Facts about types that lowering decides by: which values copy and which own memory, and the
//! type two numbers meet at.

use crate::builder::Builder;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Complex, Declaration, Float, Item, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether a value of type `ty` is copied rather than moved, as [`Builder::copies`] says.
    ///
    /// Every way out of a function asks it of every variable, and a generic struct's answer
    /// builds the types of its fields, so each type is worked out once.
    pub(crate) fn is_copy(&self, ty: Type<'db>) -> bool {
        let known = self.copies.borrow().get(&ty).copied();
        known.unwrap_or_else(|| {
            let copies = self.copies(ty);
            self.copies.borrow_mut().insert(ty, copies);
            copies
        })
    }

    /// Whether a value of type `ty` is copied rather than moved: numbers, `bool`, `None`,
    /// enums, `Fixed` arrays, functions, `Copy` structs (a generic one when its type arguments
    /// make every field a copy type), and tuples, optionals and unions of those.
    /// The same rule as the checker's moves (decision 0006). A type parameter copies when its
    /// bound is `Copy`, `Number` or `Float`.
    fn copies(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Primitive(_)
            | TypeKind::None
            | TypeKind::Enum(_)
            | TypeKind::Fixed { .. }
            | TypeKind::Callable { .. }
            | TypeKind::Function { .. }
            | TypeKind::Unit(_)
            | TypeKind::Unknown => true,
            TypeKind::Str
            | TypeKind::TextArray
            | TypeKind::OptionalArray(_)
            | TypeKind::List(_)
            | TypeKind::Dict { .. }
            | TypeKind::Array { .. }
            | TypeKind::DeviceArray { .. }
            | TypeKind::DataFrame { .. }
            | TypeKind::Standard(_)
            | TypeKind::Unpacked(_) => false,
            TypeKind::Tuple(items) | TypeKind::Union(items) => {
                items.iter().all(|&item| self.is_copy(item))
            }
            TypeKind::Optional(value) | TypeKind::Quantity { value, .. } => self.is_copy(*value),
            TypeKind::Fallible { value, errors } => {
                self.is_copy(*value) && errors.iter().all(|&error| self.is_copy(error))
            }
            // A generic `Copy` struct copies for the type arguments that make every field a
            // copy type, and moves for the rest (decision 0090).
            TypeKind::Struct(nominal) => {
                let item = Item::new(self.db, self.package, nominal.file, nominal.name);
                matches!(
                    self.db.declaration(item).declaration,
                    Declaration::Struct { copy: true, .. }
                ) && (nominal.arguments.is_empty()
                    || self
                        .field_types(item, ty)
                        .into_iter()
                        .all(|field| self.is_copy(field)))
            }
            TypeKind::Parameter { file, name } => *file == self.file && self.copy_bound(*name),
        }
    }

    /// Whether `ty` names a type parameter anywhere inside it, as a generic struct's field
    /// `T | None` does. Such a type means nothing in a body that is not generic, so a value is
    /// not converted to it.
    pub(crate) fn is_generic(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Parameter { .. } => true,
            TypeKind::Tuple(items) => items.iter().any(|&item| self.is_generic(item)),
            TypeKind::List(element)
            | TypeKind::Optional(element)
            | TypeKind::Array { element, .. }
            | TypeKind::DeviceArray { element, .. }
            | TypeKind::Fixed { element, .. } => self.is_generic(*element),
            TypeKind::Dict { key, value } => self.is_generic(*key) || self.is_generic(*value),
            TypeKind::Struct(nominal) | TypeKind::Enum(nominal) => nominal
                .arguments
                .iter()
                .any(|&argument| self.is_generic(argument)),
            TypeKind::Callable {
                parameters,
                returns,
                ..
            } => {
                parameters
                    .iter()
                    .any(|&parameter| self.is_generic(parameter))
                    || self.is_generic(*returns)
            }
            TypeKind::Fallible { value, errors } => {
                self.is_generic(*value) || errors.iter().any(|&error| self.is_generic(error))
            }
            _ => false,
        }
    }

    /// Whether a value of type `ty` owns memory that a drop frees. Every type that moves does.
    pub(crate) fn needs_drop(&self, ty: Type<'db>) -> bool {
        !self.is_copy(ty)
    }

    /// Whether the type parameter whose `Name` node is `name`, declared by this function or its
    /// class, has a bound whose types all copy.
    fn copy_bound(&self, name: NodeId) -> bool {
        matches!(
            self.parameter_bound(name),
            Some("Copy" | "Number" | "Float")
        )
    }

    /// Whether `ty` is a type parameter of the function being lowered, or of its class, bounded
    /// by `Float`, so every instance is `f32` or `f64` and float arithmetic, comparisons and
    /// `math` functions apply to it as they do to those types.
    pub(crate) fn is_float_parameter(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Parameter { file, name } => {
                *file == self.file && self.parameter_bound(*name) == Some("Float")
            }
            _ => false,
        }
    }

    /// Whether `ty` is a type parameter of the function being lowered, or of its class, bounded
    /// by `Number` or `Float`, so every instance is a number type and has a zero and a one.
    pub(crate) fn is_number_parameter(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Parameter { file, name } => {
                *file == self.file
                    && matches!(self.parameter_bound(*name), Some("Number" | "Float"))
            }
            _ => false,
        }
    }

    /// The name of the built-in trait that bounds the type parameter `name`, such as `"Float"`
    /// in `def f[T: Float]`, looked up in the function being lowered and then its class.
    fn parameter_bound(&self, name: NodeId) -> Option<&'static str> {
        match self.definition(self.written_bound(name)?) {
            Some(Definition::Builtin(builtin)) => Some(builtin),
            _ => None,
        }
    }

    /// The bound written on the type parameter whose `Name` node is `name`, of the function
    /// being lowered or of its class.
    pub(crate) fn written_bound(&self, name: NodeId) -> Option<NodeId> {
        let tree = self.tree;
        [Some(self.function), self.class]
            .into_iter()
            .flatten()
            .filter_map(|definition| tree.child(definition, Role::TypeParameters))
            .flat_map(|parameters| tree.children(parameters))
            .filter(|&variable| tree.kind(variable) == SyntaxKind::TypeVariable)
            .find(|&variable| tree.child(variable, Role::Name) == Some(name))
            .and_then(|variable| tree.child(variable, Role::Bound))
    }

    /// The number type two operands of these types convert to before they are combined
    /// (decision 0014): the same type, the float for an integer and a float, the
    /// complex type for a real number and a complex one. The checker accepted the program, so
    /// any other pair is already the same type, and the left one is returned.
    pub(crate) fn common(&self, left: Type<'db>, right: Type<'db>) -> Type<'db> {
        let rank = |ty: Type<'db>| match ty.kind(self.db) {
            TypeKind::Primitive(Primitive::Integer(_)) => 1,
            TypeKind::Primitive(Primitive::Float(_)) => 2,
            TypeKind::Primitive(Primitive::Complex(_)) => 3,
            _ => 0,
        };
        if rank(right) > rank(left) {
            right
        } else {
            left
        }
    }

    /// The number type two operands of these types are compared in: the type they [meet
    /// in](Self::common), but with 64-bit floats where one is a 32- or 64-bit integer. An `f32`
    /// has 24 digits, so 16777217 compared in it would equal 16777216 (issue #3070). The answer
    /// is a `bool` either way. Past 2⁵³ an `f64` rounds an integer too, as in `NumPy`.
    pub(crate) fn comparison_type(&self, left: Type<'db>, right: Type<'db>) -> Type<'db> {
        let wide = |ty: Type<'db>| {
            matches!(
                ty.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(integer)) if integer.bits() >= 32
            )
        };
        let common = self.common(left, right);
        let primitive = match *common.kind(self.db) {
            TypeKind::Primitive(Primitive::Float(_)) => Primitive::Float(Float::F64),
            TypeKind::Primitive(Primitive::Complex(_)) => Primitive::Complex(Complex::C128),
            _ => return common,
        };
        if wide(left) || wide(right) {
            Type::new(self.db, TypeKind::Primitive(primitive))
        } else {
            common
        }
    }

    /// Whether `ty` is an integer type.
    pub(crate) fn is_integer(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Integer(_)))
    }

    /// The type a `T | None` holds, or `None` when `ty` is not optional.
    pub(crate) fn optional_value(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Optional(value) => Some(*value),
            _ => None,
        }
    }

    /// Whether a value of type `from` changes representation when used as a `to`, as
    /// `coerce` does it: a number converted, or a value wrapped as a `T | None` or a union.
    pub(crate) fn converts(&self, from: Type<'db>, to: Type<'db>) -> bool {
        if from == to {
            return false;
        }
        if let Some(value) = self.optional_value(to)
            && (value == from
                || matches!(from.kind(self.db), TypeKind::None)
                || self
                    .union_members(value)
                    .is_some_and(|members| members.contains(&from)))
        {
            // A member going to a generic's `T | None` with `T` fixed to its union goes into
            // the union first (roadmap 1.9.341).
            return true;
        }
        if self
            .union_members(to)
            .is_some_and(|members| members.contains(&from))
        {
            return true;
        }
        matches!(
            (from.kind(self.db), to.kind(self.db)),
            (TypeKind::Primitive(_), TypeKind::Primitive(_))
        )
    }
}
