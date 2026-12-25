//! `cut` and `qcut` with `labels=False` (roadmap 3.13.71): the number of the interval each value of
//! a column lies in.
//!
//! The library's `<std>/frame_bins.byn` finds the edges of the intervals and numbers the values, -1
//! for one in no interval, which the validity bitmap then marks as `None`.

use crate::builder::Builder;
use mir::{Operand, Place, Rvalue};
use syntax::NodeId;
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The call `node` of `name`, `cut` or `qcut`, into `place`. Cost: a pass over the column with
    /// a binary search among the edges for each value, and for `qcut` a copy and a sort of it.
    pub(crate) fn frame_bins(&mut self, place: Place, name: &str, node: NodeId) {
        match self.binned(name, node) {
            Some(whole) => self.assign(place, Rvalue::Use(whole), node),
            None => self.unsupported(node, "this `cut` of a column"),
        }
    }

    /// The new array of [`Builder::frame_bins`]. `None` when the library is missing.
    fn binned(&mut self, name: &str, node: NodeId) -> Option<Operand<'db>> {
        let cut = name == "cut";
        let float = self.float_type();
        let line = self.array_of(float);
        let given = self.walk_given(node, 0, "x")?;
        let values = self.column_floats(given, node)?;
        let right = !cut || self.walk_flag(node, (2, "right"), true);
        let right = Place::from(self.held_flag(right, node));
        let parts = self.walk_given(node, 1, if cut { "bins" } else { "q" })?;
        let mut edges = match *self.ty(parts).kind(self.db) {
            TypeKind::List(element) => {
                let read = vec![self.borrow(parts)];
                let function = if element == float {
                    "listed_edges"
                } else {
                    "listed_whole_edges"
                };
                let made = self.frame_call(function, Vec::new(), read, line, node)?;
                self.drop_later(made);
                Place::from(made)
            }
            TypeKind::Array { element, .. } => {
                let array = self.borrow(parts);
                self.converted(array, element, float, node)
            }
            _ => {
                let int = self.int_type();
                let count = self.operand_as(parts, int);
                let count = Place::from(self.held(int, count, node));
                let (function, read) = if cut {
                    ("even_edges", vec![values.clone(), count, right.clone()])
                } else {
                    ("even_shares", vec![count])
                };
                let made = self.frame_call(function, Vec::new(), read, line, node)?;
                self.drop_later(made);
                Place::from(made)
            }
        };
        let drop = self
            .keyword_of(node, "duplicates")
            .is_some_and(|word| self.written_text(word) == "drop");
        let drop = Place::from(self.held_flag(drop, node));
        if !cut {
            let read = vec![values.clone(), edges, drop.clone()];
            let made = self.frame_call("share_edges", Vec::new(), read, line, node)?;
            self.drop_later(made);
            edges = Place::from(made);
        }
        let lowest = !cut
            || self
                .keyword_of(node, "include_lowest")
                .is_some_and(|flag| self.text_of(flag) == "True");
        let lowest = Place::from(self.held_flag(lowest, node));
        let positions = self.positions_type();
        let read = vec![values, edges, right, lowest, drop];
        let numbers = self.frame_call("bin_numbers", Vec::new(), read, positions, node)?;
        self.drop_later(numbers);
        let numbers = vec![Place::from(numbers)];
        let shown = self.frame_call(
            "numbers_shown",
            Vec::new(),
            numbers.clone(),
            positions,
            node,
        )?;
        let bytes = self.bitmap_type();
        let bits = self.frame_call("gap_bits", Vec::new(), numbers, bytes, node)?;
        let whole = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        Some(self.with_bits(whole, shown, bits, node))
    }
}
