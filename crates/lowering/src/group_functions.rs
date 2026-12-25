//! `df.groupby("shop")["sold"].transform(lambda s: s - s.mean())` (roadmap 3.13.69): a function of
//! the program called with the values of each group.
//!
//! The rows are put in the order of their groups as for the other methods of a grouping
//! ([`Builder::walk_groups`]). Compiled code calls the function once for each group, in the order
//! of the groups, with a new array of its values, and keeps what it gives in a list; the library's
//! `<std>/frame_group_parts.byn` makes the arrays and puts the results back at the rows.

use crate::builder::Builder;
use mir::{Argument, Builtin, Local, Operand, Place, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Type, TypeKind};

/// The rows of a frame in the order of their groups.
pub(crate) struct Parted {
    /// The positions of the rows, one group after another.
    pub(crate) order: Local,
    /// Where each group begins in `order`, and where the last one ends.
    pub(crate) starts: Local,
    /// How many rows the frame has.
    pub(crate) count: Local,
}

impl<'db> Builder<'db> {
    /// What `function` gives when it is a function of the program and no name of a reduction.
    pub(crate) fn transforming(&self, function: NodeId) -> Option<Type<'db>> {
        let callable = match self.ty(function).kind(self.db) {
            TypeKind::Function { callable, .. } => *callable,
            _ => self.ty(function),
        };
        match callable.kind(self.db) {
            TypeKind::Callable { returns, .. } => Some(*returns),
            _ => None,
        }
    }

    /// The array of the call `node` of `transform` with `function`, which gives a `returns`, for a
    /// column of `element`s at `values`. `None` when the library is missing.
    ///
    /// Cost: one call for each group, and a copy of the column and of the results.
    pub(crate) fn transformed_by(
        &mut self,
        (values, element): (Place, Type<'db>),
        (function, returns): (NodeId, Type<'db>),
        rows: &Parted,
        node: NodeId,
    ) -> Option<Local> {
        let (int, nothing) = (self.int_type(), Type::new(self.db, TypeKind::None));
        let given = self.element(self.ty(node));
        let whole = !matches!(returns.kind(self.db), TypeKind::Array { .. });
        let [order, starts, count] = [rows.order, rows.starts, rows.count].map(Place::from);
        let listed = Type::new(self.db, TypeKind::List(returns));
        let parts = self.temporary(listed, node);
        self.assign(
            Place::from(parts),
            Rvalue::Aggregate(listed, Vec::new()),
            node,
        );
        self.drop_later(parts);
        let callee = self.called_function(function);
        let groups = self.frame_call("part_count", Vec::new(), vec![starts.clone()], int, node)?;
        let part_type = self.array_of(element);
        let mut missing = false;
        let groups = [Operand::Copy(Place::from(groups))];
        self.loop_nest(&groups, &mut Vec::new(), node, &mut |builder, at| {
            builder.enter();
            let read = vec![
                values.clone(),
                order.clone(),
                starts.clone(),
                Place::from(at[0]),
            ];
            let part = builder.frame_call("group_part", vec![element], read, part_type, node);
            let Some(part) = part else {
                missing = true;
                return builder.leave(node);
            };
            builder.drop_later(part);
            let made = Place::from(builder.temporary(returns, node));
            builder.key_call(callee.clone(), Place::from(part), made.clone(), node);
            let done = Place::from(builder.temporary(nothing, node));
            let arguments = vec![
                Argument::InOut(Place::from(parts)),
                Argument::Owned(Operand::Move(made)),
            ];
            builder.builtin_call(Builtin::Append, arguments, done, node);
            builder.leave(node);
        });
        if missing {
            return None;
        }
        let filler = self.missing_value(given, node);
        let read = vec![Place::from(parts), order, starts, count, filler];
        let function = if whole { "ones_placed" } else { "parts_placed" };
        let result = self.array_of(given);
        self.frame_call(function, vec![given], read, result, node)
    }

    /// The column of a grouping that the call `node` works on, `["a"]` or `.a` before its method,
    /// with its place among `columns`. `None` when it has none.
    pub(crate) fn walked_choice(
        &self,
        columns: &'db [Column<'db>],
        node: NodeId,
    ) -> Option<(u32, &'db Column<'db>)> {
        let function = self.tree.child(node, Role::Function)?;
        let chosen = self.tree.child(function, Role::Value)?;
        if self.tree.kind(chosen) == SyntaxKind::Subscript {
            return self.named_column(columns, self.tree.child(chosen, Role::Index)?);
        }
        let name = self.text_of(self.tree.child(chosen, Role::Attribute)?);
        (0_u32..)
            .zip(columns)
            .find(|(_, column)| column.name == name)
    }
}
