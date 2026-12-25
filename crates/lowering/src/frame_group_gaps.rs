//! The reductions of `agg` of a column that may hold `None` when the rows of a frame are grouped
//! without a sort (decision 0045, roadmap 3.13.44).
//!
//! The library's one-pass reductions of `<std>/frame_sums.byn` leave a NaN out of its group, so a
//! column of floats, or one of whole numbers whose result is a float, is reduced as a copy with
//! NaN in place of each `None`. Whole numbers whose result is a whole number go through
//! `keyed_present_integers`, which reads the validity bitmap. Both are in `<std>/frame_gaps.byn`.

use crate::builder::Builder;
use crate::frame_groups::Groups;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Constant, Operand, Place, Projection};
use syntax::NodeId;
use types::{Column, Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The place of a new column holding one value for each group of `groups`, which were made
    /// without a sort: the values of the column stored at `stored`, `element`s or `None`, reduced
    /// the way `how` numbers, as the column `new` of the result. A text is only counted. `None`
    /// after a report. Cost: a copy of the column and one pass over the rows, on every core.
    pub(crate) fn unsorted_optional(
        &mut self,
        groups: &Groups,
        (stored, element): (Place, Type<'db>),
        how: i128,
        new: &Column<'db>,
        node: NodeId,
    ) -> Option<Place> {
        let key = groups.key.clone()?;
        let bits = stored.clone().project(Projection::Field(VALIDITY));
        let given = match new.element.kind(self.db) {
            &TypeKind::Optional(given) => given,
            _ => new.element,
        };
        let is_float =
            |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Float(_)));
        let reduced = if is_float(element) || is_float(given) {
            let read = Column {
                name: new.name.clone(),
                element: self.float_type(),
            };
            let plain = Column {
                name: new.name.clone(),
                element: given,
            };
            let values = self.nan_for_gaps(&stored, element, node)?;
            self.group_column(groups, (values, &read), how, &plain, node)?
        } else {
            let int = self.int_type();
            // A count reads no value, so a text is counted by the key's numbers.
            let through = if how == 5 {
                int
            } else {
                self.whole_through(element)
            };
            let values = if how == 5 {
                key.clone()
            } else {
                let values = stored.project(Projection::Field(VALUES));
                self.converted(values, element, through, node)
            };
            let code = Operand::Constant(Constant::integer(int, how));
            let code = self.held(int, code, node);
            let arguments = vec![
                values,
                bits.clone(),
                key.clone(),
                Place::from(groups.order),
                Place::from(groups.starts),
                Place::from(code),
            ];
            let array = self.array_of(through);
            let function = "keyed_present_integers";
            let reduced = self.frame_call(function, vec![through], arguments, array, node)?;
            if given == through {
                Place::from(reduced)
            } else {
                self.drop_later(reduced);
                Place::from(self.converted_new(&Place::from(reduced), given, node))
            }
        };
        if given == new.element {
            return Some(reduced);
        }
        let bytes = self.array_of(Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U8)),
        ));
        let arguments = vec![
            bits,
            key,
            Place::from(groups.order),
            Place::from(groups.starts),
        ];
        let marks = self.frame_call("groups_with_value", Vec::new(), arguments, bytes, node)?;
        match self.with_bits(given, reduced.local, marks, node) {
            Operand::Move(column) => Some(column),
            _ => None,
        }
    }

    /// The place of a copy as `f64` of the column stored at `stored`, whose elements are
    /// `element`s, numbers or `bool`s, or `None`, with NaN in place of each `None`. It is dropped
    /// when the statement ends. `None` after a report.
    pub(crate) fn nan_for_gaps(
        &mut self,
        stored: &Place,
        element: Type<'db>,
        node: NodeId,
    ) -> Option<Place> {
        let float = self.float_type();
        let values = stored.clone().project(Projection::Field(VALUES));
        let values = self.converted(values, element, float, node);
        let bits = stored.clone().project(Projection::Field(VALIDITY));
        let array = self.array_of(float);
        let filled = self.frame_call("gaps_as_nan", Vec::new(), vec![values, bits], array, node)?;
        self.drop_later(filled);
        Some(Place::from(filled))
    }
}
