//! `df.groupby("shop")["sold"].transform(lambda s: s - s.mean())` (roadmap 3.13.69): a function of
//! the program called with the values of each group.
//!
//! The rows are put in the order of their groups as for the other methods of a grouping
//! ([`Builder::walk_groups`]). Compiled code calls the function once for each group, in the order
//! of the groups, with a new array of its values, and keeps what it gives in a list; the library's
//! `<std>/frame_group_parts.byn` makes the arrays and puts the results back at the rows.

use crate::builder::Builder;
use crate::frame_groups::{BY_FUNCTION, Groups, REDUCTIONS};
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
        column: (Place, Type<'db>),
        (function, returns): (NodeId, Type<'db>),
        rows: &Parted,
        node: NodeId,
    ) -> Option<Local> {
        let given = self.element(self.ty(node));
        let whole = !matches!(returns.kind(self.db), TypeKind::Array { .. });
        let parts =
            self.called_for_groups(column, (function, returns), [rows.order, rows.starts], node)?;
        let filler = self.missing_value(given, node);
        let [order, starts, count] = [rows.order, rows.starts, rows.count].map(Place::from);
        let read = vec![Place::from(parts), order, starts, count, filler];
        let function = if whole { "ones_placed" } else { "parts_placed" };
        let result = self.array_of(given);
        self.frame_call(function, vec![given], read, result, node)
    }

    /// The column of what the function `function` gives for the values of the column `read`, its
    /// place and its column, in each of `groups` (roadmap 3.13.75), one value for each group.
    /// `None` when the library is missing.
    pub(crate) fn group_called(
        &mut self,
        groups: &Groups,
        (stored, column): (Place, &Column<'db>),
        function: NodeId,
    ) -> Option<Place> {
        let returns = self.transforming(function)?;
        // A column that may hold `None` is read as pandas's column with NaN.
        let read = match *column.element.kind(self.db) {
            TypeKind::Optional(element) => {
                let values = self.nan_for_gaps(&stored, element, function)?;
                (values, self.float_type())
            }
            _ => (stored, column.element),
        };
        let rows = [groups.order, groups.starts];
        let parts = self.called_for_groups(read, (function, returns), rows, function)?;
        let result = self.array_of(returns);
        let parts = vec![Place::from(parts)];
        let made = self.frame_call("ones_listed", vec![returns], parts, result, function)?;
        Some(Place::from(made))
    }

    /// The list of what `function`, which gives a `returns`, gives for the `element`s at `values`
    /// of each group, whose rows are `order` from one of `starts` to the next. It is dropped when
    /// the statement ends. `None` when the library is missing.
    fn called_for_groups(
        &mut self,
        (values, element): (Place, Type<'db>),
        (function, returns): (NodeId, Type<'db>),
        [order, starts]: [Local; 2],
        node: NodeId,
    ) -> Option<Local> {
        let (int, nothing) = (self.int_type(), Type::new(self.db, TypeKind::None));
        let [order, starts] = [order, starts].map(Place::from);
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
        (!missing).then_some(parts)
    }

    /// The reductions that the call `node`, `agg` or `apply` of one chosen column of a grouping,
    /// asks for, as [`Builder::group_reductions`] gives them, with [`BY_FUNCTION`] for a function.
    /// `None` for any other call.
    pub(crate) fn column_reductions(&self, node: NodeId) -> Option<Vec<(NodeId, String, i128)>> {
        let method = self.tree.child(node, Role::Function)?;
        let name = self.text_of(self.tree.child(method, Role::Attribute)?);
        let chosen = self.tree.child(method, Role::Value)?;
        let read = match self.tree.kind(chosen) {
            SyntaxKind::Subscript => {
                let index = self.tree.child(chosen, Role::Index)?;
                if self.tree.kind(index) == SyntaxKind::List {
                    return None;
                }
                self.written_text(index)
            }
            SyntaxKind::Attribute => self.text_of(self.tree.child(chosen, Role::Attribute)?),
            _ => return None,
        };
        if !matches!(name, "agg" | "apply") {
            return None;
        }
        let form = self.walk_given(node, 0, "func")?;
        let items: Vec<NodeId> = match self.tree.kind(form) {
            SyntaxKind::List => self.tree.children_with(form, Role::Item).collect(),
            SyntaxKind::StringLiteral => vec![form],
            _ => return Some(vec![(form, read.to_owned(), BY_FUNCTION)]),
        };
        let numbered = |item: NodeId| {
            let how = self.written_text(item);
            let how = REDUCTIONS.iter().position(|name| *name == how)?;
            Some((item, read.to_owned(), i128::try_from(how).ok()?))
        };
        items.into_iter().map(numbered).collect()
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
