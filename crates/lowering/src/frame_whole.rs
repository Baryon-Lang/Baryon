//! Reducing every column of a frame (decision 0045, roadmap 3.13.35): `df.mean()` and the like,
//! a new frame of one row.
//!
//! The whole frame is one group of every row. A column of numbers with no `None` goes to the
//! library's `whole_floats` or `whole_integers`, which read it as it lies, and one of numbers that
//! may hold `None` to `whole_gap_floats` or `whole_gap_integers`, which read its validity bitmap
//! beside it (roadmap 3.13.53). A column of text goes the way a grouping's does
//! ([`Builder::group_text`] and [`Builder::group_optional`]), and so does every column for
//! `nunique` ([`Builder::group_distinct`]). Cost: a pass or two over each column, and a sort of
//! it for `nunique`.

use crate::builder::Builder;
use crate::frame_groups::{Groups, REDUCTIONS};
use crate::optional_arrays::{VALIDITY, VALUES};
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
            } else if let Some(element) = self.optional_number(column, method) {
                self.whole_gaps((read.0, element), (how, code, count), new, node)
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
                        share: None,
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

    /// The positions of `count` rows in their order, dropped when the statement ends.
    fn every_position(&mut self, count: Local, node: NodeId) -> Option<Local> {
        let positions = self.positions_type();
        let count = vec![Place::from(count)];
        let rows = self.frame_call("row_positions", Vec::new(), count, positions, node)?;
        self.drop_later(rows);
        Some(rows)
    }

    /// The type of the numbers or `bool`s of `column` when any of them may be `None` and the
    /// library's `whole_gap_floats` and `whole_gap_integers` give their reduction `method`.
    fn optional_number(&self, column: &Column<'db>, method: &str) -> Option<Type<'db>> {
        match *column.element.kind(self.db) {
            TypeKind::Optional(element) if method != "nunique" => {
                matches!(element.kind(self.db), TypeKind::Primitive(_)).then_some(element)
            }
            _ => None,
        }
    }

    /// [`Builder::whole_column`] for the column stored at `stored`, `element`s that may be `None`,
    /// of a frame of `count` rows. `how` is the reduction's number, and `code` the local that holds
    /// it. The one value is `None` when no row has any and `new` may hold it, as for `min`.
    fn whole_gaps(
        &mut self,
        (stored, element): (Place, Type<'db>),
        (how, code, count): (i128, Local, Local),
        new: &Column<'db>,
        node: NodeId,
    ) -> Option<Place> {
        let given = match *new.element.kind(self.db) {
            TypeKind::Optional(given) => given,
            _ => new.element,
        };
        let is_float =
            |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Float(_)));
        let values = stored.clone().project(Projection::Field(VALUES));
        let bits = stored.project(Projection::Field(VALIDITY));
        let floats = is_float(element) || is_float(given);
        let through = match (floats, how) {
            (true, _) => self.float_type(),
            (false, 5) => self.int_type(),
            (false, _) => self.whole_through(element),
        };
        let (function, arguments, types) = if how == 5 && !floats {
            let arguments = vec![bits.clone(), Place::from(count)];
            ("whole_gap_count", arguments, Vec::new())
        } else {
            let (function, types) = if floats {
                ("whole_gap_floats", Vec::new())
            } else {
                ("whole_gap_integers", vec![through])
            };
            let values = self.converted(values, element, through, node);
            (
                function,
                vec![values, bits.clone(), Place::from(code)],
                types,
            )
        };
        let array = self.array_of(through);
        let mut reduced = self.frame_call(function, types, arguments, array, node)?;
        if through != given {
            self.drop_later(reduced);
            reduced = self.converted_new(&Place::from(reduced), given, node);
        }
        if given == new.element {
            return Some(Place::from(reduced));
        }
        let bitmap = self.bitmap_type();
        let arguments = vec![bits, Place::from(count)];
        let marks = self.frame_call("whole_gap_bits", Vec::new(), arguments, bitmap, node)?;
        match self.with_bits(given, reduced, marks, node) {
            Operand::Move(column) => Some(column),
            _ => None,
        }
    }

    /// The place of a new array of one value: the numbers or `bool`s of `read`, a column's
    /// place and its column, reduced the way the local `how` numbers, as the column `new` of
    /// the result. Whole numbers are reduced as [`Builder::whole_through`] says where the result
    /// is whole, and otherwise as `f64`, as [`Builder::frame_agg`] reduces them.
    fn whole_column(
        &mut self,
        (values, column): (Place, &Column<'db>),
        how: Local,
        new: &Column<'db>,
        node: NodeId,
    ) -> Option<Place> {
        let is_float =
            |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Float(_)));
        let (function, through, types) = if is_float(column.element) || is_float(new.element) {
            let float = TypeKind::Primitive(Primitive::Float(Float::F64));
            ("whole_floats", Type::new(self.db, float), Vec::new())
        } else {
            let through = self.whole_through(column.element);
            ("whole_integers", through, vec![through])
        };
        let values = self.converted(values, column.element, through, node);
        let array = self.array_of(through);
        let arguments = vec![values, Place::from(how)];
        let reduced = self.frame_call(function, types, arguments, array, node)?;
        if through == new.element {
            return Some(Place::from(reduced));
        }
        self.drop_later(reduced);
        let result = self.converted_new(&Place::from(reduced), new.element, node);
        Some(Place::from(result))
    }
}
