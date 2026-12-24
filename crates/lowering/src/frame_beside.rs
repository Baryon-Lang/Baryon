//! The forms of `concat` whose frames have other columns (roadmap 4.2.6.20): `join="outer"` and
//! `join="inner"`, which stack rows, and `axis=1`, which puts the columns of the frames side by
//! side.
//!
//! The checker has worked out the result's columns. `frame_stack.rs` puts the parts of each column
//! end to end, and this module gives it those parts ([`Builder::stacked_parts`]): the frame's own
//! column where it has one, and a column made for the purpose where it has none.

use crate::builder::Builder;
use crate::frames::erase;
use mir::{Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Column, Type};

impl<'db> Builder<'db> {
    /// The column `column` of the result in each of `frames`, borrowed at `sources`: the frame's
    /// own where it has one of the same type. Where it has none, a column of `None`, or of NaN
    /// for one with a unit, and where its own may not hold `None` and the result's may, a copy
    /// that may; those are dropped when the statement ends. `None` after a report.
    pub(crate) fn stacked_parts(
        &mut self,
        column: &Column<'db>,
        frames: &[NodeId],
        sources: &[Place],
        node: NodeId,
    ) -> Option<Vec<Place>> {
        let held: Vec<Option<(Place, Type<'db>)>> = frames
            .iter()
            .zip(sources)
            .map(|(&frame, source)| {
                let columns = self.frame_columns(frame)?;
                let at = columns.iter().position(|own| own.name == column.name)?;
                let place = source
                    .clone()
                    .project(Projection::Field(u32::try_from(at).ok()?));
                Some((place, columns[at].element))
            })
            .collect();
        // A frame without the column takes no element of this one, only its type.
        let (any, any_element) = held.iter().flatten().next().cloned()?;
        let positions = self.positions_type();
        let mut parts = Vec::with_capacity(held.len());
        for (at, own) in held.into_iter().enumerate() {
            let function = match &own {
                Some((place, element)) if *element == column.element => {
                    parts.push(place.clone());
                    continue;
                }
                Some(_) => "row_positions",
                None => "no_rows",
            };
            let count = Place::from(self.counted_rows(frames[at], &sources[at], node));
            let rows = self.frame_call(function, Vec::new(), vec![count], positions, node)?;
            self.drop_later(rows);
            let (from, element) = own.unwrap_or_else(|| (any.clone(), any_element));
            let types = (element, column.element);
            let part = self.gap_column(from, types, &Place::from(rows), node)?;
            let stored = self.temporary(erase(self.db, column.array(self.db)), node);
            self.assign(Place::from(stored), Rvalue::Use(part), node);
            self.drop_later(stored);
            parts.push(Place::from(stored));
        }
        Some(parts)
    }

    /// `concat(frames, axis=1)`, the call `node`, into `place`: a copy of each column of each of
    /// `frames`, borrowed at `sources`, after a check that the frames have one number of rows. A
    /// frame of another panics where it is written.
    pub(crate) fn frames_beside(
        &mut self,
        place: Place,
        frames: &[NodeId],
        sources: &[Place],
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let mut rows = None;
        let mut made = Vec::new();
        for (&frame, source) in frames.iter().zip(sources) {
            let Some(columns) = self.frame_columns(frame) else {
                return self.unsupported(node, "this `concat`");
            };
            let count = self.counted_rows(frame, source, node);
            if let Some(rows) = rows {
                let [wanted, found] = [rows, count].map(|rows| Operand::Copy(Place::from(rows)));
                self.same_length(0, wanted, found, frame);
            } else {
                rows = Some(count);
            }
            for (at, column) in (0_u32..).zip(columns) {
                let from = source.clone().project(Projection::Field(at));
                let stored = erase(self.db, column.array(self.db));
                made.push(self.column_copy(from, stored, node));
            }
        }
        self.assign(place, Rvalue::Aggregate(ty, made), node);
    }
}
