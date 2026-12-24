//! Finding a generic function that calls itself for ever larger types (roadmap 1.9.2068).
//!
//! `nested((x, k), k - 1)` inside `nested[T](x: T, k: i64)` needs `nested` for `T`, for
//! `tuple[T, i64]`, for `tuple[tuple[T, i64], i64]` and so on. A program would stop when `k` is 0,
//! but the compiler makes one instance for each type (decision 0018), so it would never end.
//! Whether a chain of calls grows for ever cannot be decided in general, so the collection of
//! instances ends at a type no program needs, one nested too deep or with too many parts, and
//! at more nested types for one function than a program needs: two such calls in one function
//! give twice as many types at each level (roadmap 1.9.2073).

use std::collections::HashMap;
use types::{Item, Type, TypeDb, TypeKind};

/// The most levels a type argument may nest, `list[list[i64]]` having two around its `i64`.
/// Rust's limit is 128 and C++'s, for templates, at least 1,024; a type written by hand has a few.
const DEEPEST: usize = 64;

/// The most parts a type argument may have, itself and every type inside it counted each time it
/// is written. A type that holds the last one twice, `tuple[T, T]`, reaches it in 13 steps, where
/// 64 levels would have 2⁶⁴ parts.
const LARGEST: usize = 1 << 14;

/// The levels from which a type argument counts as nested, toward [`MOST`].
const NESTED: usize = 4;

/// The most instances one function may have at type arguments that are [`NESTED`]. A program
/// has a handful; two calls that grow the type in two ways reach it at 10 levels.
const MOST: usize = 1 << 10;

/// How large a type is.
#[derive(Clone, Copy)]
struct Size {
    /// The levels of types it nests, 0 for a type that holds none.
    levels: usize,
    /// The types it is made of, itself included.
    parts: usize,
}

/// The sizes of the types measured so far, each measured once, so a type that holds another
/// twice costs no more than one that holds it once.
#[derive(Default)]
pub(crate) struct Sizes<'db> {
    /// The size of each type.
    measured: HashMap<Type<'db>, Size>,
    /// How many instances of each function have been found at nested type arguments.
    nested: HashMap<Item<'db>, usize>,
}

impl<'db> Sizes<'db> {
    /// Whether a new instance of `item` at the type `arguments` is one no program needs: an
    /// argument is too large, or `item` has too many instances at nested types. Counts it.
    pub(crate) fn is_endless(
        &mut self,
        db: &'db dyn TypeDb,
        item: Item<'db>,
        arguments: &[Type<'db>],
    ) -> bool {
        let mut levels = 0;
        for &argument in arguments {
            let size = self.size(db, argument);
            if size.levels > DEEPEST || size.parts > LARGEST {
                return true;
            }
            levels = levels.max(size.levels);
        }
        if levels < NESTED {
            return false;
        }
        let count = self.nested.entry(item).or_default();
        *count += 1;
        *count > MOST
    }

    /// The size of `ty`.
    fn size(&mut self, db: &'db dyn TypeDb, ty: Type<'db>) -> Size {
        if let Some(&size) = self.measured.get(&ty) {
            return size;
        }
        let mut size = Size {
            levels: 0,
            parts: 1,
        };
        for part in parts(db, ty) {
            let inner = self.size(db, part);
            size.levels = size.levels.max(inner.levels + 1);
            size.parts = size.parts.saturating_add(inner.parts);
        }
        self.measured.insert(ty, size);
        size
    }
}

/// The types `ty` is written with, one step down.
fn parts<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> Vec<Type<'db>> {
    match ty.kind(db) {
        TypeKind::Tuple(items) | TypeKind::Union(items) => items.clone(),
        TypeKind::List(item)
        | TypeKind::Optional(item)
        | TypeKind::Unpacked(item)
        | TypeKind::OptionalArray(item)
        | TypeKind::Array { element: item, .. }
        | TypeKind::DeviceArray { element: item, .. }
        | TypeKind::Fixed { element: item, .. }
        | TypeKind::Quantity { value: item, .. } => vec![*item],
        TypeKind::Dict { key, value } => vec![*key, *value],
        TypeKind::Struct(nominal) | TypeKind::Enum(nominal) => nominal.arguments.clone(),
        TypeKind::Function {
            type_arguments,
            captures,
            ..
        } => type_arguments.iter().chain(captures).copied().collect(),
        TypeKind::Callable {
            parameters,
            returns,
            ..
        } => parameters.iter().chain([returns]).copied().collect(),
        TypeKind::Fallible { value, errors } => errors.iter().chain([value]).copied().collect(),
        TypeKind::DataFrame { columns, row } => columns
            .iter()
            .map(|column| column.element)
            .chain(*row)
            .collect(),
        TypeKind::Unknown
        | TypeKind::Parameter { .. }
        | TypeKind::Primitive(_)
        | TypeKind::Str
        | TypeKind::TextArray
        | TypeKind::None
        | TypeKind::Unit(_)
        | TypeKind::Standard(_) => Vec::new(),
    }
}
