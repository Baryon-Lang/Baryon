//! Changing the shape of a frame (roadmap 3.13.39): `df.melt(...)`, which puts several columns
//! end to end in one, and `df.groupby(k).head(n)` and `tail(n)`, the first and last rows of each
//! group.
//!
//! The work is Baryon code in the standard library's `<std>/frame_reshape.byn` (decision 0038),
//! with the stacking of `concat` (the `frame_stack` module) and the groups of `agg` (the
//! `frame_groups` module). Cost of `melt`: the result, whose columns are copied as `concat`
//! copies them. Cost of `head`: the grouping's sort, one pass over the rows, and the result.

use crate::builder::Builder;
use mir::{Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, SyntaxKind};
use types::{Type, TypeKind};

impl Builder<'_> {
    /// The call `node`, `frame.melt(id_vars=, value_vars=, var_name=, value_name=)`, into
    /// `place`. The checker has made sure of the columns named and given the result's: those
    /// kept, then the names, then the values.
    pub(crate) fn frame_melt(&mut self, place: Place, frame: NodeId, node: NodeId) {
        let (Some(columns), Some(result)) = (self.frame_columns(frame), self.frame_columns(node))
        else {
            return self.unsupported(node, "this `melt`");
        };
        let [kept @ .., _, values] = result else {
            return self.unsupported(node, "this `melt`");
        };
        let chosen: Vec<NodeId> = match self.melted_columns(node) {
            Some(named) => self.listed(named),
            None => Vec::new(),
        };
        let source = self.borrow(frame);
        let count = self.counted_rows(frame, &source, node);
        let text = Type::new(self.db, TypeKind::Str);
        let mut names = Vec::new();
        let mut parts = Vec::new();
        for (position, column) in (0_u32..).zip(columns) {
            let is_kept = kept.iter().any(|kept| kept.name == column.name);
            if chosen.is_empty() && !is_kept {
                parts.push((position, column));
            }
        }
        for name in chosen {
            let Some(found) = self.named_column(columns, name) else {
                return self.unsupported(name, "this column to melt");
            };
            parts.push(found);
        }
        for (_, column) in &parts {
            names.push(Operand::Constant(Constant {
                ty: text,
                value: ConstantValue::Str(column.name.clone()),
            }));
        }
        let int = self.int_type();
        let times = i128::try_from(parts.len()).unwrap_or_default();
        let times = Operand::Constant(Constant::integer(int, times));
        let times = self.held(int, times, node);
        let positions = self.positions_type();
        let arguments = vec![Place::from(count), Place::from(times)];
        let rows = self.frame_call("melted_rows", Vec::new(), arguments, positions, node);
        let Some(rows) = rows else {
            return;
        };
        self.drop_later(rows);
        let mut made = Vec::with_capacity(result.len());
        for column in kept {
            let found = (0_u32..)
                .zip(columns)
                .find(|(_, stored)| stored.name == column.name);
            let Some((position, column)) = found else {
                return self.unsupported(node, "this column of a `melt`");
            };
            let from = source.clone().project(Projection::Field(position));
            let rows = Place::from(rows);
            let Some(taken) = self.chosen_column(from, column, ("taken", &rows), node) else {
                return;
            };
            made.push(taken);
        }
        let list = Type::new(self.db, TypeKind::List(text));
        let listed = self.temporary(list, node);
        self.drop_later(listed);
        self.assign(Place::from(listed), Rvalue::Aggregate(list, names), node);
        let arguments = vec![Place::from(listed), Place::from(count)];
        let texts = self.values_type(text);
        let names = self.frame_call("melted_names", Vec::new(), arguments, texts, node);
        let Some(names) = names else {
            return;
        };
        made.push(Operand::Move(Place::from(names)));
        let parts = parts
            .into_iter()
            .map(|(position, column)| {
                let part = source.clone().project(Projection::Field(position));
                (part, column.element)
            })
            .collect();
        let Some(whole) = self.columns_stacked(parts, values, node) else {
            return;
        };
        made.push(whole);
        let ty = self.ty(node);
        self.assign(place, Rvalue::Aggregate(ty, made), node);
    }

    /// The node that names the columns the call `node` of `melt` puts end to end, `value_vars=`
    /// or its second argument by position. `None` when it is left out, which means every column
    /// that is not kept.
    fn melted_columns(&self, node: NodeId) -> Option<NodeId> {
        self.keyword_of(node, "value_vars").or_else(|| {
            let second = self.written(node).get(1).copied()?;
            (self.tree.kind(second) != SyntaxKind::Keyword).then_some(second)
        })
    }

    /// The call `node`, `frame.groupby(...).head(rows)`, or `tail(rows)` when `last`, into
    /// `place`: the rows of `frame`, in its order, that are among the first or last `rows` of
    /// their group. `rows` is 5 when it was left out.
    pub(crate) fn group_edges(
        &mut self,
        place: Place,
        frame: NodeId,
        (rows, last): (Option<NodeId>, bool),
        node: NodeId,
    ) {
        let grouping = self.grouping_call(node);
        let (Some(columns), Some((by, _))) = (
            self.frame_columns(frame),
            grouping.and_then(|call| self.grouping_arguments(call)),
        ) else {
            return self.unsupported(node, "this `groupby`");
        };
        let int = self.int_type();
        let source = self.borrow(frame);
        let mut keys = Vec::new();
        for key in self.listed(by) {
            let Some((position, column)) = self.named_column(columns, key) else {
                return self.unsupported(key, "this column to group by");
            };
            keys.push((source.clone().project(Projection::Field(position)), column));
        }
        let rows = match rows {
            Some(rows) => self.operand_as(rows, int),
            None => Operand::Constant(Constant::integer(int, 5)),
        };
        let rows: Local = self.held(int, rows, node);
        let last = self.held_flag(last, node);
        let count = self.counted_rows(frame, &source, node);
        let Some(groups) = self.groups(count, &keys, false, node) else {
            return;
        };
        let arguments = [groups.order, groups.starts, count, rows, last];
        let arguments = arguments.into_iter().map(Place::from).collect();
        self.taken_rows(place, frame, &source, ("edge_rows", arguments), node);
    }
}
