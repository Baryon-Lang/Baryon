//! `df.dropna()` of a frame (decision 0045, part 3, roadmap 3.13.6): the rows that have a
//! value where it is asked for, chosen with one mask made from the validity bitmaps of the
//! columns looked at.
//!
//! `subset=` names the columns looked at, every column when it is left out. `how="any"`,
//! the default, drops a row with a `None` in any of them, so those columns hold no `None`
//! in the result and are stored as plain arrays. `how="all"` drops a row only when all of
//! them are `None`, so every column keeps its type. The checker's type of the result says
//! which columns lost their `None`. A NaN in a column of floats drops a row as a `None` does,
//! as in pandas (roadmap 3.13.43).

use crate::builder::Builder;
use crate::frames::erase;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Local, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `df.dropna()`, the call `node` on the frame `frame`, into `place`: a new frame of
    /// the rows kept. A call that can drop no row copies the frame: one that looks at no
    /// column that may hold `None` or NaN, or `how="all"` with a column that cannot.
    ///
    /// Cost: one pass over each column looked at that may miss a value, and one over each column
    /// to copy it. When a row is dropped, also one mask of a byte for each row for each column
    /// looked at, all dropped when the statement ends.
    pub(crate) fn frame_dropna(&mut self, place: Place, frame: NodeId, node: NodeId) {
        let (Some(columns), Some(results)) = (self.frame_columns(frame), self.frame_columns(node))
        else {
            return;
        };
        let (all, subset) = self.dropna_arguments(node);
        let looked_at: Vec<(u32, &Column<'db>)> = (0_u32..)
            .zip(columns)
            .filter(|(_, column)| {
                subset
                    .as_ref()
                    .is_none_or(|names| names.contains(&column.name.as_str()))
            })
            .collect();
        let gaps: Vec<(u32, &Column<'db>)> = looked_at
            .iter()
            .filter(|(_, column)| {
                self.gap_element(column.element).is_some()
                    || self.float_inside(column.element).is_some()
            })
            .copied()
            .collect();
        if gaps.is_empty() || (all && gaps.len() != looked_at.len()) {
            return self.frame_copy(place, frame, node);
        }
        let source = self.borrow(frame);
        let count = self.counted_rows(frame, &source, node);
        let (some, after) = (self.new_block(), self.new_block());
        if all {
            self.terminate(TerminatorKind::Goto(some), node);
        } else {
            // Most tables miss nothing: their rows are copied as they are, with no mask.
            for &(position, column) in &gaps {
                let from = source.clone().project(Projection::Field(position));
                let Some(missing) = self.misses_any(&from, column, count, node) else {
                    return;
                };
                let next = self.new_block();
                self.branch(Operand::Copy(Place::from(missing)), (some, next), node);
                self.start(next);
            }
            let whole = self.whole_columns(&source, columns, results, node);
            self.assign(place.clone(), Rvalue::Aggregate(self.ty(node), whole), node);
            self.terminate(TerminatorKind::Goto(after), node);
        }
        self.start(some);
        let Some(mask) = self.kept_rows(&source, &gaps, count, all, node) else {
            return;
        };
        let by = Place::from(mask);
        let chosen = self.with_counted(&by, node, |builder| {
            let mut chosen = Vec::with_capacity(columns.len());
            for ((position, column), result) in (0_u32..).zip(columns).zip(results) {
                let from = source.clone().project(Projection::Field(position));
                chosen.push(match builder.gap_element(column.element) {
                    // The column lost its `None`: only its values are kept, as a plain array.
                    Some(element) if column.element != result.element => {
                        let arguments = vec![from.project(Projection::Field(VALUES)), by.clone()];
                        let values = builder.values_call("masked", element, arguments, node)?;
                        Operand::Move(Place::from(values))
                    }
                    _ => builder.chosen_column(from, column, ("masked", &by), node)?,
                });
            }
            Some(chosen)
        });
        if let Some(chosen) = chosen {
            self.assign(place, Rvalue::Aggregate(self.ty(node), chosen), node);
        }
        self.terminate(TerminatorKind::Goto(after), node);
        self.start(after);
    }

    /// Whether the column `column` stored at `from`, one of `count` rows that may miss a value,
    /// misses one: a `bool`. `None` after a report. Cost: a pass over the bitmap, and over the
    /// values of a column of floats.
    fn misses_any(
        &mut self,
        from: &Place,
        column: &Column<'db>,
        count: Local,
        node: NodeId,
    ) -> Option<Local> {
        let boolean = self.boolean_type();
        let Some(floats) = self.floats_at(from, column.element) else {
            let bits = from.clone().project(Projection::Field(VALIDITY));
            let arguments = vec![bits, Place::from(count)];
            return self.frame_call("any_gap", Vec::new(), arguments, boolean, node);
        };
        let name = if floats.bits.is_some() {
            "any_not_there"
        } else {
            "any_nan"
        };
        let element = vec![floats.element];
        self.frame_call(name, element, floats.arguments(), boolean, node)
    }

    /// A copy of every row of the frame stored at `source`, whose columns are `columns` and miss
    /// no value where `results`, the columns `dropna` gives, hold no `None`: only the values
    /// of such a column are copied.
    fn whole_columns(
        &mut self,
        source: &Place,
        columns: &[Column<'db>],
        results: &[Column<'db>],
        node: NodeId,
    ) -> Vec<Operand<'db>> {
        let mut whole = Vec::with_capacity(columns.len());
        for ((position, column), result) in (0_u32..).zip(columns).zip(results) {
            let mut from = source.clone().project(Projection::Field(position));
            if column.element != result.element {
                from = from.project(Projection::Field(VALUES));
            }
            let stored = erase(self.db, result.array(self.db));
            whole.push(self.column_copy(from, stored, node));
        }
        whole
    }

    /// The `T` of a column whose elements are `T | None`, and `None` for any other column.
    fn gap_element(&self, element: Type<'db>) -> Option<Type<'db>> {
        match element.kind(self.db) {
            &TypeKind::Optional(element) => Some(element),
            _ => None,
        }
    }

    /// What the call `node` of `dropna` asks for: whether `how` is `"all"`, and the names
    /// `subset=` lists, one name or a list of them. The checker has checked both.
    fn dropna_arguments(&self, node: NodeId) -> (bool, Option<Vec<&'db str>>) {
        let (_, keywords) = self.call_arguments(node);
        let value = |name: &str| {
            keywords
                .iter()
                .find(|(keyword, _)| *keyword == name)
                .map(|&(_, value)| value)
        };
        let all = value("how").is_some_and(|how| self.written_text(how) == "all");
        let subset = value("subset").map(|subset| {
            if self.tree.kind(subset) == SyntaxKind::List {
                self.tree
                    .children_with(subset, Role::Item)
                    .map(|item| self.written_text(item))
                    .collect()
            } else {
                vec![self.written_text(subset)]
            }
        });
        (all, subset)
    }

    /// The mask of the rows `dropna` keeps, for the frame stored at `source` with `count`
    /// rows: true where every one of the columns `gaps`, each with its position, has a value or,
    /// when `all`, where any of them has. It is dropped when the statement ends. `None`
    /// after a report.
    fn kept_rows(
        &mut self,
        source: &Place,
        gaps: &[(u32, &Column<'db>)],
        count: Local,
        all: bool,
        node: NodeId,
    ) -> Option<Local> {
        let mut mask: Option<Local> = None;
        for &(position, column) in gaps {
            let from = source.clone().project(Projection::Field(position));
            let flags = self.array_of(self.boolean_type());
            let next = if let Some(floats) = self.floats_at(&from, column.element) {
                let there = self.number_mask(&floats, false, node)?;
                match mask {
                    None => there,
                    Some(mask) => {
                        self.drop_later(there);
                        let joined = if all { "either_mask" } else { "both_masks" };
                        let arguments = vec![Place::from(mask), Place::from(there)];
                        self.frame_call(joined, Vec::new(), arguments, flags, node)?
                    }
                }
            } else {
                let bits = from.project(Projection::Field(VALIDITY));
                match mask {
                    None => {
                        let count = Operand::Copy(Place::from(count));
                        self.validity_mask(bits, count, false, node)?
                    }
                    Some(mask) => {
                        let arguments = vec![Place::from(mask), bits];
                        let joined = if all { "any_there" } else { "both" };
                        self.frame_call(joined, Vec::new(), arguments, flags, node)?
                    }
                }
            };
            self.drop_later(next);
            mask = Some(next);
        }
        mask
    }
}
