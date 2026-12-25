//! The joins that keep rows without a partner (decision 0045, roadmap 3.13.8):
//! `left.merge(right, on=..., how="left")`, `"right"` and `"outer"`, and
//! those that keep only such rows, `"left_anti"` and `"right_anti"`.
//!
//! [`Builder::frame_merge`] lists the pairs of rows with the library's `matched_rows`
//! (`<std>/frame_lookup.byn`), or for an outer join with its `outer_pairs`
//! (`<std>/frame_outer.byn`, decision 0038), with -1 for the frame that has no row for a pair.
//! This module builds the columns that such pairs need: a column of the frame that may have no
//! row becomes one that may hold `None`, or NaN when it has a unit ([`Builder::gap_column`]), and a
//! key of an outer join takes its value from whichever frame has the row
//! ([`Builder::either_key`]).

use crate::builder::Builder;
use crate::frame_joins::text_parts;
use crate::optional_arrays::{VALIDITY, VALUES};
use crate::text_arrays::{BYTES, OFFSETS};
use mir::{Argument, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Column, Integer, Primitive, Type, TypeKind};

/// The join `how=` names, by the number the library's `matched_rows` knows it by.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Join {
    /// Rows with a partner only.
    Inner = 0,
    /// Every row of the left frame.
    Left = 1,
    /// Every row of the right frame.
    Right = 2,
    /// Every row of both frames.
    Outer = 3,
}

impl Join {
    /// Whether the frame on `side`, 0 for the left one and 1 for the right, may have no row
    /// for a pair of this join, so its columns hold `None` there.
    pub(crate) fn leaves_gaps(self, side: i128) -> bool {
        match self {
            Join::Inner => false,
            Join::Left => side == 1,
            Join::Right => side == 0,
            Join::Outer => true,
        }
    }
}

impl<'db> Builder<'db> {
    /// The join the call `node` of `merge` asks for with `how=`, a string literal the checker
    /// has made sure of: the inner join when it is left out.
    pub(crate) fn join_kind(&self, node: NodeId) -> Join {
        match self.join_name(node) {
            "left" | "left_anti" => Join::Left,
            "right" | "right_anti" => Join::Right,
            "outer" => Join::Outer,
            _ => Join::Inner,
        }
    }

    /// The text of the `how=` of the `merge` call `node`, empty when it is left out.
    fn join_name(&self, node: NodeId) -> &str {
        let how = self.keyword_of(node, "how");
        let text = how.map(|how| self.text_of(how)).unwrap_or_default();
        text.get(1..text.len().saturating_sub(1))
            .unwrap_or_default()
    }

    /// The pairs `rows` of the `merge` call `node`, of kind `kind`, that it keeps: all of them, but
    /// with `how="left_anti"` or `"right_anti"` those without a partner (roadmap 3.13.64). `None`
    /// after a report.
    pub(crate) fn kept_pairs(
        &mut self,
        rows: [Place; 2],
        kind: Join,
        node: NodeId,
    ) -> Option<[Place; 2]> {
        if !self.join_name(node).ends_with("_anti") {
            return Some(rows);
        }
        let positions = self.positions_type();
        let pair = Type::new(self.db, TypeKind::Tuple(vec![positions; 2]));
        let [left, right] = rows;
        let turned = kind == Join::Right;
        let given = if turned {
            vec![right, left]
        } else {
            vec![left, right]
        };
        let [kept, partners] = {
            let kept = self.frame_call("alone_rows", Vec::new(), given, pair, node)?;
            self.both_rows(kept)
        };
        Some(if turned {
            [partners, kept]
        } else {
            [kept, partners]
        })
    }

    /// Has the library's `function` raise `ValueError` when the keys `keys` of the `merge` call
    /// `node` repeat in a frame where its `validate=` says that they do not. Nothing is run for a call
    /// without one, or with one that asks for nothing. False after a report.
    pub(crate) fn keys_validated(
        &mut self,
        function: &str,
        mut keys: Vec<Place>,
        node: NodeId,
    ) -> bool {
        let rule = self.keyword_of(node, "validate");
        let rule = match rule.map(|rule| self.text_of(rule).trim_matches(['"', '\''])) {
            Some("one_to_many" | "1:m") => 1,
            Some("many_to_one" | "m:1") => 2,
            Some("one_to_one" | "1:1") => 3,
            _ => return true,
        };
        let rule = Operand::Constant(Constant::integer(self.int_type(), rule));
        keys.push(Place::from(self.held(self.int_type(), rule, node)));
        let keys = keys.into_iter().map(Argument::Borrow).collect();
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        self.csv_call(function, keys, Place::from(nothing), node)
    }

    /// Every pair of a row of a frame of `counts[0]` rows and one of `counts[1]` rows, for
    /// `how="cross"` (roadmap 3.13.73), as `joined_rows` gives those of a join on keys. `None`
    /// after a report.
    pub(crate) fn crossed_rows(&mut self, counts: [Local; 2], node: NodeId) -> Option<[Place; 2]> {
        let positions = self.positions_type();
        let pair = Type::new(self.db, TypeKind::Tuple(vec![positions; 2]));
        let counts = counts.map(Place::from).to_vec();
        let rows = self.frame_call("every_pair", Vec::new(), counts, pair, node)?;
        Some(self.both_rows(rows))
    }

    /// The type of an array of validity bytes.
    pub(crate) fn bitmap_type(&self) -> Type<'db> {
        self.array_of(Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U8)),
        ))
    }

    /// The values and the validity bitmap `bits` put together as a column that may hold
    /// `None`, whose values are `element`s. The caller owns the column.
    pub(crate) fn with_bits(
        &mut self,
        element: Type<'db>,
        values: Local,
        bits: Local,
        node: NodeId,
    ) -> Operand<'db> {
        let parts = vec![self.values_type(element), self.bitmap_type()];
        let stored = Type::new(self.db, TypeKind::Tuple(parts));
        let parts = vec![
            Operand::Move(Place::from(values)),
            Operand::Move(Place::from(bits)),
        ];
        let whole = self.temporary(stored, node);
        self.assign(Place::from(whole), Rvalue::Aggregate(stored, parts), node);
        Operand::Move(Place::from(whole))
    }

    /// The elements of the values at `values`, `element`s, at the positions `rows`, with
    /// `filler`, or the element type's own when it is `None`, where a position is -1: the
    /// library's `taken_gaps`, or `text_taken` for text. The caller owns the new values.
    /// `None` after a report.
    fn taken_gaps(
        &mut self,
        values: Place,
        (element, filler): (Type<'db>, Option<Constant<'db>>),
        rows: &Place,
        node: NodeId,
    ) -> Option<Local> {
        let returns = self.values_type(element);
        if matches!(element.kind(self.db), TypeKind::Str) {
            let positions = self.positions_type();
            let count = self.text_array_length(&values, node);
            let count = Place::from(self.held(self.int_type(), count, node));
            let parts =
                [BYTES, OFFSETS].map(|part| values.clone().project(Projection::Field(part)));
            let ended = self.frame_call("with_empty", Vec::new(), parts.to_vec(), returns, node)?;
            self.drop_later(ended);
            let arguments = vec![rows.clone(), count];
            let rows = self.frame_call("rows_or", Vec::new(), arguments, positions, node)?;
            self.drop_later(rows);
            let arguments = vec![Place::from(ended), Place::from(rows)];
            return self.frame_call("text_taken", Vec::new(), arguments, returns, node);
        }
        let filler = Operand::Constant(filler.or_else(|| self.filler(element))?);
        let filler = Place::from(self.held(element, filler, node));
        let arguments = vec![values, rows.clone(), filler];
        self.frame_call("taken_gaps", vec![element], arguments, returns, node)
    }

    /// The column of `element`s stored at `from`, taken at the positions `rows` of a join's
    /// pairs, where -1 says the frame has no row: a new column of `given`s, the element type of
    /// the result. One that may hold `None` holds it at each -1 and wherever the column itself
    /// did. One that may not is a column with a unit, plain floats here, and holds NaN at each -1
    /// (decision 0100, rule 8). The caller owns it. `None` after a report. Cost: one pass over
    /// `rows` for the values and one for the bitmap.
    pub(crate) fn gap_column(
        &mut self,
        from: Place,
        (element, given): (Type<'db>, Type<'db>),
        rows: &Place,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        if !matches!(given.kind(self.db), TypeKind::Optional(_)) {
            let missing = Constant {
                ty: element,
                value: ConstantValue::Float(f64::NAN.to_bits()),
            };
            let values = self.taken_gaps(from, (element, Some(missing)), rows, node)?;
            return Some(Operand::Move(Place::from(values)));
        }
        let bytes = self.bitmap_type();
        if let &TypeKind::Optional(element) = element.kind(self.db) {
            let values = from.clone().project(Projection::Field(VALUES));
            let values = self.taken_gaps(values, (element, None), rows, node)?;
            let arguments = vec![from.project(Projection::Field(VALIDITY)), rows.clone()];
            let bits = self.frame_call("taken_gap_bits", Vec::new(), arguments, bytes, node)?;
            return Some(self.with_bits(element, values, bits, node));
        }
        let values = self.taken_gaps(from, (element, None), rows, node)?;
        let bits = self.frame_call("gap_bits", Vec::new(), vec![rows.clone()], bytes, node)?;
        Some(self.with_bits(element, values, bits, node))
    }

    /// The key column `column` of an outer join, from the key's column in each frame,
    /// `sides` with the left frame's first, and the positions `rows` of the pairs in each:
    /// the left frame's key where a pair has a left row and the right frame's where it has
    /// none (the library's `either`, `text_taken` for text, and `either_bits` for the
    /// validity bitmap of a key that may hold `None`). The caller owns it. `None` after a
    /// report.
    pub(crate) fn either_key(
        &mut self,
        sides: [Place; 2],
        column: &Column<'db>,
        rows: &[Place; 2],
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let [left, right] = sides;
        let &TypeKind::Optional(element) = column.element.kind(self.db) else {
            let values = self.either_values(&[left, right], column.element, rows, node)?;
            return Some(Operand::Move(Place::from(values)));
        };
        let values = [&left, &right].map(|side| side.clone().project(Projection::Field(VALUES)));
        let values = self.either_values(&values, element, rows, node)?;
        let arguments = vec![
            left.project(Projection::Field(VALIDITY)),
            right.project(Projection::Field(VALIDITY)),
            rows[0].clone(),
            rows[1].clone(),
        ];
        let bytes = self.bitmap_type();
        let bits = self.frame_call("either_bits", Vec::new(), arguments, bytes, node)?;
        Some(self.with_bits(element, values, bits, node))
    }

    /// The values of a key of an outer join, `element`s, from the values of the key in each
    /// frame, `sides`, at the positions `rows`. The caller owns them. `None` after a report.
    fn either_values(
        &mut self,
        sides: &[Place; 2],
        element: Type<'db>,
        rows: &[Place; 2],
        node: NodeId,
    ) -> Option<Local> {
        let returns = self.values_type(element);
        let dated = self.dated(element).is_some();
        if dated || matches!(element.kind(self.db), TypeKind::Str) {
            let positions = self.positions_type();
            let count = if dated {
                self.length(&sides[0], returns, 0, node)
            } else {
                self.text_array_length(&sides[0], node)
            };
            let count = Place::from(self.held(self.int_type(), count, node));
            let both = if dated {
                self.dates_joined(sides.to_vec(), element, node)?
            } else {
                let arguments = text_parts(sides);
                self.frame_call("joined_texts", Vec::new(), arguments, returns, node)?
            };
            self.drop_later(both);
            let arguments = vec![rows[0].clone(), rows[1].clone(), count];
            let rows = self.frame_call("either_rows", Vec::new(), arguments, positions, node)?;
            self.drop_later(rows);
            let arguments = vec![Place::from(both), Place::from(rows)];
            if dated {
                return self.frame_call("taken", vec![element], arguments, returns, node);
            }
            return self.frame_call("text_taken", Vec::new(), arguments, returns, node);
        }
        let mut arguments = sides.to_vec();
        arguments.extend(rows.iter().cloned());
        let filler = Operand::Constant(self.filler(element)?);
        arguments.push(Place::from(self.held(element, filler, node)));
        self.frame_call("either", vec![element], arguments, returns, node)
    }
}
