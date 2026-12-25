//! The type of each collection a program writes and loops over: a list literal, whose
//! items share one type or are that type and `None`, the clauses of a comprehension, and
//! what a `for` loop's iterator gives.

use super::{Body, relations};
use syntax::{NodeId, Role};
use types::{Type, TypeKind};

/// What to write where a built-in does not walk a `dict` yet.
const LIST_FIRST: &str = "put its keys in a list first: `[key.copy() for key in d]`, or \
     `[key for key in d]` where the keys are numbers";

/// What to write where only a sequence works and a set stands, for the errors that say so.
const SET_FIRST: &str = "put its elements in a list first: `sorted(s)`, or `list(s)` \
     in the order they were added";

impl<'db> Body<'db> {
    /// `[a, b, c]`: a list whose items share one type. An empty list takes its type from the
    /// context, and is an error without one.
    ///
    /// With no type from the context, items of one type `T` and `None` make a `list[T | None]`
    /// (decision 0045, part 3), so `[1.5, None, 2.5]` needs no annotation. Lowering wraps each
    /// item into the element type. Two different types other than `None` stay an error.
    pub(super) fn list(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let written = match expected.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::List(item)) => Some(*item),
            _ => None,
        };
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        if items.is_empty() {
            return match written {
                Some(item) => Type::new(self.db, TypeKind::List(item)),
                None => self.lowerer.error(
                    node,
                    "an empty list needs its type written",
                    "the item type is unknown",
                    Some("for example `values: list[f64] = []`"),
                ),
            };
        }
        let mut item_type = written;
        let mut gaps = false;
        for item in items {
            let found = self.expression(item, item_type);
            self.consume(item, found);
            if written.is_none() && matches!(found.kind(self.db), TypeKind::None) {
                gaps = true;
                continue;
            }
            match item_type {
                None => item_type = Some(found),
                Some(first) if !relations::compatible(self.db, first, found) => {
                    let message = format!(
                        "list items must share one type, found {}",
                        self.found_pair(first, found)
                    );
                    let reason = self.function_note(first, found).or_else(|| {
                        self.mixed_items_note(first, found)
                            .filter(|_| written.is_none())
                    });
                    self.lowerer
                        .error(item, &message, "a different type", reason.as_deref());
                }
                Some(_) => {}
            }
        }
        let nothing = Type::new(self.db, TypeKind::None);
        let item = match item_type {
            Some(item) if gaps => types::union(self.db, [item, nothing]),
            Some(item) => item,
            None => nothing,
        };
        Type::new(self.db, TypeKind::List(item))
    }

    /// `(a, b, c)`: a tuple, whose items each take the type the context gives in their place. A
    /// place the context leaves unknown asks nothing of its item.
    pub(super) fn tuple(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let expected_items = match expected.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Tuple(items)) => items.clone(),
            _ => Vec::new(),
        };
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let items = items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                // Building a tuple moves each value into it.
                let written = expected_items
                    .get(index)
                    .copied()
                    .filter(|ty| !matches!(ty.kind(self.db), TypeKind::Unknown));
                let ty = self.expression(item, written);
                self.consume(item, ty);
                self.tuple_item(item, written, ty)
            })
            .collect();
        Type::new(self.db, TypeKind::Tuple(items))
    }

    /// The type of each element of `sequence`, an argument of `enumerate`, `zip` or `reversed`,
    /// the built-in `name`. They read a sequence by position, so what a plain loop walks in
    /// another way is an error here: a `dict` or one of its views, a file and an iterator
    /// class. The check let them through, and the build stopped (roadmap 1.9.2074). Only a loop
    /// over `enumerate` of one goes through it with a count (the `numbered_loops` module).
    pub(super) fn by_position(&mut self, name: &str, sequence: NodeId) -> Type<'db> {
        let element = self.iteration(sequence);
        let numbered = self.iterating.and_then(|statement| {
            let iterator = self.tree.child(statement, Role::Iterator)?;
            self.numbered_sequence(statement, iterator)
        });
        if numbered == Some(sequence) {
            return element;
        }
        let apart = "a loop goes over it with a count when its target takes the two apart, \
                     `for i, x in enumerate(...):`, and `start` is a number or a variable";
        let (keys, count) = if name == "enumerate" {
            (apart, apart)
        } else {
            (
                LIST_FIRST,
                "loop over it alone, and count in a variable: `i += 1`",
            )
        };
        if self.dict_view_receiver(sequence).is_some() {
            return self.not_walked(name, sequence, "a `dict`", keys);
        }
        let Some(ty) = self.typed.expression(sequence) else {
            return element;
        };
        match ty.kind(self.db) {
            _ if ty.set_item(self.db).is_some() => {
                self.not_walked(name, sequence, "a `set`", SET_FIRST)
            }
            TypeKind::Dict { .. } => self.not_walked(name, sequence, "a `dict`", keys),
            TypeKind::Standard(types::StandardType::File) => {
                self.not_walked(name, sequence, "a file", count)
            }
            _ if self.iterator_class(ty) => {
                self.not_walked(name, sequence, "an iterator class", count)
            }
            _ => element,
        }
    }

    /// Reports `node`, `what` given to the built-in `name`, which does not walk it yet; `hint`
    /// says what to write.
    pub(super) fn not_walked(
        &mut self,
        name: &str,
        node: NodeId,
        what: &str,
        hint: &str,
    ) -> Type<'db> {
        let message = format!("`{name}` of {what} is not built yet");
        self.lowerer
            .error(node, &message, "not built yet", Some(hint))
    }

    /// The type of each element a `for` loop over `iterator` sees.
    pub(super) fn iteration(&mut self, iterator: NodeId) -> Type<'db> {
        let view = self.dict_iteration(iterator);
        let view = view.or_else(|| self.rows_iteration(iterator));
        if let Some(element) = view.or_else(|| self.grouping_iteration(iterator)) {
            return element;
        }
        if let Some(element) = self.builtin_iteration(iterator) {
            if let Some(function) = self.tree.child(iterator, Role::Function) {
                let arguments = self.arguments(iterator);
                self.record_builtin(iterator, function, &arguments, element);
            }
            return element;
        }
        let ty = self.expression(iterator, None);
        // A loop needs a value to walk (roadmap 1.9.152).
        if self.maybe_none(iterator, ty) {
            return self.lowerer.unknown();
        }
        if let Some(element) = self.user_iteration(iterator, ty) {
            return element;
        }
        let unknown = self.lowerer.unknown();
        if self.is_device_array(ty) {
            return self.not_on_host(iterator, "a `for` loop over it");
        }
        // A loop over a quantity's array gives each element in the array's unit (0078).
        if let (value, Some(unit)) = self.unit_view(ty)
            && let TypeKind::Array { element, rank: 1 } = value.kind(self.db)
        {
            return self.with_unit(*element, Some(unit));
        }
        match ty.kind(self.db) {
            TypeKind::List(item) | TypeKind::Dict { key: item, .. } => *item,
            TypeKind::Str => ty,
            TypeKind::Array { element, rank: 1 } => *element,
            TypeKind::Fixed { element, shape } if shape.rank() == 1 => *element,
            TypeKind::Tuple(items) if items.windows(2).all(|pair| pair[0] == pair[1]) => {
                items.first().copied().unwrap_or(unknown)
            }
            // Each pass reads the next line of a file (the `files` module), or borrows the next
            // element of a text array.
            TypeKind::Standard(types::StandardType::File) | TypeKind::TextArray => {
                Type::new(self.db, TypeKind::Str)
            }
            // A loop over a frame's rows is not built: lowering read every column as the first
            // one's type and let the body move them (roadmap 1.9.1005, Neon's issue #1376).
            TypeKind::DataFrame { .. } => self.lowerer.error(
                iterator,
                "a loop over a frame is not built yet",
                "a frame",
                Some("loop over `df.itertuples()` for its rows, or `df.columns` for its names"),
            ),
            // Python gives each row; the check let it through and the build stopped (1.9.1420).
            TypeKind::Array { rank: 2.., .. } | TypeKind::Fixed { .. } => self.lowerer.error(
                iterator,
                "a loop over an array of rank 2 or more is not built yet",
                "its rows",
                Some("count the rows: `for i in range(a.shape[0])`, and read `a[i]`"),
            ),
            // Each pass reads the next element of an array with missing values, or `None`.
            TypeKind::OptionalArray(element) => Type::new(self.db, TypeKind::Optional(*element)),
            // A struct, an enum member or a union of such is no sequence either (roadmap
            // 1.9.425); a struct with `__iter__` or `__next__` was taken above.
            // A tuple of mixed types would give each pass another type (roadmap 1.9.431), and so
            // would a type parameter beside another type, which may differ in every instance
            // (1.9.448).
            TypeKind::Tuple(_) if !relations::is_unknown(self.db, ty) => {
                let message = format!(
                    "a loop over a tuple needs items of one type, found `{}`",
                    self.show(ty)
                );
                let hint = "take the items by index, or put values of one type in a list";
                self.lowerer
                    .error(iterator, &message, "mixed types", Some(hint))
            }
            TypeKind::Parameter { .. } if !self.scalar_parameter(ty) => {
                self.not_walked_parameter(iterator, "a `for` loop", ty)
            }
            _ if matches!(ty.kind(self.db), TypeKind::Primitive(_)) || self.no_sequence_of(ty) => {
                let message = format!("a value of type `{}` cannot be looped over", self.show(ty));
                let hint = self.class_hint(ty, "__iter__");
                self.lowerer
                    .error(iterator, &message, "not a sequence", hint)
            }
            _ => unknown,
        }
    }

    /// The type the tuple item `item` takes: `written`, the item type the context gives, when
    /// `found` stands for it as a `None` or a `T` stands for `T | None`, or a member for its
    /// union; otherwise `found`. So `return (x, None)` builds a `tuple[f64, f64 | None]` where
    /// the function returns one, and lowering converts the item as it does a list's. A `None`
    /// with no such written type is reported ([`Body::bare_none`]). A quantity in another unit of
    /// the kind `written` names converts to it, as an argument alone does (decision 0078
    /// point 4), so `(36.0 * u.arcsec, 18.0 * u.arcsec)` is a size in degrees where one is asked.
    fn tuple_item(
        &mut self,
        item: NodeId,
        written: Option<Type<'db>>,
        found: Type<'db>,
    ) -> Type<'db> {
        let found = match written {
            Some(written) if self.converts_to(written, found) => {
                self.unit_expected(item, written, found);
                self.typed.expression(item).unwrap_or(found)
            }
            _ => found,
        };
        match written {
            Some(written)
                if matches!(
                    written.kind(self.db),
                    TypeKind::Optional(_) | TypeKind::Union(_)
                ) && relations::compatible(self.db, written, found) =>
            {
                written
            }
            _ if matches!(found.kind(self.db), TypeKind::None) => {
                self.bare_none(item, "a tuple", "t: tuple[f64, f64 | None] = (1.5, None)")
            }
            _ => found,
        }
    }

    /// Reports `at`, a part of `what` (a tuple or a dict) whose type is `None` on its own, as
    /// in `(1.5, None)` or `{"a": None}` with no type written (roadmap 1.9.72). The
    /// backend stores no value of the type `None` inside another value yet, and a written
    /// type such as `f64 | None` is almost always what is meant, so the note shows it in
    /// `example`. Returns the unknown type, so the one mistake gives one message.
    pub(super) fn bare_none(&mut self, at: NodeId, what: &str, example: &str) -> Type<'db> {
        let message = format!("{what} cannot hold the type `None` on its own yet");
        let note = format!("write the type it holds, with `| None`: `{example}`");
        self.lowerer
            .error(at, &message, "only ever `None`", Some(&note))
    }

    /// For `left in right`: whether `right` is a list, tuple, dict or array, and the type to look for
    /// in it, `None` when there is nothing to look for. A value that may be `None` is looked
    /// for as its value and `None` itself is in no such container, as in Python (card 111);
    /// text and other containers take `left` as it is, so a maybe-`None` value is reported
    /// there, where Python raises.
    pub(super) fn sought(&self, left: Type<'db>, right: Type<'db>) -> (bool, Option<Type<'db>>) {
        let collection = matches!(
            right.kind(self.db),
            TypeKind::List(_) | TypeKind::Tuple(_) | TypeKind::Dict { .. } | TypeKind::Array { .. }
        );
        let sought = match left.kind(self.db) {
            TypeKind::Optional(value) if collection => Some(*value),
            TypeKind::None if collection => None,
            _ => Some(left),
        };
        (collection, sought)
    }
}
