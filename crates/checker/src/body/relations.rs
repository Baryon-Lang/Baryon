//! Relations between types: when a value of one type may stand where another is expected, and
//! substituting a generic class's type arguments into its fields and methods.

use crate::open_units;
use database::File;
use syntax::NodeId;
use types::{Nominal, Parameter, Signature, Type, TypeDb, TypeKind};

mod shorter_callables;

pub(crate) use shorter_callables::{defaulted, shown};

/// Whether a value of type `found` may stand where `expected` is needed.
///
/// Equal types match. A type that contains an unknown type, from an error already reported,
/// matches anything, so one mistake gives one message. A type parameter is rigid: inside a
/// generic body, `T` matches only `T`. `None` and a `T` match `T | None`; a `T | None` does not
/// match `T` until a `None` check narrows it (the `flow` module). A function's own type matches
/// a `Callable` with its signature (decision 0026). A member of a union, such as a `Dirichlet`,
/// matches the union, `Periodic | Dirichlet`; the reverse needs a `match` (decision 0032).
pub(crate) fn compatible<'db>(db: &'db dyn TypeDb, expected: Type<'db>, found: Type<'db>) -> bool {
    let unknown = |ty: Type<'db>| matches!(ty.kind(db), TypeKind::Unknown);
    if expected == found || contains(db, expected, &unknown) || contains(db, found, &unknown) {
        return true;
    }
    match (expected.kind(db), found.kind(db)) {
        (TypeKind::Optional(_), TypeKind::None) => true,
        (TypeKind::Optional(value), _) => compatible(db, *value, found),
        // A member of a union stands where the union is expected (decision 0032), and so does
        // the union of its other members when the last is `None`: those keep their tags, and
        // the tag keeps its width (roadmap 1.9.316). Any other narrower union does not yet:
        // its tags differ, and lowering does not renumber them.
        (TypeKind::Union(members), TypeKind::Union(others)) => {
            members.split_last().is_some_and(|(last, rest)| {
                matches!(last.kind(db), TypeKind::None)
                    && rest == others.as_slice()
                    && members.len() <= 256
            })
        }
        (TypeKind::Union(members), _) => members.contains(&found),
        (TypeKind::Callable { .. }, TypeKind::Function { .. }) => {
            compatible(db, expected, shown(db, expected, found))
        }
        // A function that takes a `Callable` may be given one function there: `res`, which
        // takes `tie: Callable[[f64], f64]`, stands where a call passes it `sq` (decision 0095).
        (
            TypeKind::Callable {
                parameters,
                modes,
                returns,
            },
            TypeKind::Callable {
                parameters: taken,
                modes: taken_modes,
                returns: taken_returns,
            },
        ) if modes == taken_modes
            && returns == taken_returns
            && parameters.len() == taken.len() =>
        {
            parameters.iter().zip(taken).all(|(&given, &taken)| {
                given == taken
                    || (matches!(given.kind(db), TypeKind::Function { .. })
                        && matches!(taken.kind(db), TypeKind::Callable { .. })
                        && compatible(db, taken, given))
            })
        }
        // Frames with the same columns are one table, whatever names their rows (decision
        // 0045), on their own or inside another type, such as `list[DataFrame[Trade]]`.
        _ => same_table(db, expected, found),
    }
}

/// Whether `found` is `bound` with functions named where `bound` has only their signatures:
/// equal, except that one or more `Callable` items of `bound`, itself or inside a tuple, are
/// functions of that signature in `found`. A type parameter bound from a `Callable`'s
/// parameters, `*Ts` in `Callable[[f64, *Ts], f64]`, is bound again to the tuple of arguments
/// that names them, `tuple[f64, sq]`, so the call compiles once per function it passes
/// (decision 0095).
pub(crate) fn names_functions<'db>(
    db: &'db dyn TypeDb,
    bound: Type<'db>,
    found: Type<'db>,
) -> bool {
    match (bound.kind(db), found.kind(db)) {
        (TypeKind::Callable { .. }, TypeKind::Function { .. }) => compatible(db, bound, found),
        (TypeKind::Tuple(bound_items), TypeKind::Tuple(found_items)) => {
            bound != found
                && bound_items.len() == found_items.len()
                && bound_items
                    .iter()
                    .zip(found_items)
                    .all(|(&b, &f)| b == f || names_functions(db, b, f))
        }
        _ => false,
    }
}

/// Whether `expected` and `found` both hold frames and differ only in what names the rows of
/// those frames, `DataFrame[Trade]` and `DataFrame[Fill]` of the same columns: one layout, so
/// a value of one may stand for, and be changed as, the other (decision 0045). A frame and an
/// optional frame are not one layout (roadmap 1.9.1093).
pub(crate) fn same_table<'db>(db: &'db dyn TypeDb, expected: Type<'db>, found: Type<'db>) -> bool {
    holds_frame(db, expected)
        && holds_frame(db, found)
        && unnamed_rows(db, expected) == unnamed_rows(db, found)
}

/// Whether `ty` contains an unknown type or a type parameter anywhere: a type whose operations
/// the checker cannot judge on its own.
pub(crate) fn is_open<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    contains(db, ty, &|ty| {
        matches!(ty.kind(db), TypeKind::Unknown | TypeKind::Parameter { .. })
    })
}

/// Whether `ty` contains an unknown type anywhere, from an error already reported.
pub(crate) fn is_unknown<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    contains(db, ty, &|ty| matches!(ty.kind(db), TypeKind::Unknown))
}

/// Whether `ty` is or contains a `DataFrame` type, as `list[DataFrame[Trade]]` does.
pub(crate) fn holds_frame<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    contains(db, ty, &|ty| {
        matches!(ty.kind(db), TypeKind::DataFrame { .. })
    })
}

/// Whether `ty` is or contains a function, a module-level function's own type or a `Callable`.
pub(crate) fn holds_function<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    contains(db, ty, &|ty| {
        matches!(
            ty.kind(db),
            TypeKind::Function { .. } | TypeKind::Callable { .. }
        )
    })
}

/// Whether `ty` is or contains a text array, `Array[str, 1]`.
pub(crate) fn holds_text_array<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    contains(db, ty, &|ty| matches!(ty.kind(db), TypeKind::TextArray))
}

/// Whether `ty` is or contains an array in a GPU's memory, a `DeviceArray`.
pub(crate) fn holds_device_array<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    contains(db, ty, &|ty| {
        matches!(ty.kind(db), TypeKind::DeviceArray { .. })
    })
}

/// Whether `ty` is or contains an array with missing values, `Array[T | None, 1]`.
pub(crate) fn holds_optional_array<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    contains(db, ty, &|ty| {
        matches!(ty.kind(db), TypeKind::OptionalArray(_))
    })
}

/// `ty` with every frame type in it replaced by the frame of the same columns whose rows no
/// struct names, so two types that differ only in what names the rows of their frames become
/// equal.
fn unnamed_rows<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> Type<'db> {
    if !holds_frame(db, ty) {
        return ty;
    }
    let map = |ty: Type<'db>| unnamed_rows(db, ty);
    let all = |types: &[Type<'db>]| types.iter().map(|&ty| map(ty)).collect::<Vec<_>>();
    let kind = match ty.kind(db) {
        TypeKind::DataFrame { columns, .. } => TypeKind::DataFrame {
            columns: columns.clone(),
            row: None,
        },
        TypeKind::Tuple(items) => TypeKind::Tuple(all(items)),
        TypeKind::List(item) => TypeKind::List(map(*item)),
        TypeKind::Optional(value) => TypeKind::Optional(map(*value)),
        TypeKind::Dict { key, value } => TypeKind::Dict {
            key: *key,
            value: map(*value),
        },
        TypeKind::Struct(nominal) => TypeKind::Struct(Nominal {
            arguments: all(&nominal.arguments),
            ..nominal.clone()
        }),
        TypeKind::Callable {
            parameters,
            modes,
            returns,
        } => TypeKind::Callable {
            parameters: all(parameters),
            modes: modes.clone(),
            returns: map(*returns),
        },
        TypeKind::Fallible { value, errors } => TypeKind::Fallible {
            value: map(*value),
            errors: errors.clone(),
        },
        _ => return ty,
    };
    Type::new(db, kind)
}

/// Whether `ty` contains `parameter` anywhere, so `list[T]` mentions `T`.
pub(crate) fn mentions<'db>(db: &'db dyn TypeDb, ty: Type<'db>, parameter: Type<'db>) -> bool {
    contains(db, ty, &|ty| ty == parameter)
}

/// Whether `ty` or any type inside it passes `test`.
pub(crate) fn contains<'db>(
    db: &'db dyn TypeDb,
    ty: Type<'db>,
    test: &dyn Fn(Type<'db>) -> bool,
) -> bool {
    if test(ty) {
        return true;
    }
    let all = |types: &[Type<'db>]| types.iter().any(|&ty| contains(db, ty, test));
    match ty.kind(db) {
        TypeKind::Unknown
        | TypeKind::Parameter { .. }
        | TypeKind::Primitive(_)
        | TypeKind::Str
        | TypeKind::TextArray
        | TypeKind::OptionalArray(_)
        | TypeKind::None
        | TypeKind::Function { .. }
        | TypeKind::Standard(_) => false,
        TypeKind::Unit(unit) => open_units::open_in(db, unit).any(test),
        TypeKind::Quantity { value, unit } => {
            contains(db, *value, test) || open_units::open_in(db, unit).any(test)
        }
        TypeKind::Tuple(items) | TypeKind::Union(items) => all(items),
        TypeKind::List(item) | TypeKind::Optional(item) | TypeKind::Unpacked(item) => {
            contains(db, *item, test)
        }
        TypeKind::Dict { key, value } => contains(db, *key, test) || contains(db, *value, test),
        TypeKind::Array { element, .. }
        | TypeKind::DeviceArray { element, .. }
        | TypeKind::Fixed { element, .. } => contains(db, *element, test),
        TypeKind::DataFrame { columns, row } => {
            columns
                .iter()
                .any(|column| contains(db, column.element, test))
                || row.is_some_and(|row| contains(db, row, test))
        }
        TypeKind::Struct(nominal) | TypeKind::Enum(nominal) => all(&nominal.arguments),
        TypeKind::Callable {
            parameters,
            returns,
            ..
        } => all(parameters) || contains(db, *returns, test),
        TypeKind::Fallible { value, errors } => contains(db, *value, test) || all(errors),
    }
}

/// `ty` with each type parameter in `parameters`, declared in `file`, replaced by the matching
/// type in `arguments`: a field `first: T` of `Pair[f64]` has the type `f64`.
pub(crate) fn substitute<'db>(
    db: &'db dyn TypeDb,
    ty: Type<'db>,
    file: File,
    parameters: &[NodeId],
    arguments: &[Type<'db>],
) -> Type<'db> {
    if parameters.is_empty() {
        return ty;
    }
    let map = |ty: Type<'db>| substitute(db, ty, file, parameters, arguments);
    let all = |types: &[Type<'db>]| types.iter().map(|&ty| map(ty)).collect::<Vec<_>>();
    let kind = match ty.kind(db) {
        TypeKind::Parameter {
            file: declared,
            name,
        } if *declared == file => {
            return parameters
                .iter()
                .position(|parameter| parameter == name)
                .and_then(|index| arguments.get(index).copied())
                .unwrap_or(ty);
        }
        TypeKind::Primitive(_)
        | TypeKind::Str
        | TypeKind::TextArray
        | TypeKind::OptionalArray(_)
        | TypeKind::None
        | TypeKind::Parameter { .. }
        | TypeKind::Function { .. }
        | TypeKind::Standard(_)
        | TypeKind::Unknown => return ty,
        TypeKind::Unit(unit) => {
            return match open_units::substituted(db, unit, file, parameters, arguments) {
                Some(unit) => open_units::as_argument(db, unit),
                None => Type::new(db, TypeKind::Unknown),
            };
        }
        TypeKind::Quantity { value, unit } => {
            match open_units::substituted(db, unit, file, parameters, arguments) {
                Some(unit) => TypeKind::Quantity {
                    value: map(*value),
                    unit,
                },
                None => TypeKind::Unknown,
            }
        }
        // A bound `*Ts` becomes its types in place (the 0026 amendment).
        TypeKind::Tuple(items) => TypeKind::Tuple(types::spliced(db, all(items))),
        TypeKind::Unpacked(pack) => TypeKind::Unpacked(map(*pack)),
        TypeKind::List(item) => TypeKind::List(map(*item)),
        TypeKind::Dict { key, value } => TypeKind::Dict {
            key: map(*key),
            value: map(*value),
        },
        // `T | None` with a `T` that admits `None` is `T`, as a union's repeats do not matter.
        TypeKind::Optional(value) => return types::optional(db, map(*value)),
        // Rebuilt through `types::union`, since two members may become one type.
        TypeKind::Union(members) => return types::union(db, all(members)),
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
        TypeKind::DataFrame { columns, row } => TypeKind::DataFrame {
            columns: columns.iter().map(|column| column.map(map)).collect(),
            row: row.map(map),
        },
        TypeKind::Struct(nominal) => TypeKind::Struct(Nominal {
            arguments: all(&nominal.arguments),
            ..nominal.clone()
        }),
        TypeKind::Enum(nominal) => TypeKind::Enum(Nominal {
            arguments: all(&nominal.arguments),
            ..nominal.clone()
        }),
        TypeKind::Callable {
            parameters: callable,
            modes,
            returns,
        } => {
            let (parameters, modes) = types::spliced_callable(db, all(callable), modes.clone());
            TypeKind::Callable {
                parameters,
                modes,
                returns: map(*returns),
            }
        }
        TypeKind::Fallible { value, errors } => TypeKind::Fallible {
            value: map(*value),
            errors: all(errors),
        },
    };
    Type::new(db, kind)
}

/// `signature` with [`substitute`] applied to each parameter's type and the return type: a
/// method of `Pair[T]` called on a `Pair[f64]`, or a trait's method with `Self` replaced by the
/// type that implements it.
pub(crate) fn substitute_signature<'db>(
    db: &'db dyn TypeDb,
    signature: &Signature<'db>,
    file: File,
    parameters: &[NodeId],
    arguments: &[Type<'db>],
) -> Signature<'db> {
    let map = |ty| substitute(db, ty, file, parameters, arguments);
    Signature {
        type_parameters: signature.type_parameters.clone(),
        parameters: signature
            .parameters
            .iter()
            .map(|parameter| Parameter {
                ty: map(parameter.ty),
                ..parameter.clone()
            })
            .collect(),
        returns: map(signature.returns),
        borrows: signature.borrows,
    }
}
