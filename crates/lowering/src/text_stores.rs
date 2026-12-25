//! `names[mask] = "x"`, `names[positions] = "x"` and `names[1:3] = "x"` on an array of text, with
//! missing values or without (roadmap 3.24.3).
//!
//! The elements of an array of text lie end to end, so one cannot change length in place. A
//! statement that sets many makes the array once more, in one pass, whatever their number: the
//! library's `picks_where` or `picks_at` says which new text each element takes, the bytes are
//! copied into the new array, and for missing values the library's `picked_bits` marks what is
//! there. `names[0] = "x"` sets one (roadmap 3.24.7): the library's `set_text` writes a text of
//! the same length in place, and moves what follows for another length.

use crate::builder::Builder;
use crate::optional_arrays::{VALIDITY, VALUES};
use crate::text_arrays::{BYTES, OFFSETS};
use mir::{Operand, Place, Projection};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl Builder<'_> {
    /// Whether the subscript `node` chooses several elements of an array of text, with missing
    /// values or without.
    pub(crate) fn is_text_selection(&self, node: NodeId) -> bool {
        self.is_selection(node)
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.is_any_text_array(value))
    }

    /// `names[index] = value`, where `index` chooses several elements of the array of text that
    /// `target` names. `value` is one `str` for them all, `None` where the array may hold it,
    /// or, for a plain array, an array or a list of text with one for each, as `NumPy` takes; it
    /// is computed first and only read. A mask of another length, another number of texts and a
    /// position out of range panic before anything changes.
    ///
    /// Cost: a copy of the whole array, one pass, however many elements are chosen.
    pub(crate) fn text_selection_store(&mut self, target: NodeId, value: NodeId) {
        let (Some(array), Some(index)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let text = Type::new(self.db, TypeKind::Str);
        let texts = self.values_type(text);
        let given_type = self.ty(value);
        let mut item = None;
        let items = if given_type == texts {
            self.borrow(value)
        } else if matches!(given_type.kind(self.db), TypeKind::List(_)) {
            let built = self.temporary(texts, value);
            let list = self.borrow(value);
            let length = self.length(&list, given_type, 0, value);
            self.text_array_of(&Place::from(built), (&list, None), length, texts, value);
            self.drop_later(built);
            Place::from(built)
        } else {
            let Some((borrowed, one)) = self.lent_text(value) else {
                return;
            };
            item = Some(borrowed);
            one
        };
        let given = self.text_array_length(&items, value);
        let Some(base) = self.changed_place(array) else {
            return;
        };
        let missing = self.optional_array_element(array).is_some();
        let values = if missing {
            base.clone().project(Projection::Field(VALUES))
        } else {
            base.clone()
        };
        let length = self.text_array_length(&values, target);
        let Some((by, masked)) = self.stored_by(index, length.clone(), target) else {
            return;
        };
        if item.is_none() {
            let count = if masked {
                self.count_set(&by, length.clone(), target)
            } else {
                let positions = self.array_of(self.int_type());
                self.length(&by, positions, 0, target)
            };
            self.one_or_each(count, given.clone(), value);
        }
        let int = self.int_type();
        let given = Place::from(self.held(int, given, value));
        let (function, arguments) = if masked {
            ("picks_where", vec![by, given])
        } else {
            let length = Place::from(self.held(int, length.clone(), target));
            ("picks_at", vec![by, length, given])
        };
        let picked = self.array_of(int);
        let Some(picks) = self.frame_call(function, Vec::new(), arguments, picked, target) else {
            return;
        };
        self.drop_later(picks);
        let made = self.temporary(texts, target);
        let whole = Place::from(made);
        self.text_array_by(&whole, length, texts, target, &mut |builder, at| {
            builder.text_or(&values, (picks, at), target, &mut |builder, pick| {
                builder.text_array_element(&items, pick, target)
            })
        });
        self.replace(values, Operand::Move(Place::from(made)), target);
        if let (true, Some(item)) = (missing, item) {
            let bits = base.project(Projection::Field(VALIDITY));
            let read = vec![Place::from(picks), item];
            self.frame_update("picked_bits", Vec::new(), (vec![bits], read), target);
        }
    }

    /// The one text `value` for a store into an array of text: the place that lends it, a
    /// `str | None`, and an array that holds a copy of it alone, an empty text for `None`. The
    /// text stays where it is, so a variable keeps it. `None` after a report.
    fn lent_text(&mut self, value: NodeId) -> Option<(Place, Place)> {
        let text = Type::new(self.db, TypeKind::Str);
        let optional = Type::new(self.db, TypeKind::Optional(text));
        let given_type = self.ty(value);
        let mut borrowed = self.borrow(value);
        if given_type != optional {
            // The temporary holds the same text, so it is never dropped.
            let lent = Place::from(self.temporary(optional, value));
            let same = self.coerce(Operand::Copy(borrowed), given_type, optional);
            self.assign(lent.clone(), same, value);
            borrowed = lent;
        }
        let texts = self.values_type(text);
        let one = self.frame_call("one_text", Vec::new(), vec![borrowed.clone()], texts, value)?;
        self.drop_later(one);
        Some((borrowed, Place::from(one)))
    }

    /// Whether the subscript `node` is one element of an array of text, with missing values or
    /// without.
    pub(crate) fn is_text_element(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Subscript
            && !self.is_selection(node)
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.is_any_text_array(value))
    }

    /// `names[index] = value`, where `target` names one element of an array of text and `value`
    /// is a `str`, or `None` where the array may hold it. The value is computed first and only
    /// read; an index out of range panics before anything changes.
    ///
    /// Cost: the text alone when it has as many bytes as the one it replaces, else a copy of the
    /// array's bytes and a pass over the elements that follow (the library's `set_text`).
    pub(crate) fn text_element_store(&mut self, target: NodeId, value: NodeId) {
        let (Some(array), Some(index)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let Some((item, one)) = self.lent_text(value) else {
            return;
        };
        let Some(base) = self.changed_place(array) else {
            return;
        };
        let missing = self.optional_array_element(array).is_some();
        let values = if missing {
            base.clone().project(Projection::Field(VALUES))
        } else {
            base.clone()
        };
        let length = self.text_array_length(&values, target);
        let position = Place::from(self.index_within(Some(length), 0, index, false));
        let changed = vec![
            values.clone().project(Projection::Field(BYTES)),
            values.project(Projection::Field(OFFSETS)),
        ];
        let read = vec![position.clone(), one.project(Projection::Field(BYTES))];
        self.frame_update("set_text", Vec::new(), (changed, read), target);
        if missing {
            let bits = base.project(Projection::Field(VALIDITY));
            let read = vec![position, item];
            self.frame_update("set_text_bit", Vec::new(), (vec![bits], read), target);
        }
    }
}
