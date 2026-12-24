//! What a `dict` key and a `set` element may be: a value that compares exactly (decision 0035).

use crate::traits::{Trait, standard_bound};
use types::{Primitive, Type, TypeDb, TypeKind};

/// What the values a hash table finds are part of, for the words of an error.
#[derive(Clone, Copy)]
pub(crate) enum Holder {
    /// The keys of a `dict`.
    Dict,
    /// The elements of a `set`.
    Set,
}

/// Why `ty` cannot be a key of a `dict` or an element of a `set`, as `holder` says, as a message,
/// a label and a hint, or `None` when it can: integers, `bool`, `str`, enums and tuples of them
/// compare exactly (decision 0035). A type parameter bounded by `Hashable` is one of them at each
/// call, so it is a key; sets do not take one yet. An unknown type had its error already.
pub(crate) fn key_error<'db>(
    db: &'db dyn TypeDb,
    ty: Type<'db>,
    holder: Holder,
) -> Option<(String, &'static str, String)> {
    let (role, float, record, other, one) = match holder {
        Holder::Dict => (
            "a dict key",
            "a float key",
            "a struct key",
            "not a key type",
            "key",
        ),
        Holder::Set => (
            "an element of a set",
            "a float element",
            "a struct element",
            "not an element type",
            "element",
        ),
    };
    let (label, hint) = match ty.kind(db) {
        TypeKind::Primitive(Primitive::Integer(_) | Primitive::Bool)
        | TypeKind::Str
        | TypeKind::Enum(_)
        | TypeKind::Unknown => return None,
        &TypeKind::Parameter { file, name }
            if matches!(holder, Holder::Dict)
                && standard_bound(db, file, name) == Some(Trait::Hashable) =>
        {
            return None;
        }
        TypeKind::Parameter { .. } if matches!(holder, Holder::Dict) => (
            other,
            format!(
                "bound it to the types a key may have: `[{}: Hashable]`",
                ty.display(db)
            ),
        ),
        TypeKind::Tuple(items) => {
            return items.iter().find_map(|&item| key_error(db, item, holder));
        }
        TypeKind::Primitive(Primitive::Float(_) | Primitive::Complex(_)) => (
            float,
            "floats are not compared exactly: `0.1 + 0.2` is not `0.3`. Bin the value to an \
             integer first, such as `int(x / width)`"
                .to_owned(),
        ),
        TypeKind::Struct(_) => (record, format!("use a tuple of its fields as the {one}")),
        _ => {
            let article = if one == "key" { "a" } else { "an" };
            let hint =
                format!("{article} {one} is an integer, `bool`, `str`, enum, or a tuple of them");
            (other, hint)
        }
    };
    let message = format!("`{}` cannot be {role}", ty.display(db));
    Some((message, label, hint))
}
