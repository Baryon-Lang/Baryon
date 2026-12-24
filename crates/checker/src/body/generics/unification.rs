//! Matching a generic call's declared parameter types against its arguments' types (the
//! `generics` module): `unify` records the type arguments that make them match, and `fits`
//! checks that an argument has its parameter's shape while a type parameter is still unknown.

use super::super::Body;
use super::super::relations::{self, shown};
use database::File;
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether `found` has the shape of `declared`, with each type parameter in `declared`
    /// matching anything: `list[f64]` does not fit `Array[T, 1]`, and `None` fits `T | None`.
    /// It walks the pairs `unify` walks, and dicts and frames; a part of `declared` that
    /// mentions no type parameter must be compatible with its counterpart.
    pub(super) fn fits(&self, declared: Type<'db>, found: Type<'db>) -> bool {
        let db = self.db;
        if !relations::is_open(db, declared) || relations::is_unknown(db, found) {
            return relations::compatible(db, declared, found);
        }
        let all = |a: &[Type<'db>], b: &[Type<'db>]| {
            a.len() == b.len() && a.iter().zip(b).all(|(&a, &b)| self.fits(a, b))
        };
        match (declared.kind(db), found.kind(db)) {
            // A generic schema's columns are matched by the frame rules, not here.
            (TypeKind::Parameter { .. }, _)
            | (TypeKind::Optional(_), TypeKind::None)
            | (TypeKind::DataFrame { .. }, TypeKind::DataFrame { .. }) => true,
            (_, TypeKind::Function { .. }) => self.fits(declared, shown(db, declared, found)),
            (TypeKind::List(a), TypeKind::List(b))
            | (TypeKind::Optional(a), TypeKind::Optional(b)) => self.fits(*a, *b),
            (
                TypeKind::Array { element: a, rank },
                TypeKind::Array {
                    element: b,
                    rank: found_rank,
                },
            )
            | (
                TypeKind::DeviceArray { element: a, rank },
                TypeKind::DeviceArray {
                    element: b,
                    rank: found_rank,
                },
            ) => rank == found_rank && self.fits(*a, *b),
            (
                TypeKind::Fixed { element: a, shape },
                TypeKind::Fixed {
                    element: b,
                    shape: s,
                },
            ) => shape == s && self.fits(*a, *b),
            (TypeKind::Optional(a), _) => self.fits(*a, found),
            (TypeKind::Tuple(a), TypeKind::Tuple(b)) => all(a, b),
            (TypeKind::Dict { key, value }, TypeKind::Dict { key: k, value: v }) => {
                self.fits(*key, *k) && self.fits(*value, *v)
            }
            (TypeKind::Struct(a), TypeKind::Struct(b)) | (TypeKind::Enum(a), TypeKind::Enum(b)) => {
                a.file == b.file && a.name == b.name && all(&a.arguments, &b.arguments)
            }
            // The modes are part of the type, so they must be the same (decision 0077).
            (
                TypeKind::Callable {
                    parameters: a,
                    modes,
                    returns: r,
                },
                TypeKind::Callable {
                    parameters: b,
                    modes: found_modes,
                    returns: s,
                },
            ) => all(a, b) && modes == found_modes && self.fits(*r, *s),
            _ => false,
        }
    }

    /// Records in `bindings` the type arguments that make `declared` match `found`.
    pub(super) fn unify(
        &self,
        declared: Type<'db>,
        found: Type<'db>,
        names: &[(File, NodeId)],
        bindings: &mut [Option<Type<'db>>],
    ) {
        let db = self.db;
        match (declared.kind(db), found.kind(db)) {
            // `None` fits any `T | None` and tells nothing of `T`: `pick(None, 3)` takes `T`
            // from the `3`.
            (_, TypeKind::Unknown) | (TypeKind::Optional(_), TypeKind::None) => {}
            (_, TypeKind::Function { .. }) => {
                self.unify(declared, shown(db, declared, found), names, bindings);
            }
            // `Raises[T, E]` is what a call gives, not a value a type parameter can stand for.
            // `T` is the value alone, so `made(count)` with a `count` that can raise is the
            // mismatch it is where `made` is not generic (issue #3005).
            (TypeKind::Parameter { .. }, TypeKind::Fallible { value, .. }) => {
                self.unify(declared, *value, names, bindings);
            }
            (TypeKind::Parameter { file, name }, _) => {
                // A binding from a `Callable`'s signature gives way to one that names the
                // functions it holds: `fun(x, *args)` with `args=(scale, tie)` takes `*Ts` from
                // the tuple, whose `tie` is one function (decision 0095).
                if let Some(index) = names.iter().position(|entry| *entry == (*file, *name))
                    && bindings[index]
                        .is_none_or(|bound| relations::names_functions(self.db, bound, found))
                {
                    bindings[index] = Some(found);
                }
            }
            (TypeKind::List(a), TypeKind::List(b))
            | (TypeKind::Optional(a), TypeKind::Optional(b))
            | (TypeKind::Array { element: a, .. }, TypeKind::Array { element: b, .. })
            | (
                TypeKind::DeviceArray { element: a, .. },
                TypeKind::DeviceArray { element: b, .. },
            )
            | (TypeKind::Fixed { element: a, .. }, TypeKind::Fixed { element: b, .. }) => {
                self.unify(*a, *b, names, bindings);
            }
            // A `Cat | Dog | None` given for a `T | None` makes `T` the `Cat | Dog`.
            (TypeKind::Optional(a), _) => {
                let inside = self.without_none(found).unwrap_or(found);
                self.unify(*a, inside, names, bindings);
            }
            // A dict fixes its key and value types, as a list fixes its element (issue #976).
            (TypeKind::Dict { key: a, value: v }, TypeKind::Dict { key: b, value: w }) => {
                self.unify(*a, *b, names, bindings);
                self.unify(*v, *w, names, bindings);
            }
            (TypeKind::Tuple(a), TypeKind::Tuple(b)) => self.unify_lists(a, b, names, bindings),
            (TypeKind::Struct(a), TypeKind::Struct(b)) | (TypeKind::Enum(a), TypeKind::Enum(b))
                if a.file == b.file && a.name == b.name =>
            {
                for (&a, &b) in a.arguments.iter().zip(&b.arguments) {
                    self.unify(a, b, names, bindings);
                }
            }
            (
                TypeKind::Callable {
                    parameters: a,
                    returns: r,
                    ..
                },
                TypeKind::Callable {
                    parameters: b,
                    returns: s,
                    ..
                },
            ) => {
                self.unify_lists(a, b, names, bindings);
                self.unify(*r, *s, names, bindings);
            }
            _ => {}
        }
    }

    /// Unifies the lists `declared` and `found` element by element: tuple elements or
    /// `Callable` parameters. A `*Ts` ending `declared` takes every element of `found` left
    /// after the others, as a tuple, zero included (the decision 0026 amendment). Lists of
    /// different lengths otherwise tell nothing.
    fn unify_lists(
        &self,
        declared: &[Type<'db>],
        found: &[Type<'db>],
        names: &[(File, NodeId)],
        bindings: &mut [Option<Type<'db>>],
    ) {
        if let Some((last, fixed)) = declared.split_last()
            && let TypeKind::Unpacked(pack) = last.kind(self.db)
            && found.len() >= fixed.len()
        {
            let (head, rest) = found.split_at(fixed.len());
            for (&a, &b) in fixed.iter().zip(head) {
                self.unify(a, b, names, bindings);
            }
            // In a generic caller `rest` may be its own `*Us`, which splices back in.
            let rest = Type::new(self.db, TypeKind::Tuple(rest.to_vec()));
            self.unify(*pack, rest, names, bindings);
            return;
        }
        if declared.len() == found.len() {
            for (&a, &b) in declared.iter().zip(found) {
                self.unify(a, b, names, bindings);
            }
        }
    }
}
