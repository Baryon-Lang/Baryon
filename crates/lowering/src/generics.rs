//! Generic calls: a call site's view of a generic function's parameter types.
//!
//! A generic function's signature names its type parameters, `x: Owned[T]`. Every value a
//! caller builds for the call must have the type the call gives that parameter: the `int` that
//! `T` stands for at `first(3)`, or the `int | None` that `T | None` stands for at `show(3)`.
//! Monomorphization replaces the callee's type parameters only inside the callee's body, never
//! in its callers, so lowering instantiates the parameter types itself before it moves,
//! converts or borrows an argument. In a caller that is generic itself, a type argument may be
//! the caller's own parameter, `U` at `first(u)` in `def wrap[U](u: Owned[U])`; the argument
//! then has type `U`, which the caller's own instances replace.

use crate::builder::Builder;
use crate::frames::erase;
use mir::Argument;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, OpenUnit, Signature, Type, TypeDb, TypeKind, Unit};

impl<'db> Builder<'db> {
    /// The type parameters a call of `item` gives `type_arguments` for, in the same order: the
    /// class's first for a method of a generic class (roadmap 1.9.18), then the function's own.
    /// The implicit `Callable` type parameters of decision 0026 follow in `type_arguments` and
    /// are left out here; a `Callable` parameter keeps its own type at the call.
    pub(crate) fn type_parameters(
        &self,
        item: Item<'db>,
        signature: &Signature<'db>,
    ) -> Vec<Type<'db>> {
        parameters_in_scope(self.db, item, signature)
    }

    /// The type arguments of the class that declares `item`, for the call `node` with
    /// `arguments`: `[f64]` for `p.total()` with `p: Pair[f64]`, or `[T]` inside another
    /// generic body, which monomorphization replaces. They come from the value before the dot,
    /// which for a call through the class, `Pair.both(1.5)` or `Pair[f64].both(1.5)`, the
    /// checker types as the class with its type arguments, or else from the receiver, the
    /// first of `arguments`. A union stands for its first member, whose method `item` is. A call
    /// of the class that runs its `__init__`, `Grid(xs)`, has neither: they come from the struct
    /// the call gives. Empty for a function and for a method of a class with no type parameters.
    /// `None` when the class has type parameters but neither is a struct of that class, such as a
    /// method an embedded generic struct provides (decision 0031), which is not built yet.
    pub(crate) fn class_arguments(
        &self,
        item: Item<'db>,
        arguments: &[Option<NodeId>],
        node: NodeId,
    ) -> Option<Vec<Type<'db>>> {
        let tree = self.db.parse(item.file(self.db)).tree();
        let Some((_, Some(class))) = crate::definition(tree, item.name(self.db)) else {
            return Some(Vec::new());
        };
        let Some(parameters) = tree.child(class, Role::TypeParameters) else {
            return Some(Vec::new());
        };
        let count = tree.children_with(parameters, Role::Item).count();
        let before_dot = self
            .tree
            .child(node, Role::Function)
            .filter(|&function| self.tree.kind(function) == SyntaxKind::Attribute)
            .and_then(|function| self.tree.child(function, Role::Value));
        let text = item.file(self.db).source(self.db).text();
        let receiver = if tree.text(item.name(self.db), text) == "__init__" {
            Some(node)
        } else {
            arguments.first().copied().flatten()
        };
        // A method promoted from an embedded struct (decision 0031) takes the type arguments
        // of the embedded field, not of the struct written before the dot (roadmap 1.9.858). A
        // property read, `w.count`, is recorded as a call on the attribute itself, and its path
        // there too (roadmap 1.9.1211, Neon's issue #1730).
        let function = if self.tree.kind(node) == SyntaxKind::Attribute {
            Some(node)
        } else {
            self.tree.child(node, Role::Function)
        };
        let promotion = function
            .map(|function| self.typed.promotion(function).to_vec())
            .unwrap_or_default();
        before_dot.into_iter().chain(receiver).find_map(|value| {
            let ty = self.ty(value);
            let ty = self.through_promotion(ty, &promotion).unwrap_or(ty);
            // A call on a union is recorded as its first member's method (decision 0032).
            let ty = match ty.kind(self.db) {
                TypeKind::Union(members) => members.first().copied().unwrap_or(ty),
                _ => ty,
            };
            match ty.kind(self.db) {
                TypeKind::Struct(nominal)
                    if nominal.file == item.file(self.db)
                        && tree.child(class, Role::Name) == Some(nominal.name)
                        && nominal.arguments.len() == count =>
                {
                    Some(nominal.arguments.clone())
                }
                _ => None,
            }
        })
    }

    /// The type of the field `path` steps to through the embedded fields of the struct type
    /// `ty`, with `ty`'s type arguments in place; `None` when `path` is empty or does not step
    /// through structs.
    fn through_promotion(&self, ty: Type<'db>, path: &[u32]) -> Option<Type<'db>> {
        if path.is_empty() {
            return None;
        }
        path.iter().try_fold(ty, |ty, &step| {
            let TypeKind::Struct(nominal) = ty.kind(self.db) else {
                return None;
            };
            let item = Item::new(self.db, self.package, nominal.file, nominal.name);
            self.field_types(item, ty)
                .get(usize::try_from(step).ok()?)
                .copied()
        })
    }

    /// For a method `item` of a trait, the trait's `Self`, a type parameter named by the
    /// trait, with the type of the receiver, the first of `arguments`, that stands for it at
    /// this call. A trait has no written type parameters, so [`type_parameters`] leaves `Self`
    /// out, and without this a parameter `other: Self | None` or `self: Owned[Self]` kept the
    /// trait's own type at the call: the argument was passed unconverted and read as another
    /// layout (roadmap 1.9.1040, Neon's issue #1438). `None` for any other function.
    ///
    /// [`type_parameters`]: Self::type_parameters
    pub(crate) fn trait_self(
        &self,
        item: Item<'db>,
        arguments: &[Option<NodeId>],
    ) -> Option<(Type<'db>, Type<'db>)> {
        let file = item.file(self.db);
        let tree = self.db.parse(file).tree();
        let (_, class) = crate::definition(tree, item.name(self.db))?;
        let name = tree.child(class?, Role::Name)?;
        let trait_self = Type::new(self.db, TypeKind::Parameter { file, name });
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return None;
        };
        let receiver = self.ty(arguments.first().copied().flatten()?);
        let named = signature.parameters.iter().any(|parameter| {
            self.instantiate(parameter.ty, &[trait_self], &[receiver]) != parameter.ty
        });
        named.then_some((trait_self, receiver))
    }

    /// Whether `item` is a method that a trait lists, whose calls go to the method of the type that
    /// implements it.
    pub(crate) fn is_of_trait(&self, item: Item<'db>) -> bool {
        let file = item.file(self.db);
        let tree = self.db.parse(file).tree();
        let class = crate::definition(tree, item.name(self.db)).and_then(|(_, class)| class);
        class
            .and_then(|class| tree.child(class, Role::Arguments))
            .is_some_and(|bases| {
                tree.children_with(bases, Role::Item)
                    .any(|base| tree.text(base, file.source(self.db).text()) == "Protocol")
            })
    }

    /// Drops the arguments that the call `node` leaves out at the end of `passed`, when `item` is a
    /// trait's method: which default each takes is known once the type that implements the trait
    /// is, so they are added there (`monomorphize::extra_defaults`, issue #2729). False, with an
    /// error, when the call leaves one out before an argument it gives by name,
    /// `shape.area(unit=2)`: such a call is lowered for each instance instead.
    pub(crate) fn leave_out_defaults(
        &mut self,
        item: Item<'db>,
        passed: &mut Vec<Option<Argument<'db>>>,
        node: NodeId,
    ) -> bool {
        if !self.is_of_trait(item) {
            return true;
        }
        let last = passed.iter().rposition(Option::is_some);
        passed.truncate(last.map_or(0, |last| last + 1));
        let Some(skipped) = passed.iter().position(Option::is_none) else {
            return true;
        };
        if let Declaration::Function(signature) = &self.db.declaration(item).declaration
            && let Some(parameter) = signature.parameters.get(skipped)
        {
            let what = format!(
                "a call through a trait that leaves out `{}` but gives an argument after it",
                parameter.name
            );
            self.unsupported(node, &what);
        }
        false
    }

    /// The types of the fields of the struct `item`, in declaration order, as the struct type
    /// `built` has them; empty when `item` is not a struct. A generic struct's type parameters
    /// are replaced by `built`'s type arguments, so `Slot(1.0, 2.0)` for
    /// `class Slot[T]` with the field `a: T | None` converts the `1.0` into the `f64 | None` it
    /// is stored as (roadmap 1.9.47).
    pub(crate) fn field_types(&self, item: Item<'db>, built: Type<'db>) -> Vec<Type<'db>> {
        self.types_of_fields(item, built, false)
    }

    /// The types [`Builder::field_types`] gives, each quantity with its unit, which the text of a
    /// struct writes (roadmap 3.35.4).
    pub(crate) fn field_types_with_units(
        &self,
        item: Item<'db>,
        built: Type<'db>,
    ) -> Vec<Type<'db>> {
        self.types_of_fields(item, built, true)
    }

    /// The types of the fields of the struct `item`, as [`Builder::field_types`] says, with the
    /// units of quantities when `units` is set.
    fn types_of_fields(&self, item: Item<'db>, built: Type<'db>, units: bool) -> Vec<Type<'db>> {
        let Declaration::Struct { fields, .. } = &self.db.declaration(item).declaration else {
            return Vec::new();
        };
        let arguments = match built.kind(self.db) {
            TypeKind::Struct(nominal) => nominal.arguments.clone(),
            _ => Vec::new(),
        };
        let file = item.file(self.db);
        let tree = self.db.parse(file).tree();
        let parameters: Vec<Type<'db>> = tree
            .children_with(tree.root(), Role::Body)
            .find(|&statement| {
                tree.kind(statement) == SyntaxKind::ClassDefinition
                    && tree.child(statement, Role::Name) == Some(item.name(self.db))
            })
            .and_then(|class| tree.child(class, Role::TypeParameters))
            .into_iter()
            .flat_map(|list| tree.children_with(list, Role::Item))
            .filter_map(|parameter| tree.child(parameter, Role::Name))
            .map(|name| Type::new(self.db, TypeKind::Parameter { file, name }))
            .collect();
        fields
            .iter()
            .map(|field| substituted(self.db, field.ty, (&parameters, &arguments), units))
            .collect()
    }

    /// `ty` with each of `parameters` replaced by the type at the same position in
    /// `arguments`: `T | None` becomes `int | None` when `T` is `int`.
    ///
    /// A union is returned as it is: version 0 has no generic unions (decision 0032), so a
    /// union never mentions a type parameter. A `T | None` is an optional, not a union.
    ///
    /// Cost: one visit of `ty`'s nodes; a type that mentions no parameter is rebuilt into the
    /// same interned type.
    pub(crate) fn instantiate(
        &self,
        ty: Type<'db>,
        parameters: &[Type<'db>],
        arguments: &[Type<'db>],
    ) -> Type<'db> {
        replaced(self.db, ty, parameters, arguments)
    }
}

/// The type parameters in scope in `item`, a function or method whose signature is `signature`,
/// as types: its class's first, then its own.
pub(crate) fn parameters_in_scope<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
    signature: &Signature<'db>,
) -> Vec<Type<'db>> {
    let file = item.file(db);
    let tree = db.parse(file).tree();
    let class = crate::definition(tree, item.name(db)).and_then(|(_, class)| class);
    class
        .and_then(|class| tree.child(class, Role::TypeParameters))
        .into_iter()
        .flat_map(|parameters| tree.children_with(parameters, Role::Item))
        .filter_map(|parameter| tree.child(parameter, Role::Name))
        .map(|name| Type::new(db, TypeKind::Parameter { file, name }))
        .chain(signature.type_parameters.iter().copied())
        .collect()
}

/// `ty` with each of `parameters` replaced, as [`Builder::instantiate`] says.
pub(crate) fn replaced<'db>(
    db: &'db dyn TypeDb,
    ty: Type<'db>,
    parameters: &[Type<'db>],
    arguments: &[Type<'db>],
) -> Type<'db> {
    substituted(db, ty, (parameters, arguments), false)
}

/// `unit` with each unit parameter among `parameters` replaced by the unit `arguments` give for it
/// (decision 0124), so that a field `x: Quantity[V, U]` prints the unit it has. The checker has
/// refused a unit that leaves the range units are kept in.
fn given_unit<'db>(
    db: &'db dyn TypeDb,
    unit: &Unit,
    parameters: &[Type<'db>],
    arguments: &[Type<'db>],
) -> Unit {
    let given = |open: &OpenUnit| {
        let place = parameters.iter().position(|parameter| {
            matches!(parameter.kind(db), TypeKind::Parameter { file, name }
                if (*file, *name) == (open.file(), open.name()))
        })?;
        match arguments.get(place)?.kind(db) {
            TypeKind::Unit(unit) => Some(unit.clone()),
            _ => None,
        }
    };
    unit.with_open(given).unwrap_or_else(|| unit.clone())
}

/// `ty` with each of `parameters` replaced by its one of `arguments`. A quantity keeps its unit
/// when `units` is set, as the text of a struct needs, and otherwise is its number.
fn substituted<'db>(
    db: &'db dyn TypeDb,
    ty: Type<'db>,
    (parameters, arguments): (&[Type<'db>], &[Type<'db>]),
    units: bool,
) -> Type<'db> {
    if let Some(position) = parameters.iter().position(|&parameter| parameter == ty) {
        return arguments.get(position).copied().unwrap_or(ty);
    }
    let map = |ty: Type<'db>| substituted(db, ty, (parameters, arguments), units);
    let list = |types: &[Type<'db>]| types.iter().map(|&ty| map(ty)).collect::<Vec<_>>();
    let kind = match ty.kind(db) {
        TypeKind::Primitive(_)
        | TypeKind::Str
        | TypeKind::TextArray
        | TypeKind::OptionalArray(_)
        | TypeKind::None
        | TypeKind::Parameter { .. }
        | TypeKind::Union(_)
        | TypeKind::Function { .. }
        | TypeKind::Standard(_)
        | TypeKind::Unknown => return ty,
        TypeKind::Quantity { value, unit } if units => TypeKind::Quantity {
            value: map(*value),
            unit: given_unit(db, unit, parameters, arguments),
        },
        TypeKind::Unit(unit) if units => {
            TypeKind::Unit(given_unit(db, unit, parameters, arguments))
        }
        // A declared type, such as a field's, still names its unit; lowering stores the
        // number (decision 0078).
        TypeKind::Quantity { value, .. } => return map(*value),
        TypeKind::Unit(_) => return erase(db, ty),
        // A bound `*Ts` becomes its types in place (the 0026 amendment).
        TypeKind::Tuple(items) => TypeKind::Tuple(types::spliced(db, list(items))),
        TypeKind::Unpacked(pack) => TypeKind::Unpacked(map(*pack)),
        TypeKind::List(item) => TypeKind::List(map(*item)),
        TypeKind::Dict { key, value } => TypeKind::Dict {
            key: map(*key),
            value: map(*value),
        },
        // `T | None` with a `T` that admits `None` is `T`: a union's repeats do not matter.
        TypeKind::Optional(value) => return types::optional(db, map(*value)),
        TypeKind::Array { element, rank } => TypeKind::Array {
            element: map(*element),
            rank: *rank,
        },
        TypeKind::DeviceArray { element, rank } => TypeKind::DeviceArray {
            element: map(*element),
            rank: *rank,
        },
        TypeKind::Fixed { element, shape } => TypeKind::Fixed {
            element: map(*element),
            shape: shape.clone(),
        },
        // A schema struct can be generic, so its columns and row type are mapped too.
        TypeKind::DataFrame { columns, row } => TypeKind::DataFrame {
            columns: columns.iter().map(|column| column.map(map)).collect(),
            row: row.map(map),
        },
        TypeKind::Struct(nominal) => TypeKind::Struct(types::Nominal {
            arguments: list(&nominal.arguments),
            ..nominal.clone()
        }),
        TypeKind::Enum(nominal) => TypeKind::Enum(types::Nominal {
            arguments: list(&nominal.arguments),
            ..nominal.clone()
        }),
        TypeKind::Callable {
            parameters: callable,
            modes,
            returns,
        } => {
            let (parameters, modes) = types::spliced_callable(db, list(callable), modes.clone());
            TypeKind::Callable {
                parameters,
                modes,
                returns: map(*returns),
            }
        }
        TypeKind::Fallible { value, errors } => TypeKind::Fallible {
            value: map(*value),
            errors: list(errors),
        },
    };
    Type::new(db, kind)
}
