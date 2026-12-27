//! `transform` of a grouping, `df.groupby("key")["a"].transform("sum")`: a column in the frame's
//! order that gives each row its group's reduction (decision 0045, roadmap 3.13.46).
//!
//! The groups are reduced as `agg` reduces them ([`frame_groups`](crate::frame_groups)), without
//! sorting the rows where the reduction allows it, and the library's `keyed_rows_of` then gives
//! each row the value of its key's group. Where the rows are sorted, `spread_groups` does it by
//! their order. Cost: what the same `agg` costs, and one pass over the rows on every core, or on
//! one after a sort.

use crate::builder::Builder;
use crate::frame_groups::REDUCTIONS;
use mir::{Local, Place, Projection};
use syntax::NodeId;
use types::{Column, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The new array that the call `node` of `transform` on a grouping of the frame `frame` gives.
    /// `None` when the library is missing.
    pub(crate) fn group_transformed(&mut self, frame: NodeId, node: NodeId) -> Option<Local> {
        let columns = self.frame_columns(frame)?;
        let source = self.borrow(frame);
        let mut keys = self.grouped_keys(columns, &source, node)?;
        let count = self.counted_rows(frame, &source, node);
        let (position, column) = self.grouped_column(columns, node)?;
        let how = self.transform_reduction(node)?;
        let unsorted = self.needs_no_sort(columns, &[(node, column.name.clone(), how)]);
        let numbers = Column {
            name: String::new(),
            element: self.int_type(),
        };
        if unsorted
            && let [(key, column)] = keys.as_slice()
            && matches!(
                column.element.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(_))
            )
        {
            // The reduction and `keyed_rows_of` would each number keys that lie far apart.
            let key = self.converted(key.clone(), column.element, numbers.element, node);
            let key = self.numbered_keys("group_numbers", (key, false), node)?;
            keys = vec![(key, &numbers)];
        }
        let groups = self.groups(count, &keys, unsorted, node)?;
        let given = self.element(self.ty(node));
        let stored = source.project(Projection::Field(position));
        // A column that may hold `None` is read as pandas's column with NaN.
        let (values, element) = match *column.element.kind(self.db) {
            TypeKind::Optional(element) => {
                let filled = self.nan_for_gaps(&stored, element, node)?;
                (filled, self.float_type())
            }
            _ => (stored, column.element),
        };
        let read = Column {
            name: column.name.clone(),
            element,
        };
        let reduced = self.transformed_type(&read, how, given);
        let new = Column {
            name: column.name.clone(),
            element: reduced,
        };
        let made = match how {
            10 => self.group_sizes(&groups, node)?,
            11 => self.group_distinct(&groups, (values, &read), node)?,
            _ => self.group_column(&groups, (values, &read), how, &new, node)?,
        };
        self.drop_later(made.local);
        let made = self.converted(made, reduced, given, node);
        let missing = self.missing_value(given, node);
        let (order, starts) = (Place::from(groups.order), Place::from(groups.starts));
        let (function, read) = if let Some(key) = groups.key.filter(|_| unsorted) {
            ("keyed_rows_of", vec![made, key, order, starts, missing])
        } else {
            let count = Place::from(count);
            ("spread_groups", vec![made, order, starts, count, missing])
        };
        let result = self.array_of(given);
        self.frame_call(function, vec![given], read, result, node)
    }

    /// The number in [`REDUCTIONS`] of the reduction the call `node` of `transform` names.
    fn transform_reduction(&self, node: NodeId) -> Option<i128> {
        let how = self.written_text(self.walk_given(node, 0, "func")?);
        let how = REDUCTIONS.iter().position(|name| *name == how)?;
        i128::try_from(how).ok()
    }

    /// The type `agg` gives the reduction `how` of `column`, when the whole call gives `given`s:
    /// `given`, unless a key that may be missing made the result a column of floats.
    fn transformed_type(&self, column: &Column<'db>, how: i128, given: Type<'db>) -> Type<'db> {
        let is_float =
            |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Float(_)));
        let counted = matches!(how, 5 | 10 | 11);
        if is_float(given) && (counted || (matches!(how, 0..=4 | 12) && !is_float(column.element)))
        {
            return if counted {
                self.int_type()
            } else if matches!(how, 0 | 12) {
                self.whole_through(column.element)
            } else {
                column.element
            };
        }
        given
    }
}
