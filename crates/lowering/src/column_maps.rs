//! `values.map({"a": 1.0})` (roadmap 3.13.63): what a dict holds for each element of an array.
//!
//! The library's `<std>/frame_maps.byn` numbers the dict's entries and finds the number of each
//! element, -1 for one that is no key; the values are then taken at those positions as a left
//! join takes a column, so a missing one is `None`.
//!
//! `shift`, `ffill` and `bfill` of a column of text (roadmap 3.13.67) take the texts at the rows the
//! library works out, in the same way.

use crate::builder::Builder;
use mir::{Constant, Local, Operand, Place, Rvalue};
use syntax::NodeId;
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `array.map(changes)`, the call `node`, into `place`. Cost: a pass over the array with one
    /// look into a dict for each element, and one pass for the values.
    pub(crate) fn array_map(
        &mut self,
        place: Place,
        (array, changes): (NodeId, NodeId),
        node: NodeId,
    ) {
        match self.mapped(array, changes, node) {
            Some(whole) => self.assign(place, Rvalue::Use(whole), node),
            None => self.unsupported(node, "this `map` of an array"),
        }
    }

    /// The new array of `array_map`. `None` when the library is missing.
    fn mapped(&mut self, array: NodeId, changes: NodeId, node: NodeId) -> Option<Operand<'db>> {
        let (column, bits) = self.column_parts(array)?;
        let key = self.elements_of(array);
        let value = self.optional_array_element(node)?;
        let changes = self.borrow(changes);
        let positions = self.positions_type();
        let mut rows = if matches!(key.kind(self.db), TypeKind::Str) {
            let arguments = vec![column, changes.clone()];
            self.frame_call("text_entries", vec![value], arguments, positions, node)?
        } else {
            let keys = self.whole_entry_keys(&changes, (key, value), node)?;
            let column = self.whole_entries(column, key, node)?;
            self.frame_call("entries", Vec::new(), vec![column, keys], positions, node)?
        };
        self.drop_later(rows);
        if let Some(bits) = bits {
            let arguments = vec![Place::from(rows), bits];
            rows = self.frame_call("entries_there", Vec::new(), arguments, positions, node)?;
            self.drop_later(rows);
        }
        let (function, generic) = if matches!(value.kind(self.db), TypeKind::Str) {
            ("entry_texts", vec![key])
        } else {
            ("entry_values", vec![key, value])
        };
        let returns = self.values_type(value);
        let values = self.frame_call(function, generic, vec![changes], returns, node)?;
        self.drop_later(values);
        let given = Type::new(self.db, TypeKind::Optional(value));
        self.gap_column(
            Place::from(values),
            (value, given),
            &Place::from(rows),
            node,
        )
    }

    /// The new array of `array.method(...)`, the call `node`, for a column of text and `method` one of
    /// `shift`, `ffill` and `bfill`. `None` when the library is missing. Cost: one pass for the rows
    /// and one for the texts.
    pub(crate) fn text_walked(
        &mut self,
        method: &str,
        array: NodeId,
        node: NodeId,
    ) -> Option<Local> {
        let (int, positions) = (self.int_type(), self.positions_type());
        let (values, bits) = self.column_parts(array)?;
        let count = self.text_array_length(&values, node);
        let count = Place::from(self.held(int, count, node));
        let rows = if method == "shift" {
            let periods = match self.walk_given(node, 0, "periods") {
                Some(periods) => self.operand_as(periods, int),
                None => Operand::Constant(Constant::integer(int, 1)),
            };
            let periods = Place::from(self.held(int, periods, node));
            self.frame_call(
                "shifted_rows",
                Vec::new(),
                vec![count, periods],
                positions,
                node,
            )?
        } else {
            let upward = Place::from(self.held_flag(method == "bfill", node));
            let read = vec![bits.clone()?, count, upward];
            self.frame_call("nearest_rows", Vec::new(), read, positions, node)?
        };
        self.drop_later(rows);
        let text = Type::new(self.db, TypeKind::Str);
        let given = Type::new(self.db, TypeKind::Optional(text));
        let element = if bits.is_some() { given } else { text };
        let from = self.borrow(array);
        let rows = Place::from(rows);
        let whole = self.gap_column(from, (element, given), &rows, node)?;
        Some(self.held(self.ty(node), whole, node))
    }

    /// The keys of the dict `changes`, whole numbers or `bool`s, as an array of `i64`.
    fn whole_entry_keys(
        &mut self,
        changes: &Place,
        (key, value): (Type<'db>, Type<'db>),
        node: NodeId,
    ) -> Option<Place> {
        let listed = Type::new(self.db, TypeKind::List(key));
        let types = vec![key, value];
        let keys = self.frame_call("entry_keys", types, vec![changes.clone()], listed, node)?;
        self.drop_later(keys);
        let (function, generic) = if key == self.boolean_type() {
            ("bool_keys", Vec::new())
        } else {
            ("isin_values", vec![key])
        };
        let returns = self.array_of(key);
        let keys = self.frame_call(function, generic, vec![Place::from(keys)], returns, node)?;
        self.drop_later(keys);
        self.whole_entries(Place::from(keys), key, node)
    }

    /// The array `values`, whole numbers or `bool`s of type `key`, as one of `i64` where two
    /// elements are equal exactly when they were: a `u64` can be too large for an `i64`.
    fn whole_entries(&mut self, values: Place, key: Type<'db>, node: NodeId) -> Option<Place> {
        let int = self.int_type();
        if !matches!(
            key.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(Integer::U64))
        ) {
            return Some(self.converted(values, key, int, node));
        }
        let returns = self.array_of(int);
        let codes = self.frame_call("unsigned_codes", Vec::new(), vec![values], returns, node)?;
        self.drop_later(codes);
        Some(Place::from(codes))
    }
}
