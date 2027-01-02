//! Finding a generic function that calls itself with ever larger types (row 1.9.2288).
//!
//! `nested((x, k), k - 1)` inside `nested[T](x: T, k: i64)` needs an instance for `T`, for
//! `tuple[T, i64]`, for `tuple[tuple[T, i64], i64]` and so on. The program would stop, but the
//! compiler makes one instance for each type (decision 0018), so it would never end. The build
//! stops at a type no program needs (roadmap 1.9.2068 and 1.9.2073); the check stops at the same
//! sizes, so that it is the one to report it.

use diagnostics::Diagnostic;
use source::Span;
use std::cell::Cell;
use std::collections::HashMap;
use types::{Item, Type, TypeDb, TypeKind};

/// The most parts a type argument may have, every type inside it counted each time it is
/// written: `tuple[T, T]` doubles them at every step.
const LARGEST: usize = 1 << 14;

/// The most levels a type argument may nest.
const LEVELS: usize = 64;

/// The levels from which a type argument counts as nested, toward [`MOST`].
const NESTED: usize = 4;

/// The most instances one function may have at nested type arguments: two calls that grow the
/// type in two ways double them at every step.
const MOST: usize = 1 << 10;

/// How large the types have grown that each function was met with.
#[derive(Default)]
pub(crate) struct Sizes<'db> {
    /// How many instances of each function were met at nested type arguments.
    nested: HashMap<Item<'db>, usize>,
}

impl<'db> Sizes<'db> {
    /// Whether a new instance of `item` at `arguments` is one no program needs, which only a
    /// function that calls itself with ever larger types asks for. Counts it.
    pub(crate) fn is_endless(
        &mut self,
        db: &'db dyn TypeDb,
        item: Item<'db>,
        arguments: &[Type<'db>],
    ) -> bool {
        let mut deepest = 0;
        for &argument in arguments {
            match levels(db, argument, &Cell::new(0)) {
                Some(found) => deepest = deepest.max(found),
                None => return true,
            }
        }
        if deepest < NESTED {
            return false;
        }
        let count = self.nested.entry(item).or_default();
        *count += 1;
        *count > MOST
    }
}

/// The error of the call at `span` of `callee` with a type larger than any program needs.
pub(crate) fn endless(db: &dyn TypeDb, callee: Item<'_>, span: Span) -> Diagnostic {
    let file = callee.file(db);
    let tree = db.parse(file).tree();
    let name = tree.text(callee.name(db), file.source(db).text());
    let message =
        format!("`{name}` is called with ever larger types, so compiling it would never end");
    Diagnostic::error(message)
        .with_primary(span, "a larger type at every step")
        .with_note(
            "each type a generic function is called with is compiled on its own, before the \
             program runs; pass a value of the same type at every step, such as a `list`",
        )
}

/// The levels that `ty` nests, `list[list[i64]]` having two around its `i64`, or `None` past
/// [`LEVELS`] or for a type of more than [`LARGEST`] parts, which `parts` counts on.
fn levels<'db>(db: &'db dyn TypeDb, ty: Type<'db>, parts: &Cell<usize>) -> Option<usize> {
    parts.set(parts.get() + 1);
    if parts.get() > LARGEST {
        return None;
    }
    let inside = match ty.kind(db) {
        TypeKind::Tuple(items) | TypeKind::Union(items) => &items[..],
        TypeKind::List(item) | TypeKind::Optional(item) => std::slice::from_ref(item),
        TypeKind::Struct(nominal) => &nominal.arguments,
        TypeKind::Dict { key, value } => {
            let inner = levels(db, *key, parts)?.max(levels(db, *value, parts)?) + 1;
            return (inner <= LEVELS).then_some(inner);
        }
        _ => &[],
    };
    let mut nested = 0;
    for &part in inside {
        nested = nested.max(levels(db, part, parts)? + 1);
    }
    (nested <= LEVELS).then_some(nested)
}
