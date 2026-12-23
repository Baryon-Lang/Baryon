//! What a `set[T]` is made of (roadmap 1.7.97).

use crate::{Type, TypeKind};

impl<'db> Type<'db> {
    /// The type `set[T]` whose elements are of type `item`: a `dict` whose keys are the elements
    /// and whose values are all `None`, which take no memory.
    ///
    /// A set is that `dict` in every stage, so what moves, copies, drops, prints or steps through
    /// a `dict` does the same for a set, with the same hash table underneath. Only the checker,
    /// which gives a set its own methods and operators, and what shows a type tell them apart. A
    /// program cannot write `dict[T, None]` for it.
    ///
    /// # Example
    ///
    /// ```
    /// use types::{Type, TypeKind};
    ///
    /// let database = salsa::DatabaseImpl::default();
    /// let text = Type::new(&database, TypeKind::Str);
    /// let names = Type::set(&database, text);
    ///
    /// assert_eq!(names.set_item(&database), Some(text));
    /// assert_eq!(names.display(&database).to_string(), "set[str]");
    /// assert_eq!(text.set_item(&database), None);
    /// ```
    #[must_use]
    pub fn set(db: &'db dyn salsa::Database, item: Type<'db>) -> Self {
        let value = Type::new(db, TypeKind::None);
        Type::new(db, TypeKind::Dict { key: item, value })
    }

    /// The type of the elements when this type is a [`set`](Self::set), and `None` for any other
    /// type, a `dict` with values included.
    #[must_use]
    pub fn set_item(self, db: &'db dyn salsa::Database) -> Option<Type<'db>> {
        match self.kind(db) {
            TypeKind::Dict { key, value } if matches!(value.kind(db), TypeKind::None) => Some(*key),
            _ => None,
        }
    }
}
