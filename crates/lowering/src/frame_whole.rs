//! Reducing every column of a frame (decision 0045, roadmap 3.13.35): `df.mean()` and the like,
//! a new frame of one row.
//!
//! The whole frame is one group of every row. A column of numbers with no `None` is read in its own
//! type, by the library's `whole_sums` and its neighbours or by the loops of `a.sum()` and the like
//! ([`Builder::plain_whole`], roadmap 3.13.54). One of numbers that may hold `None` goes to
//! `whole_gap_floats` or `whole_gap_integers`, which read its validity bitmap beside it (roadmap
//! 3.13.53). A column of text goes the way a grouping's does ([`Builder::group_text`] and
//! [`Builder::group_optional`]), and so does every column for `nunique`
//! ([`Builder::group_distinct`]). Cost: a pass or two over each column, and a sort of it for
//! `nunique`.

use crate::builder::Builder;
use crate::frame_groups::{Groups, REDUCTIONS};
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Constant, Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Column, Primitive, Type, TypeKind};

/// The places in [`REDUCTIONS`] of the reductions told apart here.
const SUM: i128 = 0;
/// `min`, see [`SUM`].
const MIN: i128 = 1;
/// `max`, see [`SUM`].
const MAX: i128 = 2;
/// `count`, see [`SUM`].
const COUNT: i128 = 5;
/// `mean`, see [`SUM`].
const MEAN: i128 = 6;
/// `median`, see [`SUM`].
const MEDIAN: i128 = 9;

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
                self.whole_column(read, (code, how), new, node)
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
    /// place and its column, reduced the way `how` numbers, in the local that holds it and as
    /// the number itself, as the column `new` of the result.
    ///
    /// The column is read in its own type, so none is copied (roadmap 3.13.54): integers and
    /// `bool`s by [`plain_whole`](Self::plain_whole), floats by the library, which leaves out
    /// each NaN. Only a median goes through a copy, which it puts partly in order.
    fn whole_column(
        &mut self,
        (values, column): (Place, &Column<'db>),
        (code, how): (Local, i128),
        new: &Column<'db>,
        node: NodeId,
    ) -> Option<Place> {
        let (element, float) = (column.element, self.float_type());
        let is_float = self.is_float(element);
        let (function, types, arguments, returns) = match how {
            MEDIAN => {
                let values = self.converted(values, element, float, node);
                ("whole_median", Vec::new(), vec![values], float)
            }
            MIN | MAX if is_float || element == self.int_type() => {
                let smallest = self.held_flag(how == MIN, node);
                let arguments = vec![values, Place::from(smallest)];
                if is_float {
                    ("whole_extreme", vec![element], arguments, element)
                } else {
                    ("whole_integer_extreme", Vec::new(), arguments, element)
                }
            }
            _ if !is_float => return self.plain_whole((values, element), how, new.element, node),
            COUNT => ("whole_count", vec![element], vec![values], self.int_type()),
            _ => {
                let short = element != float;
                let function = if short {
                    "whole_short_sums"
                } else {
                    "whole_sums"
                };
                let arguments = vec![values, Place::from(code)];
                (function, Vec::new(), arguments, float)
            }
        };
        let array = self.array_of(returns);
        let reduced = self.frame_call(function, types, arguments, array, node)?;
        if returns == new.element {
            return Some(Place::from(reduced));
        }
        self.drop_later(reduced);
        let result = self.converted_new(&Place::from(reduced), new.element, node);
        Some(Place::from(result))
    }

    /// [`whole_column`](Self::whole_column) of the integers or `bool`s at `values`, of type
    /// `element`, as an array of one `to`: every reduction but the median.
    ///
    /// The sum, `min` and `max` are those of `a.sum()`, `a.min()` and `a.max()`, and the count is
    /// the length. The mean, `var` and `std` add 64-bit floats in the pairwise tree, as pandas
    /// does, each element converted as it is added, or give the same bits by a sum of whole
    /// numbers ([`is_short`](Self::is_short)). Cost: a pass over the column, and a second
    /// for `var` and `std`.
    fn plain_whole(
        &mut self,
        (values, element): (Place, Type<'db>),
        how: i128,
        to: Type<'db>,
        node: NodeId,
    ) -> Option<Place> {
        let (int, float, ty) = (self.int_type(), self.float_type(), self.array_of(element));
        let count = self.temporary(int, node);
        self.assign(Place::from(count), Rvalue::Length(values.clone(), 0), node);
        let reduced = match how {
            SUM => {
                let total = self.temporary(to, node);
                self.sum_of(Place::from(total), (&values, ty, to), node);
                total
            }
            MIN | MAX if element == self.boolean_type() => {
                // The smallest of some `bool`s is `True` when all are, the largest when any is.
                let found = self.temporary(element, node);
                self.truth_of(Place::from(found), how == MIN, (&values, ty), node);
                found
            }
            MIN | MAX => {
                let best = self.temporary(element, node);
                self.extreme_in(Place::from(best), how == MIN, (values, ty), node);
                best
            }
            COUNT => count,
            _ => {
                let total = self.temporary(float, node);
                let result = self.array_of(float);
                if self.is_short(element) {
                    // The floats would add up without rounding: 2³⁷ such numbers, 256 GiB, give at
                    // most 2⁵³, up to which every whole number is an `f64`.
                    self.sum_of(Place::from(total), (&values, ty, float), node);
                } else {
                    let floats = self.as_floats(&values, element, float)?;
                    self.expression_total(total, (floats, result), node);
                }
                let known = vec![Place::from(total), Place::from(count)];
                let mean = self.frame_call("whole_mean", Vec::new(), known, result, node)?;
                if how == MEAN {
                    return Some(Place::from(mean));
                }
                self.drop_later(mean);
                let first = self.zero_index(node);
                let first = Place::from(mean).project(Projection::Index(vec![first]));
                let mean = self.held(float, Operand::Copy(first), node);
                self.sum_of_squares(total, (&values, result), mean, node);
                let how = Operand::Constant(Constant::integer(int, how));
                let how = self.held(int, how, node);
                let known = vec![Place::from(total), Place::from(count), Place::from(how)];
                let spread = self.frame_call("whole_spread", Vec::new(), known, result, node)?;
                return Some(Place::from(spread));
            }
        };
        let new = self.temporary(self.array_of(to), node);
        let one = Operand::Constant(Constant::integer(int, 1));
        self.assign(
            Place::from(new),
            Rvalue::NewArray(self.array_of(to), vec![one]),
            node,
        );
        let first = self.zero_index(node);
        let first = Place::from(new).project(Projection::Index(vec![first]));
        let from = self.local_type(reduced);
        let value = self.coerce(Operand::Copy(Place::from(reduced)), from, to);
        self.assign(first, value, node);
        Some(Place::from(new))
    }
}
