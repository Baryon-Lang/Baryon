//! What `.copy()` of a value does, and which values have no copy (roadmap 1.9.428).
//!
//! `.copy()` makes a new value that owns memory of its own: of a list, a `dict` or a struct, one
//! that holds a copy of each element, key, value or field. A struct whose class defines `copy`
//! is copied by that method, wherever it is held. Four things have no copy, and neither has a
//! value that holds one of them:
//!
//! - a file, and what else of the standard library [owns something](NoCopy::Held) that only one
//!   value may own: a random generator, whose copy would repeat its numbers, and an open HDF5
//!   file;
//! - an array on a device, whose own `copy` can fail;
//! - a struct whose class has `__del__` and no `copy`. `__del__` would run once for each copy,
//!   and only the class's author can say what the second run should do;
//! - a struct held in another one whose `copy` has another shape than `def copy(self) -> Name`.

use crate::{copy_method, copy_shaped, destructors, embed, forms};
use database::Package;
use std::collections::HashSet;
use types::{Item, Nominal, Type, TypeDb, TypeKind};

/// Why a value has no copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoCopy<'db> {
    /// It is or holds a value of this type, which only one value may own.
    Held(Type<'db>),
    /// It is or holds this struct, whose class has `__del__` and no `copy`.
    Destroyed(Type<'db>),
    /// It is or holds this struct, whose own `copy` has another shape.
    Misshapen(Type<'db>),
}

impl<'db> NoCopy<'db> {
    /// What to say of a value with no copy: the reason, and what to do about it.
    pub(crate) fn note(self, db: &'db dyn TypeDb) -> String {
        match self {
            Self::Held(ty) => format!(
                "a `{}` cannot be copied, so neither can a value that holds one; keep it in one \
                 place, or build the second value yourself",
                ty.display(db)
            ),
            Self::Destroyed(ty) => format!(
                "`{0}` has a `__del__`, which would run once for each copy; give `{0}` a method \
                 `def copy(self) -> {0}` that says what a copy is",
                ty.display(db)
            ),
            Self::Misshapen(ty) => format!(
                "a copy of a value with `{0}` in it calls `{0}.copy`, which must borrow `self` \
                 and return the struct, with no error: `def copy(self) -> {0}`",
                ty.display(db)
            ),
        }
    }
}

/// Why a value of `ty`, a type of `package`, has no copy, or `None` when it has one. A type
/// parameter counts as having one: each instance settles it.
///
/// Cost: one visit of each type `ty` holds.
pub(crate) fn no_copy<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    ty: Type<'db>,
) -> Option<NoCopy<'db>> {
    let mut visited = HashSet::new();
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        if forms::is_copy(db, ty) || !visited.insert(ty) {
            continue;
        }
        match ty.kind(db) {
            TypeKind::Standard(_) | TypeKind::DeviceArray { .. } => return Some(NoCopy::Held(ty)),
            TypeKind::List(element) | TypeKind::Optional(element) => pending.push(*element),
            TypeKind::Dict { key, value } => pending.extend([*value, *key]),
            TypeKind::Tuple(members) | TypeKind::Union(members) => {
                pending.extend(members.iter().rev());
            }
            TypeKind::Struct(nominal) => {
                if let Some(embed::Own::Method {
                    item, parameters, ..
                }) = embed::own(db, package, nominal, "copy")
                {
                    if copy_shaped(db, item, (nominal, &parameters)) {
                        continue;
                    }
                    return Some(NoCopy::Misshapen(ty));
                }
                if destructors::own_destructor(db, package, nominal).is_some() {
                    return Some(NoCopy::Destroyed(ty));
                }
                if let types::Declared::Struct(fields) = crate::declared(db, package, nominal) {
                    pending.extend(fields.into_iter().rev());
                }
            }
            _ => {}
        }
    }
    None
}

/// The struct's own `copy` method that a copy of a value holding a `nominal`, a struct of
/// `package`, calls for it, with the type arguments the method is compiled at (roadmap 1.9.428).
/// `None` when the struct is copied field by field, as one whose class defines no `copy` is, or
/// as it is, as a copy type. The application passes it, closed over its database and package,
/// to the backend and to the collection of the functions a program needs.
///
/// Cost: one lookup of `copy` among the struct's own fields and methods.
#[must_use]
pub fn copier<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    nominal: &Nominal<'db>,
) -> Option<(Item<'db>, Vec<Type<'db>>)> {
    let ty = Type::new(db, TypeKind::Struct(nominal.clone()));
    copy_method(db, package, ty).filter(|_| !forms::is_copy(db, ty))
}
