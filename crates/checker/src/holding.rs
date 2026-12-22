//! A struct that contains itself by value (decision 0076).
//!
//! A struct may hold itself through a `list`, a `dict` or a `T | None`: a tree whose node keeps
//! a `list[Node]`, a linked list whose node keeps `next: Node | None`. A `list` and a `dict` keep
//! their elements on the heap, and a `T | None` whose `T` holds itself keeps its `T` there too
//! ([`types::holds_itself`]), so each such field takes a fixed number of bytes.
//!
//! Held any other way, by value in a field, a tuple, a `Fixed` array or a union, the struct
//! would contain a whole copy of itself, which contains another, without end. This module
//! reports that at the class, naming the field the cycle starts from:
//!
//! ```text
//! error: `Node` contains itself, so it would be infinitely large
//!   --> main.byn:1:7
//!    |
//!  1 | class Node(Struct):
//!    |       ^^^^
//!    = note: through the field `next`; hold it through a `list`, a `dict` or `Node | None`
//!            instead
//! ```
//!
//! A generic struct that holds itself with a type argument built from its parameters,
//! `Node[list[T]]` inside `Node[T]`, is reported too: each instance would hold a new one
//! without end.
//!
//! Embedding itself, `Embed[Node]`, is reported by the embedding checks instead, and the check
//! here is skipped for a struct that does.
//!
//! A struct declared `Copy` is copied by its bits (card 100), so it cannot hold itself either:
//! its `T | None` of itself is a box on the heap, which two copies would free twice. Holding
//! itself through a `list` or `dict` is already a field that is not a copy type.

use crate::classes::Classes;
use crate::outline::Entry;
use diagnostics::Diagnostic;
use types::{Declaration, Item, Nominal, Type, TypeKind};

/// How many instances of one other class [`Classes::holds_another_instance`] follows at most, a
/// bound for a class that grows its own type arguments, `B[U]` holding `B[list[U]]`: that one is
/// reported at its own declaration, and the checks of a struct that holds it end there.
const INSTANCES: usize = 16;

impl<'db> Classes<'db> {
    /// Reports the struct `entry`, the class `nominal` names, when one of its fields holds it by
    /// value, through any number of structs, tuples, `Fixed` arrays, unions and optionals
    /// stored inline. A struct of another class is followed once, so the walk ends even when
    /// other structs hold each other. Reports a `Copy` struct that holds itself at all.
    pub(crate) fn contains_itself(
        &self,
        entry: &Entry,
        nominal: &Nominal<'db>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let item = Item::new(self.db, self.package, self.file, entry.name);
        let Declaration::Struct { fields, copy, .. } = &self.db.declaration(item).declaration
        else {
            return;
        };
        let declared = |nominal: &Nominal<'db>| crate::declared(self.db, self.package, nominal);
        if self.holds_another_instance(entry, nominal, fields, &declared, diagnostics) {
            return;
        }
        let held = |ty: Type<'db>| match ty.kind(self.db) {
            TypeKind::Struct(inner) => match declared(inner) {
                types::Declared::Struct(fields) => fields,
                types::Declared::Enum { .. } => Vec::new(),
            },
            TypeKind::Tuple(items) | TypeKind::Union(items) => items.clone(),
            TypeKind::Fixed { element, .. } => vec![*element],
            TypeKind::Optional(value) if !types::holds_itself(self.db, *value, &declared) => {
                vec![*value]
            }
            _ => Vec::new(),
        };
        let mut seen = Vec::new();
        for field in fields {
            let mut pending = vec![field.ty];
            while let Some(ty) = pending.pop() {
                if let TypeKind::Struct(inner) = ty.kind(self.db) {
                    if (inner.file, inner.name) == (nominal.file, nominal.name) {
                        let written = self.text(entry.name);
                        diagnostics.push(
                            Diagnostic::error(format!(
                                "`{written}` contains itself, so it would be infinitely large"
                            ))
                            .with_primary(self.tree.span(entry.name), "")
                            .with_note(format!(
                                "through the field `{}`; hold it through a `list`, a `dict` or \
                                 `{written} | None` instead",
                                field.name
                            )),
                        );
                        return;
                    }
                    if seen.contains(&(inner.file, inner.name)) {
                        continue;
                    }
                    seen.push((inner.file, inner.name));
                }
                pending.extend(held(ty));
            }
        }
        // A `Copy` struct whose fields are all copy types can still hold itself through a
        // `T | None`, which is then a box on the heap: copied by its bits, it would be freed
        // twice (card 100). A field that is not a copy type is reported where it is declared.
        let ty = Type::new(self.db, TypeKind::Struct(nominal.clone()));
        let parameters = crate::outline::type_parameters(self.tree, entry.statement);
        if *copy
            && fields.iter().all(|field| {
                crate::copy_types::copies_for_some(self.db, field.ty, self.file, &parameters)
            })
            && (types::holds_itself(self.db, ty, &declared)
                || self.reaches_its_class(nominal, fields, &declared))
        {
            let written = self.text(entry.name);
            diagnostics.push(
                Diagnostic::error(format!(
                    "`{written}` is declared `Copy`, but it holds itself, so it is not a copy type"
                ))
                .with_primary(self.tree.span(entry.name), "")
                .with_note(
                    "a struct that holds itself keeps it on the heap, which a copy by its bits \
                     would free twice; remove `Copy`, and write `.copy()` where a second one is \
                     wanted",
                ),
            );
        }
    }

    /// Reports the generic struct `entry`, the class `nominal` names, when its fields hold the same
    /// class with a type argument built from its type parameters, as `class Node[T](Struct)` with a
    /// field `next: Node[list[T]] | None`, and returns whether the checks of `entry` end here:
    /// it did, or a class it holds grows that way. `Node[i64]` would then hold a
    /// `Node[list[i64]]`, which holds a `Node[list[list[i64]]]`, a new type at every step, so no
    /// stage could finish laying them out (roadmap 1.9.888, Neon's issue #1345). Fields are
    /// followed through containers, optionals and other structs, each instance of those once.
    fn holds_another_instance(
        &self,
        entry: &Entry,
        nominal: &Nominal<'db>,
        fields: &[types::Field<'db>],
        declared: &dyn Fn(&Nominal<'db>) -> types::Declared<'db>,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> bool {
        if nominal.arguments.is_empty() {
            return false;
        }
        let mut seen = Vec::new();
        for field in fields {
            let mut pending = vec![field.ty];
            while let Some(ty) = pending.pop() {
                match ty.kind(self.db) {
                    TypeKind::Struct(inner)
                        if (inner.file, inner.name) == (nominal.file, nominal.name) =>
                    {
                        // A type parameter inside a larger argument, `list[T]`, grows at
                        // every step; a concrete instance, `Node[i64]`, or the parameters in
                        // another order are a finite set of types.
                        let grows = inner.arguments.iter().any(|&argument| {
                            !matches!(argument.kind(self.db), TypeKind::Parameter { .. })
                                && crate::body::relations::is_open(self.db, argument)
                        });
                        if !grows {
                            continue;
                        }
                        let written = self.text(entry.name);
                        diagnostics.push(
                            Diagnostic::error(format!(
                                "`{written}` holds itself with a larger type argument, which \
                                 would make a new type at every step"
                            ))
                            .with_primary(self.tree.span(entry.name), "")
                            .with_note(format!(
                                "through the field `{}`; hold `{written}[{}]` there instead",
                                field.name,
                                self.parameter_names(nominal)
                            )),
                        );
                        return true;
                    }
                    TypeKind::Struct(inner) => {
                        // An instance at types without a type parameter holds only such
                        // types, never a larger instance of this class. Each other instance
                        // is followed once, keyed by its type arguments too: keyed by its
                        // class alone, `B[i64]` hid `B[list[T]]`, through which `A[T]` holds
                        // `A[list[T]]`, and the layout after it hung (roadmap 1.9.1208, Neon's
                        // issue #1727).
                        let open = inner
                            .arguments
                            .iter()
                            .any(|&argument| crate::body::relations::is_open(self.db, argument));
                        let same = |other: &&Nominal<'db>| {
                            (other.file, other.name) == (inner.file, inner.name)
                        };
                        if !open || seen.contains(inner) {
                            continue;
                        }
                        // The class grows its own arguments, which its declaration reports;
                        // checking this one further would lay it out for ever.
                        if seen.iter().filter(same).count() >= INSTANCES {
                            return true;
                        }
                        seen.push(inner.clone());
                        if let types::Declared::Struct(inner_fields) = declared(inner) {
                            pending.extend(inner_fields);
                        }
                    }
                    TypeKind::Tuple(items) | TypeKind::Union(items) => pending.extend(items),
                    TypeKind::List(element)
                    | TypeKind::Optional(element)
                    | TypeKind::OptionalArray(element)
                    | TypeKind::Array { element, .. }
                    | TypeKind::Fixed { element, .. } => pending.push(*element),
                    TypeKind::Dict { key, value } => pending.extend([*key, *value]),
                    _ => {}
                }
            }
        }
        false
    }

    /// The type parameters of the class `nominal` names, as written, joined by commas: `T, U`.
    fn parameter_names(&self, nominal: &Nominal<'db>) -> String {
        let names: Vec<String> = nominal
            .arguments
            .iter()
            .filter_map(|argument| match argument.kind(self.db) {
                TypeKind::Parameter { name, .. } => Some(self.text(*name).to_owned()),
                _ => None,
            })
            .collect();
        names.join(", ")
    }

    /// Whether any type the fields `fields` hold, followed through fields, elements, keys,
    /// values, members and optionals, is a struct of the class `nominal`, whatever its type
    /// arguments. A generic `Copy` struct, `class Node[T](Struct, Copy)`, whose field is
    /// `Node[i64] | None` holds no `Node[T]`, so [`types::holds_itself`] passes it, yet the
    /// instance `Node[i64]` holds itself through a box on the heap (roadmap 1.9.854).
    fn reaches_its_class(
        &self,
        nominal: &Nominal<'db>,
        fields: &[types::Field<'db>],
        declared: &dyn Fn(&Nominal<'db>) -> types::Declared<'db>,
    ) -> bool {
        let mut seen: Vec<Type<'db>> = Vec::new();
        let mut pending: Vec<Type<'db>> = fields.iter().map(|field| field.ty).collect();
        while let Some(ty) = pending.pop() {
            if seen.contains(&ty) {
                continue;
            }
            seen.push(ty);
            match ty.kind(self.db) {
                TypeKind::Struct(inner)
                    if (inner.file, inner.name) == (nominal.file, nominal.name) =>
                {
                    return true;
                }
                TypeKind::Struct(inner) => {
                    if let types::Declared::Struct(inner_fields) = declared(inner) {
                        pending.extend(inner_fields);
                    }
                }
                TypeKind::Tuple(items) | TypeKind::Union(items) => pending.extend(items),
                TypeKind::List(element)
                | TypeKind::Optional(element)
                | TypeKind::OptionalArray(element)
                | TypeKind::Array { element, .. }
                | TypeKind::Fixed { element, .. } => pending.push(*element),
                TypeKind::Dict { key, value } => pending.extend([*key, *value]),
                _ => {}
            }
        }
        false
    }
}
