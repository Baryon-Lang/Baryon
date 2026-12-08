//! Keeping a `Callable`'s modes in step with its parameters when a `*Ts` splices.
//!
//! [`TypeKind::Callable`] holds its parameter types and their modes as two lists of one length
//! (card 99, decision 0077). Splicing a bound `*Ts` ([`spliced`](crate::spliced)) changes how
//! many parameters there are, so every stage that splices a `Callable`'s parameters calls
//! [`spliced_callable`] instead, which splices the modes along with them.

use crate::{Mode, Type, TypeKind};

/// `parameters` with each `*tuple[A, B]` replaced by `A, B`, and `modes` changed to match: the
/// mode of a spliced `*Ts` is given to each type it splices into. A `*Ts` is written bare, so
/// its mode, and theirs, is a read-only borrow.
///
/// `modes` has one entry per entry of `parameters`, and so has the second list returned.
///
/// ```
/// use types::{Float, Mode, Primitive, Type, TypeKind};
///
/// # #[salsa::db]
/// # #[derive(Clone, Default)]
/// # struct Database { storage: salsa::Storage<Self> }
/// # #[salsa::db]
/// # impl salsa::Database for Database {}
/// # #[salsa::db]
/// # impl database::Db for Database {
/// #     fn parse(&self, _: database::File) -> &database::ParsedFile { unreachable!() }
/// #     fn resolve(&self, _: database::Package, _: database::File) -> &database::Resolution {
/// #         unreachable!()
/// #     }
/// # }
/// let database = Database::default();
/// let float = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
/// let text = Type::new(&database, TypeKind::Str);
/// let bound = Type::new(&database, TypeKind::Tuple(vec![float, float]));
/// let unpacked = Type::new(&database, TypeKind::Unpacked(bound));
///
/// // `InOut[str], *tuple[f64, f64]` is `InOut[str], f64, f64`.
/// let (parameters, modes) =
///     types::spliced_callable(&database, vec![text, unpacked], vec![Mode::InOut, Mode::Borrow]);
/// assert_eq!(parameters, vec![text, float, float]);
/// assert_eq!(modes, vec![Mode::InOut, Mode::Borrow, Mode::Borrow]);
/// ```
#[must_use]
pub fn spliced_callable<'db>(
    db: &'db dyn salsa::Database,
    parameters: Vec<Type<'db>>,
    modes: Vec<Mode>,
) -> (Vec<Type<'db>>, Vec<Mode>) {
    let mut flat = Vec::with_capacity(parameters.len());
    let mut flat_modes = Vec::with_capacity(modes.len());
    for (parameter, mode) in parameters.into_iter().zip(modes) {
        let spliced = crate::spliced(db, vec![parameter]);
        flat_modes.extend(spliced.iter().map(|_| mode));
        flat.extend(spliced);
    }
    (flat, flat_modes)
}

/// Builds the `Callable` type `parameters -> returns` with every parameter a read-only borrow,
/// which is what a bare `Callable[[A, B], R]` means.
///
/// ```
/// use types::{Float, Mode, Primitive, Type, TypeKind};
///
/// # #[salsa::db]
/// # #[derive(Clone, Default)]
/// # struct Database { storage: salsa::Storage<Self> }
/// # #[salsa::db]
/// # impl salsa::Database for Database {}
/// # #[salsa::db]
/// # impl database::Db for Database {
/// #     fn parse(&self, _: database::File) -> &database::ParsedFile { unreachable!() }
/// #     fn resolve(&self, _: database::Package, _: database::File) -> &database::Resolution {
/// #         unreachable!()
/// #     }
/// # }
/// let database = Database::default();
/// let float = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
/// let callable = types::borrowing_callable(vec![float], float);
/// assert!(matches!(callable, TypeKind::Callable { ref modes, .. } if modes == &[Mode::Borrow]));
/// ```
#[must_use]
pub fn borrowing_callable<'db>(parameters: Vec<Type<'db>>, returns: Type<'db>) -> TypeKind<'db> {
    TypeKind::Callable {
        modes: vec![Mode::Borrow; parameters.len()],
        parameters,
        returns,
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::{Database, primitive};
    use crate::{Mode, Type, TypeKind};

    /// A mode shows as the wrapper a `def` writes; a bare type is a read-only borrow.
    #[test]
    fn a_callable_shows_its_modes() {
        let database = Database::default();
        let int = primitive(&database, "i64");
        let text = Type::new(&database, TypeKind::Str);
        let list = Type::new(&database, TypeKind::List(int));
        let callable = Type::new(
            &database,
            TypeKind::Callable {
                parameters: vec![list, text, int],
                modes: vec![Mode::InOut, Mode::Owned, Mode::Borrow],
                returns: int,
            },
        );
        assert_eq!(
            callable.display(&database).to_string(),
            "Callable[[InOut[list[i64]], Owned[str], i64], i64]"
        );
    }

    /// Two callables that differ only in a mode are different types.
    #[test]
    fn a_mode_is_part_of_the_type() {
        let database = Database::default();
        let text = Type::new(&database, TypeKind::Str);
        let int = primitive(&database, "i64");
        let borrowing = Type::new(&database, super::borrowing_callable(vec![text], int));
        let owning = Type::new(
            &database,
            TypeKind::Callable {
                parameters: vec![text],
                modes: vec![Mode::Owned],
                returns: int,
            },
        );
        assert_ne!(borrowing, owning);
    }

    /// A `*Ts` bound to the empty tuple takes its mode with it, and one still a parameter stays.
    #[test]
    fn splicing_keeps_modes_in_step() {
        let database = Database::default();
        let int = primitive(&database, "i64");
        let empty = Type::new(&database, TypeKind::Tuple(Vec::new()));
        let bound = Type::new(&database, TypeKind::Unpacked(empty));
        let (parameters, modes) =
            super::spliced_callable(&database, vec![int, bound], vec![Mode::Owned, Mode::Borrow]);
        assert_eq!(parameters, vec![int]);
        assert_eq!(modes, vec![Mode::Owned]);
    }
}
