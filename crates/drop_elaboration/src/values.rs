//! What the values of a body are: the types of its places, the parts of its structs and tuples,
//! and what a drop of a value may do.

use mir::{LocalDeclaration, Place, Projection};
use types::{Declared, Nominal, Type, TypeKind};

/// The types of one body, and what each struct declares.
pub(crate) struct Values<'a, 'db> {
    /// The database types are read from.
    pub(crate) db: &'db dyn salsa::Database,
    /// The body's locals, for the type of each place.
    pub(crate) locals: &'a [LocalDeclaration<'db>],
    /// What each struct declares.
    pub(crate) declared: &'a dyn Fn(&Nominal<'db>) -> Declared<'db>,
    /// Whether a struct's class has `__del__`.
    pub(crate) destructor: &'a dyn Fn(&Nominal<'db>) -> bool,
}

/// What to look for in a value.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Search {
    /// Something a drop must do: memory to free, a file to close, a `__del__` to run.
    Owned,
    /// A part whose drop may panic: a file to close, a `__del__` to run.
    Panicking,
}

impl<'db> Values<'_, 'db> {
    /// Whether the value at `place` is a struct whose class has `__del__`.
    pub(crate) fn destroys(&self, place: &Place) -> bool {
        self.place_type(place)
            .is_some_and(|ty| match ty.kind(self.db) {
                TypeKind::Struct(nominal) => (self.destructor)(nominal),
                _ => false,
            })
    }

    /// The type of the value at `place`, a local and field steps, or `None` past any other step.
    pub(crate) fn place_type(&self, place: &Place) -> Option<Type<'db>> {
        let mut ty = self.locals.get(place.local.index())?.ty;
        for projection in &place.projections {
            let Projection::Field(position) = projection else {
                return None;
            };
            ty = *self.parts(ty)?.get(*position as usize)?;
        }
        Some(ty)
    }

    /// The field types of a struct, or the item types of a tuple.
    pub(crate) fn parts(&self, ty: Type<'db>) -> Option<Vec<Type<'db>>> {
        match ty.kind(self.db) {
            TypeKind::Tuple(items) => Some(items.clone()),
            TypeKind::Struct(nominal) => match (self.declared)(nominal) {
                Declared::Struct(fields) => Some(fields),
                Declared::Enum { .. } => None,
            },
            _ => None,
        }
    }

    /// Whether a value of type `ty` owns memory a drop must free, or a file a drop must close,
    /// or is a struct whose class has `__del__`, which its drop runs.
    pub(crate) fn owns_memory(&self, ty: Type<'db>) -> bool {
        self.holds(ty, Search::Owned, &mut Vec::new())
    }

    /// Whether dropping a value of type `ty` may panic, and so name the drop's line in a
    /// backtrace: it closes a file, whose last write may fail, or runs a class's `__del__`.
    pub(crate) fn can_panic(&self, ty: Type<'db>) -> bool {
        self.holds(ty, Search::Panicking, &mut Vec::new())
    }

    /// Whether a value of type `ty`, or a part of it, is what `search` looks for. `open` holds
    /// the structs being looked into, so a struct that contains itself ends the search.
    fn holds(&self, ty: Type<'db>, search: Search, open: &mut Vec<Type<'db>>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Primitive(_)
            | TypeKind::None
            | TypeKind::Enum(_)
            | TypeKind::Fixed { .. }
            | TypeKind::Callable { .. }
            | TypeKind::Unit(_)
            | TypeKind::Function { .. } => false,
            // A `File` holds an open file a drop closes; a `Philox` is only numbers.
            TypeKind::Standard(standard) => standard.owns_resources(),
            TypeKind::Parameter { .. } | TypeKind::Unpacked(_) | TypeKind::Unknown => true,
            TypeKind::Str
            | TypeKind::TextArray
            | TypeKind::OptionalArray(_)
            | TypeKind::DeviceArray { .. }
            | TypeKind::DataFrame { .. } => search == Search::Owned,
            TypeKind::List(element) | TypeKind::Array { element, .. } => {
                search == Search::Owned || self.holds(*element, search, open)
            }
            TypeKind::Dict { key, value } => {
                search == Search::Owned
                    || self.holds(*key, search, open)
                    || self.holds(*value, search, open)
            }
            // A `T | None` whose `T` holds itself is a box on the heap (decision 0076).
            TypeKind::Optional(value)
                if search == Search::Owned
                    && types::holds_itself(self.db, *value, self.declared) =>
            {
                true
            }
            // Lowering erases a quantity to its number; one that is left owns what that owns.
            TypeKind::Optional(value) | TypeKind::Quantity { value, .. } => {
                self.holds(*value, search, open)
            }
            TypeKind::Tuple(items) | TypeKind::Union(items) => {
                items.iter().any(|&item| self.holds(item, search, open))
            }
            TypeKind::Fallible { value, errors } => {
                self.holds(*value, search, open)
                    || errors.iter().any(|&error| self.holds(error, search, open))
            }
            TypeKind::Struct(nominal) if (self.destructor)(nominal) => true,
            TypeKind::Struct(_) => {
                if open.contains(&ty) {
                    return false;
                }
                open.push(ty);
                let found = self.parts(ty).is_some_and(|fields| {
                    fields.iter().any(|&field| self.holds(field, search, open))
                });
                open.pop();
                found
            }
        }
    }
}
