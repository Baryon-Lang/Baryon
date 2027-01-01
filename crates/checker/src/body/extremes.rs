//! `min` and `max` of one sequence with `key=` or `default=` (roadmap 1.7.57), as in Python:
//! `max(words, key=len)`, `min(times, default=0.0)`.
//!
//! `key=` is the function of one element that `sorted` takes (the `sort_keys` module), and the
//! result is the element, not its key. `default=` is the result for an empty sequence, which
//! panics without one; `default=None` makes the result a `T | None`.

use super::calls::Arguments;
use super::{Body, numbers, relations};
use syntax::{NodeId, SyntaxKind};
use types::{Type, TypeKind};

/// What to write where an element has no order of its own.
pub(super) const GIVE_A_KEY: &str = "a list of numbers, `bool`s, `str`s or tuples of those has \
                                     an order; give `key=` for any other";

impl<'db> Body<'db> {
    /// The type of the call `node` of `min` or `max`, `name`, with the keywords `key=` or
    /// `default=` or both in `arguments`.
    pub(super) fn extreme_with(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let (mut key, mut default) = (None, None);
        for &(keyword, value) in &arguments.keywords {
            match self.tree.text(keyword, self.text) {
                "key" => key = Some(value),
                "default" => default = Some(value),
                written => {
                    let message = format!("`{name}(...)` has no parameter `{written}`");
                    self.untyped(arguments);
                    return self.lowerer.error(
                        keyword,
                        &message,
                        "not a parameter",
                        Some("its parameters are `key`, `default`"),
                    );
                }
            }
        }
        let &[sequence] = arguments.positional.as_slice() else {
            self.untyped(arguments);
            let message = format!("`{name}` with `key=` or `default=` takes one sequence");
            let hint = if key.is_some() {
                format!("put the values in a list, `{name}([a, b], key=f)`")
            } else {
                "`default=` is for a list that may be empty; leave it out here".to_owned()
            };
            return self
                .lowerer
                .error(node, &message, "wrong number of arguments", Some(&hint));
        };
        let ty = self.expression(sequence, None);
        let ty = self.taken_from(node, sequence, ty).unwrap_or(ty);
        let ty = self.extreme_sequence(name, sequence, ty);
        self.lend_to_builtin(name, &[sequence]);
        let key = key.map(|key| (key, self.sort_key(key)));
        let written_key = key.map(|(value, _)| value);
        let element = self.extreme_element(name, (sequence, ty), written_key);
        let given = default.map(|value| (value, self.expression(value, element)));
        let Some(element) = element else {
            return self.lowerer.unknown();
        };
        let result = match given {
            Some((value, found)) => self.default_of(name, (value, found), element),
            None => element,
        };
        match key {
            Some(key) => self.sorted_by(name, key, element, result),
            None => result,
        }
    }

    /// The type of the elements of `sequence`, of type `ty`, whose smallest or largest `name`
    /// gives: a list, or without a `key`, a rank-1 array of numbers. `None` after a report.
    fn extreme_element(
        &mut self,
        name: &str,
        (sequence, ty): (NodeId, Type<'db>),
        key: Option<NodeId>,
    ) -> Option<Type<'db>> {
        let keyed = key.is_some();
        if relations::is_unknown(self.db, ty) || self.maybe_none(sequence, ty) {
            return None;
        }
        let list = matches!(ty.kind(self.db), TypeKind::List(_));
        let element = match ty.kind(self.db) {
            TypeKind::List(element) => *element,
            TypeKind::Array { element, rank: 1 } if !keyed => *element,
            TypeKind::Fixed { element, shape } if !keyed && shape.rank() == 1 => *element,
            _ => {
                let message = format!(
                    "`{name}` with `{}=` takes a list, found `{}`",
                    if keyed { "key" } else { "default" },
                    self.show(ty)
                );
                self.lowerer.error(sequence, &message, "not a list", None);
                return None;
            }
        };
        if !keyed && self.without_order(name, sequence, element).is_some() {
            return None;
        }
        let ordered = relations::is_open(self.db, element)
            || (self.has_order(element) && (list || self.is_number(element)));
        if !keyed && !ordered {
            self.no_order(name, sequence, ty);
            return None;
        }
        // A list this call makes, as of `d.items()`, ends with it, so nothing else holds the
        // element it gives.
        let made = self.is_walked_call(sequence);
        if self.moves(element) && !made && !matches!(element.kind(self.db), TypeKind::Str) {
            let message = format!(
                "`{name}` of a `{}` would copy an element that owns memory",
                self.show(ty)
            );
            let hint = self.extreme_place(name, sequence, key);
            self.lowerer
                .error(sequence, &message, "not copied unasked", Some(&hint));
            return None;
        }
        Some(element)
    }

    /// What to write for `name(sequence, key=key)` where the element owns memory: with a key, the
    /// place of the element, which copies nothing, leaves the list in its order and gives the
    /// first of several equal ones, as Python does; without one, the end of a sorted copy.
    fn extreme_place(&self, name: &str, sequence: NodeId, key: Option<NodeId>) -> String {
        let values = match self.tree.kind(sequence) {
            SyntaxKind::Name | SyntaxKind::Attribute => self.tree.text(sequence, self.text),
            _ => "values",
        };
        let Some(key) = key else {
            let end = if name == "min" { "0" } else { "-1" };
            return format!("take it from a sorted copy: `sorted({values})[{end}]`");
        };
        let of_place = match self.tree.kind(key) {
            SyntaxKind::Name => format!("{}({values}[i])", self.tree.text(key, self.text)),
            _ => "...".to_owned(),
        };
        let meaning = if of_place == "..." {
            format!(", with the key of `{values}[i]` for `...`")
        } else {
            String::new()
        };
        format!(
            "find its place, `place = {name}(range(len({values})), key=lambda i: {of_place})`\
             {meaning}, and read `{values}[place]`"
        )
    }

    /// The type of `name(sequence)`, without a keyword, for elements of type `element` that are
    /// not numbers: a list of values that have an order gives one of them.
    pub(super) fn extreme_of(
        &mut self,
        name: &str,
        (sequence, ty): (NodeId, Type<'db>),
        element: Type<'db>,
    ) -> Type<'db> {
        if relations::is_open(self.db, element) {
            return element;
        }
        self.extreme_element(name, (sequence, ty), None)
            .unwrap_or_else(|| self.lowerer.unknown())
    }

    /// Reports `name` of the sequence `sequence`, of type `ty`, whose elements have no order it
    /// can compare them by, and returns the unknown type.
    pub(super) fn no_order(&mut self, name: &str, sequence: NodeId, ty: Type<'db>) -> Type<'db> {
        let message = format!("`{name}` of a `{}` is not built yet", self.show(ty));
        self.lowerer
            .error(sequence, &message, "not built yet", Some(GIVE_A_KEY))
    }

    /// The type `name` gives for elements of type `element` when `value`, of type `found`, is
    /// its `default=`: `element`, or `element | None` for a default of `None`. Reports a value
    /// of any other type, except a number that mixes into the elements' type.
    fn default_of(
        &mut self,
        name: &str,
        (value, found): (NodeId, Type<'db>),
        element: Type<'db>,
    ) -> Type<'db> {
        if matches!(found.kind(self.db), TypeKind::None) {
            return Type::new(self.db, TypeKind::Optional(element));
        }
        let mixes = match (element.kind(self.db), found.kind(self.db)) {
            (TypeKind::Primitive(own), TypeKind::Primitive(other)) => {
                numbers::common(*own, *other) == Some(*own)
            }
            _ => false,
        };
        if !mixes && !relations::compatible(self.db, element, found) {
            let message = format!(
                "`default=` of `{name}` is a `{}` or `None` here, found `{}`",
                self.show(element),
                self.show(found)
            );
            let label = format!("type `{}`", self.show(found));
            return self.lowerer.error(value, &message, &label, None);
        }
        element
    }
}
