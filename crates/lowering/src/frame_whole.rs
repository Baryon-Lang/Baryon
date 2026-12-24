//! Reducing every column of a frame (decision 0045, roadmap 3.13.35): `df.mean()` and the like,
//! a new frame of one row.
//!
//! The whole frame is one group of every row. A column of numbers with no `None` goes to the
//! library's `whole_floats` or `whole_integers`, which read it as it lies; a column of text or
//! one that may hold `None` goes the way a grouping's does ([`Builder::group_text`],
//! [`Builder::group_optional`] and [`Builder::group_distinct`]). One of numbers that may hold
//! `None` goes the way of a grouping whose rows are not sorted, with one key for every row
//! (roadmap 3.13.53). Cost: a pass or two over each column, and a sort of it for `nunique`.

use crate::builder::Builder;
use crate::frame_groups::{Groups, REDUCTIONS};
use mir::{Constant, Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Column, Float, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The call `node` of the reduction `method` on every column of `frame`, into `place`.
    /// True when `method` is one, which the checker has made sure of for every column the
    /// result has; the result leaves out the columns of text that `numeric_only=True` does.
    pub(crate) fn frame_whole(
        &mut self,
        place: &Place,
        method: &str,
        frame: NodeId,
        node: NodeId,
    ) -> bool {
        let how = (0_i128..).zip(REDUCTIONS).find(|(_, name)| *name == method);
        let Some((how, _)) = how else {
            return false;
        };
        let (Some(columns), Some(result)) = (self.frame_columns(frame), self.frame_columns(node))
        else {
            self.unsupported(node, "this reduction of a `DataFrame`");
            return true;
        };
        let source = self.borrow(frame);
        let count = self.counted_rows(frame, &source, node);
        let code = Operand::Constant(Constant::integer(self.int_type(), how));
        let code = self.held(self.int_type(), code, node);
        let positions = self.positions_type();
        let arguments = vec![Place::from(count), Place::from(code)];
        let Some(starts) = self.frame_call("every_row", Vec::new(), arguments, positions, node)
        else {
            return true;
        };
        self.drop_later(starts);
        let mut order = None;
        let mut unsorted = None;
        let mut made = Vec::with_capacity(result.len());
        for new in result {
            let found = (0_u32..)
                .zip(columns)
                .find(|(_, column)| column.name == new.name);
            let Some((position, column)) = found else {
                self.unsupported(node, "this column of a reduction");
                return true;
            };
            let values = source.clone().project(Projection::Field(position));
            let read = (values, column);
            let plain = matches!(column.element.kind(self.db), TypeKind::Primitive(_));
            let reduced = if plain && method != "nunique" {
                self.whole_column(read, code, new, node)
            } else if method != "nunique" && self.holds_optional_numbers(column) {
                let groups = match unsorted.take() {
                    Some(groups) => Some(groups),
                    None => self.one_group(count, node),
                };
                let reduced = groups
                    .as_ref()
                    .and_then(|groups| self.group_optional(groups, read, how, new, node));
                unsorted = groups;
                reduced
            } else {
                // The rows in their order, made once for the columns that need them.
                let rows = match order {
                    Some(rows) => Some(rows),
                    None => self.every_position(count, node),
                };
                order = rows;
                rows.and_then(|order| {
                    let groups = Groups {
                        order,
                        starts,
                        count,
                        gaps: false,
                        key: None,
                        firsts: false,
                    };
                    match column.element.kind(self.db) {
                        _ if method == "nunique" => self.group_distinct(&groups, read, node),
                        TypeKind::Str => self.group_text(&groups, read, how, node),
                        _ => self.group_optional(&groups, read, how, new, node),
                    }
                })
            };
            let Some(reduced) = reduced else {
                return true;
            };
            made.push(Operand::Move(reduced));
        }
        let ty = self.ty(node);
        self.assign(place.clone(), Rvalue::Aggregate(ty, made), node);
        true
    }

    /// Whether `column` holds numbers or `bool`s, any of which may be `None`.
    fn holds_optional_numbers(&self, column: &Column<'db>) -> bool {
        match column.element.kind(self.db) {
            TypeKind::Optional(element) => {
                matches!(element.kind(self.db), TypeKind::Primitive(_))
            }
            _ => false,
        }
    }

    /// The one group of all `count` rows, as a grouping that does not sort its rows makes it: each
    /// row has the key 0, and the group is known by its first row. Its three arrays are dropped
    /// when the statement ends. Cost: an array of one number for each row.
    fn one_group(&mut self, count: Local, node: NodeId) -> Option<Groups> {
        let positions = self.positions_type();
        let [key, order, starts] = ["one_key", "one_first", "one_start"].map(|function| {
            let count = vec![Place::from(count)];
            let made = self.frame_call(function, Vec::new(), count, positions, node)?;
            self.drop_later(made);
            Some(made)
        });
        Some(Groups {
            order: order?,
            starts: starts?,
            count,
            gaps: false,
            key: Some(Place::from(key?)),
            firsts: true,
        })
    }

    /// The positions of `count` rows in their order, dropped when the statement ends.
    fn every_position(&mut self, count: Local, node: NodeId) -> Option<Local> {
        let positions = self.positions_type();
        let count = vec![Place::from(count)];
        let rows = self.frame_call("row_positions", Vec::new(), count, positions, node)?;
        self.drop_later(rows);
        Some(rows)
    }

    /// The place of a new array of one value: the numbers or `bool`s of `read`, a column's
    /// place and its column, reduced the way the local `how` numbers, as the column `new` of
    /// the result. Whole numbers are reduced as `i64` where the result is whole, and otherwise
    /// as `f64`, as [`Builder::frame_agg`] reduces them.
    fn whole_column(
        &mut self,
        (values, column): (Place, &Column<'db>),
        how: Local,
        new: &Column<'db>,
        node: NodeId,
    ) -> Option<Place> {
        let is_float =
            |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Float(_)));
        let (function, through) = if is_float(column.element) || is_float(new.element) {
            let float = TypeKind::Primitive(Primitive::Float(Float::F64));
            ("whole_floats", Type::new(self.db, float))
        } else {
            ("whole_integers", self.int_type())
        };
        let values = self.converted(values, column.element, through, node);
        let array = self.array_of(through);
        let arguments = vec![values, Place::from(how)];
        let reduced = self.frame_call(function, Vec::new(), arguments, array, node)?;
        if through == new.element {
            return Some(Place::from(reduced));
        }
        self.drop_later(reduced);
        let result = self.converted_new(&Place::from(reduced), new.element, node);
        Some(Place::from(result))
    }
}
