//! The spellings of a grouping's reductions (decision 0045 and its amendment of 2026-11-19,
//! roadmap 3.13.22): `df.groupby(k).agg(name=("column", "reduction"))`, and the reductions
//! written as methods, `df.groupby(k).sum()`, `df.groupby(k)["v"].mean()`,
//! `df.groupby(k)[["v", "n"]].max()`, `df.groupby(k).v.min()` and `size()`.
//!
//! Every spelling is the same work, which [`Builder::frame_agg`] builds: this module reads
//! from the syntax where the grouping is and which column each column of the result
//! reduces, and how. A method reduces each column into one of its own name, so there the
//! columns are read from the type the checker gave the result.

use crate::builder::Builder;
use crate::frame_groups::{Groups, REDUCTIONS};
use mir::{Constant, ConstantValue, Local, Operand, Place, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Primitive, TypeKind};

impl<'db> Builder<'db> {
    /// The call `frame.groupby(...)` inside the call `node`, a reduction of a grouping:
    /// what the reduction is a method of, or what the columns it is a method of were
    /// chosen from, by `[...]` or by `.name`.
    pub(crate) fn grouping_call(&self, node: NodeId) -> Option<NodeId> {
        let function = self.tree.child(node, Role::Function)?;
        let value = self.tree.child(function, Role::Value)?;
        match self.tree.kind(value) {
            SyntaxKind::Subscript | SyntaxKind::Attribute => self.tree.child(value, Role::Value),
            _ => Some(value),
        }
    }

    /// What `grouping`, the call `df.groupby(...)`, was given: the node that names the key
    /// columns, its first argument or `by=`, and whether the groups come sorted by their
    /// keys, which `sort=False` turns off (decision 0045's amendment, point 3).
    /// `as_index=False` changes nothing, so it is not read.
    pub(crate) fn grouping_arguments(&self, grouping: NodeId) -> Option<(NodeId, bool)> {
        let by = match self.keyword_of(grouping, "by") {
            Some(by) => by,
            None => self.written(grouping).first().copied()?,
        };
        let sorted = self
            .keyword_of(grouping, "sort")
            .is_none_or(|sort| self.text_of(sort) != "False");
        Some((by, sorted))
    }

    /// The order of the groups of a grouping, from `firsts`, the position of the first row
    /// of each group with the groups sorted by their keys. When `sorted`, that is the order:
    /// `firsts` as it is, and nothing to reorder by. For `sort=False`, `firsts` put in
    /// rising order, which is the order the groups first appear in the frame, and the place
    /// of the array that says which sorted group each place of that order holds, by which
    /// the reduced columns are reordered. The statement drops both. `None` after a report.
    /// Cost for `sort=False`: a sort of one number for each group.
    pub(crate) fn first_seen(
        &mut self,
        firsts: Local,
        sorted: bool,
        node: NodeId,
    ) -> Option<(Local, Option<Place>)> {
        if sorted {
            return Some((firsts, None));
        }
        let int = self.int_type();
        let positions = self.positions_type();
        let count = self.temporary(int, node);
        let length = Rvalue::Length(Place::from(firsts), 0);
        self.assign(Place::from(count), length, node);
        let start = vec![Place::from(count)];
        let start = self.frame_call("row_positions", Vec::new(), start, positions, node)?;
        self.drop_later(start);
        let rising = self.held_flag(true, node);
        let arguments = vec![Place::from(firsts), Place::from(start), Place::from(rising)];
        let turn = self.frame_call("ordered", vec![int], arguments, positions, node)?;
        self.drop_later(turn);
        let arguments = vec![Place::from(firsts), Place::from(turn)];
        let seen = self.frame_call("taken", vec![int], arguments, positions, node)?;
        self.drop_later(seen);
        Some((seen, Some(Place::from(turn))))
    }

    /// What the call `node`, a reduction of a grouping, makes of each column of `made`,
    /// the columns of its result after the keys, in their order: the node an error about
    /// the column points at, the name of the column read, and the reduction, as the number
    /// [`REDUCTIONS`] holds it at. `None` when the syntax is not what the checker passed.
    ///
    /// `agg` names all three in each argument, or in each entry of its dict. A method, and
    /// `agg` with one name, reads the column that has the new
    /// column's name; `size` reads none, so the name it is given is not looked up.
    pub(crate) fn group_reductions(
        &self,
        node: NodeId,
        made: &[Column<'db>],
    ) -> Option<Vec<(NodeId, String, i128)>> {
        let numbered = |how: &str| {
            let how = REDUCTIONS.iter().position(|name| *name == how)?;
            i128::try_from(how).ok()
        };
        let function = self.tree.child(node, Role::Function)?;
        let method = self.tree.child(function, Role::Attribute)?;
        let method = self.text_of(method);
        if method != "agg" {
            let how = numbered(method)?;
            let read = made.iter().map(|new| (node, new.name.clone(), how));
            return Some(read.collect());
        }
        let written = self.written(node);
        match *written.as_slice() {
            // `agg("sum")` is `sum()`.
            [form] if self.tree.kind(form) == SyntaxKind::StringLiteral => {
                let how = numbered(self.written_text(form))?;
                let read = made.iter().map(|new| (node, new.name.clone(), how));
                return Some(read.collect());
            }
            // `agg({"v": "sum"})` reduces the column each entry names its own way.
            [form] if self.tree.kind(form) == SyntaxKind::Dictionary => {
                let entries = self.tree.children_with(form, Role::Item);
                return entries
                    .map(|entry| {
                        let read = self.tree.child(entry, Role::Key)?;
                        let how = self.tree.child(entry, Role::Value)?;
                        let how = numbered(self.written_text(how))?;
                        Some((entry, self.written_text(read).to_owned(), how))
                    })
                    .collect();
            }
            _ => {}
        }
        let mut reductions = Vec::with_capacity(made.len());
        for argument in written {
            let pair: Vec<NodeId> = self
                .tree
                .children_with(self.keyword_value(argument), Role::Item)
                .collect();
            let (&read, &how) = (pair.first()?, pair.get(1)?);
            let how = numbered(self.written_text(how))?;
            reductions.push((argument, self.written_text(read).to_owned(), how));
        }
        Some(reductions)
    }

    /// Whether the library's `keyed_sums` makes every one of `reductions`, whose results are the
    /// columns `made`: each is the sum of a column of floats or the mean of a column of numbers,
    /// neither of which may hold `None`. `columns` are the frame's.
    pub(crate) fn only_sums(
        &self,
        columns: &[Column<'db>],
        reductions: &[(NodeId, String, i128)],
        made: &[Column<'db>],
    ) -> bool {
        let is_float = |column: &Column<'db>| {
            matches!(
                column.element.kind(self.db),
                TypeKind::Primitive(Primitive::Float(_))
            )
        };
        reductions.iter().zip(made).all(|((_, read, how), new)| {
            let read = columns.iter().find(|column| column.name == *read);
            read.is_some_and(|read| {
                matches!(read.element.kind(self.db), TypeKind::Primitive(_))
                    && matches!(how, 0 | 6)
                    && (is_float(read) || is_float(new))
            })
        })
    }

    /// The place of the key column `key` as whole numbers, when it is one of `i64`, `bool` or
    /// `str` that may not hold `None`: a `bool` as 0 or 1, a text as the number `text_codes`
    /// gives it. `None` for any other column.
    pub(crate) fn whole_key(
        &mut self,
        (key, column): &(Place, &Column<'db>),
        node: NodeId,
    ) -> Option<Place> {
        let int = self.int_type();
        match column.element.kind(self.db) {
            TypeKind::Str => self.text_codes(key.clone(), node),
            TypeKind::Primitive(Primitive::Bool) => {
                Some(self.converted(key.clone(), column.element, int, node))
            }
            _ => (column.element == int).then(|| key.clone()),
        }
    }

    /// The groups of the `count` rows of a frame by the whole numbers `key`, for `keyed_sums`
    /// alone: the library's `group_firsts` finds the first row of each without sorting the rows.
    pub(crate) fn first_groups(
        &mut self,
        count: Local,
        key: Place,
        node: NodeId,
    ) -> Option<Groups> {
        let positions = self.positions_type();
        let read = vec![key.clone()];
        let order = self.frame_call("group_firsts", Vec::new(), read, positions, node)?;
        self.drop_later(order);
        let read = vec![key.clone(), Place::from(order)];
        let starts = self.frame_call("run_starts", Vec::new(), read, positions, node)?;
        self.drop_later(starts);
        Some(Groups {
            order,
            starts,
            count,
            gaps: false,
            key: Some(key),
            firsts: true,
        })
    }

    /// A local that holds `flag`, for a library function that takes it borrowed.
    pub(crate) fn held_flag(&mut self, flag: bool, node: NodeId) -> Local {
        let boolean = self.boolean_type();
        let flag = Operand::Constant(Constant {
            ty: boolean,
            value: ConstantValue::Bool(flag),
        });
        self.held(boolean, flag, node)
    }
}
