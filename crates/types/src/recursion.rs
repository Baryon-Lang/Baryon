//! Structs that hold themselves (decision 0076): a tree whose node keeps a `list` of nodes, or a
//! linked list whose node keeps the next one as `Node | None`.
//!
//! A struct may hold itself through a `list`, a `dict` or a `T | None`, never by value: a struct
//! that contains itself directly would be infinitely large. A `list` and a `dict` already keep
//! their elements on the heap, so they need nothing more. A `T | None` keeps its `T` inline, so
//! when `T` is a struct that holds itself, its `T` goes on the heap instead and the optional is
//! one pointer, null for `None` (the [`layout`](crate::layout()) module). [`holds_itself`] is the
//! one test every stage asks, so the layout, the type checker and the backends agree on which
//! optionals are pointers.

use crate::{Declared, Nominal, Type, TypeKind};

/// Whether `ty` is a struct that holds itself: a struct one of whose fields, followed through
/// any number of fields, elements, keys, values and members, is the struct again. `declared`
/// says what each class declares, as for [`layout()`](crate::layout()).
///
/// ```
/// # use types::{Declared, Nominal, Type, TypeKind};
/// # fn check<'db>(db: &'db dyn salsa::Database, node: Type<'db>) {
/// // `class Node(Struct): kids: list[Node]`
/// let kids = Type::new(db, TypeKind::List(node));
/// let declared = |_: &Nominal<'db>| Declared::Struct(vec![kids]);
/// assert!(types::holds_itself(db, node, &declared));
/// # }
/// ```
///
/// Cost: one visit per distinct type reachable from `ty`, and one call of `declared` per struct
/// among them; nothing is cached.
pub fn holds_itself<'db>(
    db: &'db dyn salsa::Database,
    ty: Type<'db>,
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
) -> bool {
    if !matches!(ty.kind(db), TypeKind::Struct(_)) {
        return false;
    }
    let mut seen = Vec::new();
    let mut pending = parts(db, ty, declared);
    while let Some(part) = pending.pop() {
        if part == ty {
            return true;
        }
        if !seen.contains(&part) {
            seen.push(part);
            pending.extend(parts(db, part, declared));
        }
    }
    false
}

/// The types a value of `ty` holds one step down: a struct's fields, a container's elements,
/// keys and values, a union's members, an optional's value, a `Raises`' value and errors.
fn parts<'db>(
    db: &'db dyn salsa::Database,
    ty: Type<'db>,
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
) -> Vec<Type<'db>> {
    match ty.kind(db) {
        TypeKind::Struct(nominal) => match declared(nominal) {
            Declared::Struct(fields) => fields,
            Declared::Enum { .. } => Vec::new(),
        },
        TypeKind::Tuple(items) | TypeKind::Union(items) => items.clone(),
        TypeKind::List(element)
        | TypeKind::Optional(element)
        | TypeKind::OptionalArray(element)
        | TypeKind::Array { element, .. }
        | TypeKind::DeviceArray { element, .. }
        | TypeKind::Fixed { element, .. } => vec![*element],
        TypeKind::Dict { key, value } => vec![*key, *value],
        TypeKind::Fallible { value, errors } => {
            let mut parts = vec![*value];
            parts.extend_from_slice(errors);
            parts
        }
        _ => Vec::new(),
    }
}
