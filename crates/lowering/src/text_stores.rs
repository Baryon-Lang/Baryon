//! `names[mask] = "x"`, `names[positions] = "x"` and `names[1:3] = "x"` on an array of text, with
//! missing values or without (roadmap 3.24.3).
//!
//! The elements of an array of text lie end to end, so one cannot change length in place. A
//! statement that sets many makes the array once more, in one pass, whatever their number: the
//! library's `picks_where` or `picks_at` says which new text each element takes, the bytes are
//! copied into the new array, and for missing values the library's `picked_bits` marks what is
//! there.

use crate::builder::Builder;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Local, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::{NodeId, Role};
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
        let optional = Type::new(self.db, TypeKind::Optional(text));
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
            // The text stays where it is, and the library copies it: a variable keeps it. The
            // temporary holds the same text, so it is never dropped.
            let mut borrowed = self.borrow(value);
            if given_type != optional {
                let lent = Place::from(self.temporary(optional, value));
                let same = self.coerce(Operand::Copy(borrowed), given_type, optional);
                self.assign(lent.clone(), same, value);
                borrowed = lent;
            }
            item = Some(borrowed.clone());
            let Some(one) = self.frame_call("one_text", Vec::new(), vec![borrowed], texts, value)
            else {
                return;
            };
            self.drop_later(one);
            Place::from(one)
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
            builder.picked_text((&values, &items), (picks, at), target)
        });
        self.replace(values, Operand::Move(Place::from(made)), target);
        if let (true, Some(item)) = (missing, item) {
            let bits = base.project(Projection::Field(VALIDITY));
            let read = vec![Place::from(picks), item];
            self.frame_update("picked_bits", Vec::new(), (vec![bits], read), target);
        }
    }
    /// The text that element `at` holds after the store: the one of `items` that `picks` names,
    /// or, where it says -1, its own in `values`. A `str` that borrows the bytes of either.
    fn picked_text(
        &mut self,
        (values, items): (&Place, &Place),
        (picks, at): (Local, Local),
        node: NodeId,
    ) -> Place {
        let text = Place::from(self.temporary(Type::new(self.db, TypeKind::Str), node));
        let pick = self.temporary(self.int_type(), node);
        let read = Place::from(picks).project(Projection::Index(vec![at]));
        self.assign(Place::from(pick), Rvalue::Use(Operand::Copy(read)), node);
        let (new, same, join) = (self.new_block(), self.new_block(), self.new_block());
        let picked = self.at_least_zero(pick, node);
        self.branch(picked, (new, same), node);
        for (block, array, index) in [(new, items, pick), (same, values, at)] {
            self.start(block);
            let element = self.text_array_element(array, index, node);
            self.assign(text.clone(), Rvalue::Use(Operand::Copy(element)), node);
            self.terminate(TerminatorKind::Goto(join), node);
        }
        self.start(join);
        text
    }
}
