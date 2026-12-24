//! New arrays of text made of the elements of another: `names[mask]`, `names[order]`,
//! `names[1:3]`, `dropna()` and `fillna(value)`, and the columns of text of a frame that is
//! filtered, sorted or joined (roadmap 3.24.6).
//!
//! The library copies the elements of an array of numbers. An array of text holds its elements
//! end to end, and written in Baryon the same loop would first copy each element into a list,
//! one allocation each. Compiled code copies the bytes from the one array into the other
//! instead, in the two passes of [`Builder::text_array_by`].

use crate::builder::Builder;
use mir::{Local, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// The new array of text, stored as `returns`, that the call of `name` with `arguments`
    /// gives, where `name` is one of these:
    ///
    /// - `text_taken` of a text array and positions: the elements there, in that order. A
    ///   position outside the array panics.
    /// - `text_masked` of a text array and a mask as long: the elements where it is `True`.
    /// - `text_present` of the values and the validity bitmap of an array with missing values:
    ///   the texts that are there.
    /// - `text_filled` of the same and a `str`: every text, with the `str` for each `None`.
    ///
    /// The caller owns the array. `None` after a report that the library is missing.
    ///
    /// Cost: two passes over the elements chosen, and 8 bytes for each of them but in
    /// `text_taken`, for its position.
    pub(crate) fn text_choice(
        &mut self,
        name: &str,
        arguments: &[Place],
        returns: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let (finder, given) = match name {
            "text_taken" => {
                let [texts, positions] = arguments else {
                    return None;
                };
                return Some(self.text_taken(texts, positions, returns, node));
            }
            "text_masked" => ("mask_positions", vec![arguments.get(1)?.clone()]),
            "text_present" | "text_filled" => {
                let count = self.text_array_length(arguments.first()?, node);
                let count = Place::from(self.held(self.int_type(), count, node));
                let finder = if name == "text_filled" {
                    "gap_picks"
                } else {
                    "present_positions"
                };
                (finder, vec![arguments.get(1)?.clone(), count])
            }
            _ => return None,
        };
        let texts = arguments.first()?;
        let positions = self.array_of(self.int_type());
        let found = self.frame_call(finder, Vec::new(), given, positions, node)?;
        self.drop_later(found);
        let Some(value) = arguments.get(2) else {
            return Some(self.text_taken(texts, &Place::from(found), returns, node));
        };
        let length = self.text_array_length(texts, node);
        let made = self.temporary(returns, node);
        self.text_array_by(
            &Place::from(made),
            length,
            returns,
            node,
            &mut |builder, at| builder.text_or(texts, (found, at), node, &mut |_, _| value.clone()),
        );
        Some(made)
    }

    /// A new array of the elements of the text array at `texts` that stand at `positions`, in
    /// that order. A position outside the array panics.
    fn text_taken(
        &mut self,
        texts: &Place,
        positions: &Place,
        returns: Type<'db>,
        node: NodeId,
    ) -> Local {
        let count = self.text_array_length(texts, node);
        let list = self.array_of(self.int_type());
        let length = self.length(positions, list, 0, node);
        let made = self.temporary(returns, node);
        self.text_array_by(
            &Place::from(made),
            length,
            returns,
            node,
            &mut |builder, at| {
                let position = builder.chosen_position(positions, &[at], &count, node);
                builder.text_array_element(texts, position, node)
            },
        );
        made
    }

    /// The text of element `at` in a new array: what `new` finds for the number that `picks`
    /// holds for it, or, where that is -1, the element of the text array at `texts`. A `str`
    /// that borrows its bytes and is never dropped.
    pub(crate) fn text_or(
        &mut self,
        texts: &Place,
        (picks, at): (Local, Local),
        node: NodeId,
        new: &mut dyn FnMut(&mut Self, Local) -> Place,
    ) -> Place {
        let text = Place::from(self.temporary(Type::new(self.db, TypeKind::Str), node));
        let pick = self.temporary(self.int_type(), node);
        let read = Place::from(picks).project(Projection::Index(vec![at]));
        self.assign(Place::from(pick), Rvalue::Use(Operand::Copy(read)), node);
        let (other, same, join) = (self.new_block(), self.new_block(), self.new_block());
        let picked = self.at_least_zero(pick, node);
        self.branch(picked, (other, same), node);
        self.start(other);
        let found = new(self, pick);
        self.assign(text.clone(), Rvalue::Use(Operand::Copy(found)), node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(same);
        let own = self.text_array_element(texts, at, node);
        self.assign(text.clone(), Rvalue::Use(Operand::Copy(own)), node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
        text
    }
}
