//! `values.isin([...])` on an array (roadmap 3.13.35): a new `Array[bool, 1]`, true where an
//! element equals one of the values, built by the library's `<std>/frame_members.byn`.
//!
//! Whole numbers go to `isin_whole` as `i64`, which marks values that lie close together in an
//! array of flags; `u64`, which an `i64` cannot hold, and floats go to `isin_array`; and text
//! goes to `isin_text_list` or `isin_text_array`. An element that is `None` is in no list.

use crate::builder::Builder;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `array.isin(values)`, the call `node`, into `place`. Cost: a pass over the array, with
    /// a comparison for each of a few values or one search for each element, and a copy of the
    /// numbers whose type is a whole number other than `i64`.
    pub(crate) fn array_isin(
        &mut self,
        place: Place,
        (array, values): (NodeId, NodeId),
        node: NodeId,
    ) {
        let optional = self.optional_array_element(array);
        let ty = self.ty(array);
        let element = optional.unwrap_or_else(|| self.element(ty));
        let text = optional.map_or_else(
            || self.is_text_array(array),
            |element| matches!(element.kind(self.db), TypeKind::Str),
        );
        let listed = matches!(self.ty(values).kind(self.db), TypeKind::List(_));
        let source = self.borrow(array);
        let given = self.borrow(values);
        let column = match optional {
            Some(_) => source.clone().project(Projection::Field(VALUES)),
            None => source.clone(),
        };
        let mask = self.array_of(self.boolean_type());
        let found = if text {
            let function = if listed {
                "isin_text_list"
            } else {
                "isin_text_array"
            };
            self.frame_call(function, Vec::new(), vec![column, given], mask, node)
        } else {
            self.numbers_isin((column, element), (given, listed), mask, node)
        };
        let Some(mut found) = found else {
            return;
        };
        if optional.is_some() {
            self.drop_later(found);
            let bits = source.project(Projection::Field(VALIDITY));
            let arguments = vec![Place::from(found), bits];
            let Some(there) = self.frame_call("both", Vec::new(), arguments, mask, node) else {
                return;
            };
            found = there;
        }
        let found = Operand::Move(Place::from(found));
        self.assign(place, Rvalue::Use(found), node);
    }

    /// The new array, of type `mask`, that tells which `element`s of `column` are among
    /// `given`, a list when `listed` and otherwise an array.
    fn numbers_isin(
        &mut self,
        (column, element): (Place, Type<'db>),
        (given, listed): (Place, bool),
        mask: Type<'db>,
        node: NodeId,
    ) -> Option<mir::Local> {
        let given = if listed {
            let array = self.array_of(element);
            let made = self.frame_call("isin_values", vec![element], vec![given], array, node)?;
            self.drop_later(made);
            Place::from(made)
        } else {
            given
        };
        let whole = matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Integer(kind))
            if !matches!(kind, Integer::U64));
        if !whole {
            let arguments = vec![column, given];
            return self.frame_call("isin_array", vec![element], arguments, mask, node);
        }
        let int = self.int_type();
        let column = self.converted(column, element, int, node);
        let given = self.converted(given, element, int, node);
        self.frame_call("isin_whole", Vec::new(), vec![column, given], mask, node)
    }
}
