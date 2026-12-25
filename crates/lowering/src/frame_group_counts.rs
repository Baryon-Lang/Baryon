//! The reductions of `agg` that count rather than combine (decision 0045, roadmap 3.13.17):
//! `size`, the number of rows of each group, and `nunique`, the number of different values
//! a group holds in a column, with `None` and NaN left out, as pandas counts them.
//!
//! Both read any column, whatever it holds, and give a column of `i64`. `size` needs only
//! the groups. `nunique` counts each group's values on their own, in the library's
//! `different_floats` and `different_integers` (roadmap 3.13.33).

use crate::builder::Builder;
use crate::frame_groups::Groups;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Constant, Operand, Place, Projection};
use syntax::NodeId;
use types::{Column, Float, Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The place of a new array holding the number of rows of each group of `groups`, the
    /// `size` of `agg`: every row counts, one whose value is `None` or NaN too. The library's
    /// `group_integers` counts the rows of each group for any column, here the rows'
    /// positions, and `keyed_integers`, where the rows are not sorted, for the key itself.
    /// Cost: one pass over the groups, or over the rows.
    pub(crate) fn group_sizes(&mut self, groups: &Groups, node: NodeId) -> Option<Place> {
        let int = self.int_type();
        let positions = self.positions_type();
        let how = Operand::Constant(Constant::integer(int, 5));
        let how = self.held(int, how, node);
        let (function, mut arguments) = match &groups.key {
            Some(key) if groups.firsts => ("keyed_integers", vec![key.clone(), key.clone()]),
            _ => {
                let count = vec![Place::from(groups.count)];
                let rows = self.frame_call("row_positions", Vec::new(), count, positions, node)?;
                self.drop_later(rows);
                ("group_integers", vec![Place::from(rows)])
            }
        };
        arguments.extend([
            Place::from(groups.order),
            Place::from(groups.starts),
            Place::from(how),
        ]);
        let sizes = self.frame_call(function, Vec::new(), arguments, positions, node)?;
        Some(Place::from(sizes))
    }

    /// The place of a new array holding how many different values each group of `groups`
    /// holds in `read`, a column's place and its column: the `nunique` of `agg`. A `None`
    /// leaves its group first, as for any reduction of a column that may hold `None`, and
    /// the library skips a NaN. Text is counted by the whole numbers `text_numbers` gives it, a
    /// `bool` as 0 or 1, a `u64` by its number among the column's sorted values
    /// ([`Builder::key_ids`]), and any other column as `f64` or `i64`, which tell the values of
    /// every shorter type apart. Cost: a few passes over the rows, on every core, and a copy of
    /// the column; for `u64` a sort of the column too.
    pub(crate) fn group_distinct(
        &mut self,
        groups: &Groups,
        (stored, column): (Place, &Column<'db>),
        node: NodeId,
    ) -> Option<Place> {
        let int = self.int_type();
        let (values, element, there) = match column.element.kind(self.db) {
            // Only floats are counted here without a sort (`needs_no_sort`).
            TypeKind::Optional(element) if groups.firsts => {
                let float = self.float_type();
                (self.nan_for_gaps(&stored, *element, node)?, float, None)
            }
            TypeKind::Optional(element) => {
                let bits = stored.clone().project(Projection::Field(VALIDITY));
                let there = self.present_groups(groups, bits, node)?;
                let values = stored.project(Projection::Field(VALUES));
                (values, *element, Some(there))
            }
            _ => (stored, column.element, None),
        };
        let groups = there.as_ref().unwrap_or(groups);
        let (function, through) = match element.kind(self.db) {
            TypeKind::Primitive(Primitive::Float(_)) => {
                let float = TypeKind::Primitive(Primitive::Float(Float::F64));
                ("different_floats", Type::new(self.db, float))
            }
            _ => ("different_integers", int),
        };
        let values = match element.kind(self.db) {
            TypeKind::Str => self.text_numbers(values, false, node)?,
            // No signed number tells every `u64` apart, so the values are numbered by a sort.
            TypeKind::Primitive(Primitive::Integer(Integer::U64)) => {
                self.key_ids(&[(values, element)], node)?
            }
            _ => self.converted(values, element, through, node),
        };
        let arguments = self.side_by_side(groups, values, node);
        let positions = self.positions_type();
        let counts = self.frame_call(function, Vec::new(), arguments, positions, node)?;
        Some(Place::from(counts))
    }

    /// The arguments of the library's `group_medians`, `different_floats` and
    /// `different_integers`, which put the values of each group side by side: the column
    /// `values`, the key column, the rows and the starts of `groups`, and whether the groups were
    /// made without a sort. The library reads the key only then, so sorted groups give their
    /// rows in its place.
    pub(crate) fn side_by_side(
        &mut self,
        groups: &Groups,
        values: Place,
        node: NodeId,
    ) -> Vec<Place> {
        let order = Place::from(groups.order);
        let key = groups.key.clone().filter(|_| groups.firsts);
        vec![
            values,
            key.unwrap_or_else(|| order.clone()),
            order,
            Place::from(groups.starts),
            Place::from(self.held_flag(groups.firsts, node)),
        ]
    }

    /// The groups of `groups` without the rows whose validity bit in `bits` is clear: the
    /// rows where a column is `None` leave the groups (the library's `present_rows` and
    /// `present_starts`), so a group may be left with no rows. Cost: two passes over the
    /// rows.
    pub(crate) fn present_groups(
        &mut self,
        groups: &Groups,
        bits: Place,
        node: NodeId,
    ) -> Option<Groups> {
        let positions = self.positions_type();
        let arguments = vec![bits.clone(), Place::from(groups.order)];
        let order = self.frame_call("present_rows", Vec::new(), arguments, positions, node)?;
        self.drop_later(order);
        let arguments = vec![bits, Place::from(groups.order), Place::from(groups.starts)];
        let starts = self.frame_call("present_starts", Vec::new(), arguments, positions, node)?;
        self.drop_later(starts);
        Some(Groups {
            order,
            starts,
            count: groups.count,
            gaps: true,
            key: None,
            firsts: false,
            share: groups.share.clone(),
        })
    }
}
