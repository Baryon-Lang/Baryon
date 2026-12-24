//! The spellings of a grouping's reductions (decision 0045 and its amendment of 2026-11-19,
//! roadmap 3.13.22): `df.groupby(k).agg(name=("column", "reduction"))`, and the reductions
//! written as methods, `df.groupby(k).sum()`, `df.groupby(k)["v"].mean()`,
//! `df.groupby(k)[["v", "n"]].max()`, `df.groupby(k).v.min()` and `size()`.
//!
//! Every spelling is the same work, which [`Builder::frame_agg`] builds: this module reads
//! from the syntax where the grouping is and which column each column of the result
//! reduces, and how. A method reduces each column into one of its own name, so there the
//! columns are read from the type the checker gave the result. The helpers at the end read the
//! arguments of any such call.

use crate::builder::Builder;
use crate::frame_groups::{Groups, REDUCTIONS};
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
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

    /// Whether none of `reductions` needs the rows of a group next to each other: each is a
    /// `size`, or any reduction of a column of numbers or `bool`s, or a count or `nunique` of a
    /// column of text, of `columns`, the frame's. A column that may hold `None` needs them for the
    /// `nunique` of anything but floats and for every reduction of text but the count.
    pub(crate) fn needs_no_sort(
        &self,
        columns: &[Column<'db>],
        reductions: &[(NodeId, String, i128)],
    ) -> bool {
        reductions.iter().all(|(_, read, how)| {
            let read = columns.iter().find(|column| column.name == *read);
            match read.map(|read| read.element.kind(self.db)) {
                _ if *how == 10 => true,
                Some(TypeKind::Primitive(_)) => true,
                Some(TypeKind::Str) => matches!(*how, 5 | 11),
                Some(TypeKind::Optional(element)) => match element.kind(self.db) {
                    TypeKind::Primitive(Primitive::Float(_)) => true,
                    TypeKind::Primitive(Primitive::Integer(_) | Primitive::Bool) => *how != 11,
                    TypeKind::Str => *how == 5,
                    _ => false,
                },
                _ => false,
            }
        })
    }

    /// The key column `key` as whole numbers, when it is one of `i64`, `bool` or `str`: a `bool`
    /// as 0 or 1, a text as the number `text_codes` gives it. For a column that may hold `None`,
    /// the rows with none have a number of their own (the library's `gaps_apart`), and the place of
    /// its validity bitmap comes second. `None` for any other column.
    pub(crate) fn whole_key(
        &mut self,
        (key, column): &(Place, &Column<'db>),
        node: NodeId,
    ) -> Option<(Place, Option<Place>)> {
        let int = self.int_type();
        let (values, element, bits) = match column.element.kind(self.db) {
            &TypeKind::Optional(element) => {
                let bits = key.clone().project(Projection::Field(VALIDITY));
                let values = key.clone().project(Projection::Field(VALUES));
                (values, element, Some(bits))
            }
            _ => (key.clone(), column.element, None),
        };
        let whole = match element.kind(self.db) {
            TypeKind::Str => self.text_codes(values, node)?,
            TypeKind::Primitive(Primitive::Bool) => self.converted(values, element, int, node),
            _ if element == int => values,
            _ => return None,
        };
        let Some(bits) = bits else {
            return Some((whole, None));
        };
        let positions = self.positions_type();
        let arguments = vec![whole, bits.clone()];
        let apart = self.frame_call("gaps_apart", Vec::new(), arguments, positions, node)?;
        self.drop_later(apart);
        Some((Place::from(apart), Some(bits)))
    }

    /// The groups of the `count` rows of a frame by the whole numbers `key`, for reductions
    /// that need no sort: the library's `group_firsts` finds the first row of each without
    /// sorting the rows. With `bits`, the validity bitmap of a key that may hold `None`, the group
    /// of the rows with no key is left out, as pandas leaves it out.
    pub(crate) fn first_groups(
        &mut self,
        count: Local,
        (key, bits): (Place, Option<Place>),
        node: NodeId,
    ) -> Option<Groups> {
        let positions = self.positions_type();
        let read = vec![key.clone()];
        let mut order = self.frame_call("group_firsts", Vec::new(), read, positions, node)?;
        self.drop_later(order);
        if let Some(bits) = bits {
            let read = vec![bits, Place::from(order)];
            order = self.frame_call("present_rows", Vec::new(), read, positions, node)?;
            self.drop_later(order);
        }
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

    /// The arguments written in the call `call`, in order, keywords included.
    pub(crate) fn written(&self, call: NodeId) -> Vec<NodeId> {
        self.tree
            .child(call, Role::Arguments)
            .into_iter()
            .flat_map(|list| self.tree.children_with(list, Role::Item))
            .collect()
    }

    /// The value of the argument `argument`: what follows `name=` for a keyword, and the
    /// argument itself otherwise.
    pub(crate) fn keyword_value(&self, argument: NodeId) -> NodeId {
        (self.tree.kind(argument) == SyntaxKind::Keyword)
            .then(|| self.tree.child(argument, Role::Value))
            .flatten()
            .unwrap_or(argument)
    }

    /// The text the string literal `node` writes, without its quotes.
    pub(crate) fn written_text(&self, node: NodeId) -> &'db str {
        let text = self.text_of(node);
        text.get(1..text.len().saturating_sub(1)).unwrap_or(text)
    }

    /// The column of `columns` that the string literal `node` names, with its position in
    /// the tuple that stores the frame.
    pub(crate) fn named_column(
        &self,
        columns: &'db [Column<'db>],
        node: NodeId,
    ) -> Option<(u32, &'db Column<'db>)> {
        let name = self.written_text(node);
        (0_u32..)
            .zip(columns)
            .find(|(_, column)| column.name == name)
    }
}
