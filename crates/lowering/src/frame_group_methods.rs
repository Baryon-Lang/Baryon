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
use crate::frame_groups::{BY_FUNCTION, REDUCTIONS};
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Integer, Primitive, Type, TypeKind};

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
        if let Some(reductions) = self.column_reductions(node) {
            return Some(reductions);
        }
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
            let read = self.written_text(read).to_owned();
            // A function of the program is worked out for the values of each group.
            if self.transforming(how).is_some() {
                reductions.push((how, read, BY_FUNCTION));
                continue;
            }
            reductions.push((argument, read, numbered(self.written_text(how))?));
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
                // The product of a group is worked out from its rows in their order.
                _ if *how == 12 => false,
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

    /// The key of each row of a grouping by `keys`, each a key column's place and its column, as
    /// one column of whole numbers, equal for two rows exactly when their keys are and in the
    /// order of the keys ([`Builder::whole_key`]). Several columns are folded into one by the
    /// library's `paired_keys`. `unsorted` says that no reduction needs the rows sorted, for which
    /// the library's `group_numbers` numbers more keys than its `few_numbers`. The second result is
    /// what [`Builder::paired_columns`] knows of the rows' order. The new arrays are dropped when
    /// the statement ends. `None` after a report.
    pub(crate) fn group_key(
        &mut self,
        keys: &[(Place, &Column<'db>)],
        unsorted: bool,
        node: NodeId,
    ) -> Option<(Place, Option<Place>)> {
        let function = if unsorted {
            "group_numbers"
        } else {
            "few_numbers"
        };
        if let [(key, column)] = keys {
            let numbers = self.whole_key(key, column, node)?;
            // Floats, as whole numbers, lie far apart, and so may numbers.
            if !self.is_far_key(column.element, unsorted) {
                return Some((numbers, None));
            }
            let floats = self.is_float_key(column.element);
            let numbers = self.numbered_keys(function, (numbers, floats), node)?;
            return Some((numbers, None));
        }
        let mut whole = Vec::with_capacity(keys.len());
        for (key, column) in keys {
            let numbers = self.whole_key(key, column, node)?;
            let floats = if self.is_float_key(column.element) {
                Some(self.sorted_floats(&[(key.clone(), column)], node)?)
            } else {
                None
            };
            whole.push((numbers, floats));
        }
        let (folded, known) = self.paired_columns(whole, false, unsorted, node)?;
        if known.is_some() {
            return Some((folded, known));
        }
        let numbers = self.numbered_keys(function, (folded, false), node)?;
        Some((numbers, None))
    }

    /// One column of whole numbers for the columns `keys` of a grouping's key, each the place of
    /// its numbers and, for one of floats, that of the floats, as `paired_keys` gives them for two.
    /// With a key of floats the second result is what the library's `pair_rows` gives: the rows in
    /// the order of the numbers, when the floats are too different to be numbered without a sort.
    /// The columns are then folded from the last to the first, so that each step keeps the order of
    /// those before. With `close` the numbers lie in a range no wider than about the number of
    /// rows, and else those of keys with floats are as the library's `group_numbers` gives them for
    /// reductions that are `unsorted`, and as its `sorted_group_numbers` does for others.
    /// `None` after a report.
    pub(crate) fn paired_columns(
        &mut self,
        keys: Vec<(Place, Option<Place>)>,
        close: bool,
        unsorted: bool,
        node: NodeId,
    ) -> Option<(Place, Option<Place>)> {
        if keys.iter().all(|(_, floats)| floats.is_none()) {
            let numbers = keys.into_iter().map(|(key, _)| key).collect();
            return Some((self.folded_keys(numbers, close, node)?, None));
        }
        let positions = self.positions_type();
        let mut keys = keys.into_iter().rev();
        let (mut whole, mut whole_floats) = keys.next()?;
        let nothing = self.sorted_floats(&[], node)?;
        let empty = self.frame_call("no_known_rows", Vec::new(), Vec::new(), positions, node)?;
        self.drop_later(empty);
        let mut known = Place::from(empty);
        let last = keys.len().saturating_sub(1);
        for (at, (key, floats)) in keys.enumerate() {
            let closed = Place::from(self.held_flag(close && at == last, node));
            let few = Place::from(self.held_flag(!close && at == last, node));
            let unsorted = Place::from(self.held_flag(unsorted, node));
            let floats = [floats, whole_floats.take()];
            let floats = floats.map(|floats| floats.unwrap_or_else(|| nothing.clone()));
            for function in ["pair_rows", "pair_numbers"] {
                let mut arguments = vec![key.clone(), whole.clone()];
                arguments.extend(floats.iter().cloned());
                arguments.push(known.clone());
                if function == "pair_numbers" {
                    arguments.extend([closed.clone(), few.clone(), unsorted.clone()]);
                }
                let made = self.frame_call(function, Vec::new(), arguments, positions, node)?;
                self.drop_later(made);
                if function == "pair_rows" {
                    known = Place::from(made);
                } else {
                    whole = Place::from(made);
                }
            }
        }
        Some((whole, Some(known)))
    }

    /// The floats that the numbers [`Builder::group_key`] gives stand for, for the library's
    /// `key_order`: the column of a grouping by one key of floats, with NaN for each `None`, and
    /// an empty array for other keys.
    pub(crate) fn sorted_floats(
        &mut self,
        keys: &[(Place, &Column<'db>)],
        node: NodeId,
    ) -> Option<Place> {
        let float = self.float_type();
        if let [(key, column)] = keys
            && self.is_float_key(column.element)
        {
            return match column.element.kind(self.db) {
                &TypeKind::Optional(element) => self.nan_for_gaps(key, element, node),
                _ => Some(self.converted(key.clone(), column.element, float, node)),
            };
        }
        let nothing = self.array_of(float);
        let empty = self.frame_call("no_floats", Vec::new(), Vec::new(), nothing, node)?;
        self.drop_later(empty);
        Some(Place::from(empty))
    }

    /// What the library's `function`, `close_numbers`, `few_numbers` or `group_numbers`, gives for
    /// the column `keys` of whole numbers, which stand for floats when the flag beside them is
    /// set. The new array is dropped when the statement ends. `None` after a report.
    pub(crate) fn numbered_keys(
        &mut self,
        function: &str,
        (keys, floats): (Place, bool),
        node: NodeId,
    ) -> Option<Place> {
        let positions = self.positions_type();
        let arguments = vec![keys, Place::from(self.held_flag(floats, node))];
        let numbers = self.frame_call(function, Vec::new(), arguments, positions, node)?;
        self.drop_later(numbers);
        Some(Place::from(numbers))
    }

    /// Whether the numbers [`Builder::whole_key`] gives a key of `element`s may lie far apart and
    /// the reductions then need the library's `few_numbers` of them: floats always, and whole
    /// numbers when the rows are to be sorted, as the library's passes without a sort see to it
    /// themselves. `gaps_apart` has done it for a column that may hold `None`.
    fn is_far_key(&self, element: Type<'db>, unsorted: bool) -> bool {
        match element.kind(self.db) {
            TypeKind::Primitive(Primitive::Float(_)) => true,
            TypeKind::Primitive(Primitive::Integer(_)) => !unsorted,
            _ => false,
        }
    }

    /// Whether a key whose elements are `element`s is one of floats, which may hold `None`.
    pub(crate) fn is_float_key(&self, element: Type<'db>) -> bool {
        let element = match element.kind(self.db) {
            &TypeKind::Optional(element) => element,
            _ => element,
        };
        matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Float(_))
        )
    }

    /// One column of whole numbers for the key columns `keys`, which are of `i64`: the library's
    /// `paired_keys` of the first two, then of that and the third, and so on. With `close` the
    /// numbers of several columns lie in a range no wider than about the number of rows. `None`
    /// after a report, or for no keys.
    pub(crate) fn folded_keys(
        &mut self,
        keys: Vec<Place>,
        close: bool,
        node: NodeId,
    ) -> Option<Place> {
        let positions = self.positions_type();
        let count = keys.len();
        let mut keys = keys.into_iter();
        let mut whole = keys.next()?;
        for (at, key) in keys.enumerate() {
            let last = self.held_flag(close && at + 2 == count, node);
            let arguments = vec![whole, key, Place::from(last)];
            let paired = self.frame_call("paired_keys", Vec::new(), arguments, positions, node)?;
            self.drop_later(paired);
            whole = Place::from(paired);
        }
        Some(whole)
    }

    /// The key column `column`, stored at `key`, as whole numbers in the order of its elements and
    /// equal exactly where they are ([`Builder::key_numbers`]). For a column that may hold `None`
    /// the rows with none have a number of their own (the library's `gaps_apart`). `None` after a
    /// report.
    fn whole_key(&mut self, key: &Place, column: &Column<'db>, node: NodeId) -> Option<Place> {
        let &TypeKind::Optional(element) = column.element.kind(self.db) else {
            return self.key_numbers(key.clone(), column.element, node);
        };
        let bits = key.clone().project(Projection::Field(VALIDITY));
        let values = key.clone().project(Projection::Field(VALUES));
        let whole = self.key_numbers(values, element, node)?;
        let positions = self.positions_type();
        let floats = Place::from(self.held_flag(self.is_float_key(element), node));
        let arguments = vec![whole, bits, floats];
        let apart = self.frame_call("gaps_apart", Vec::new(), arguments, positions, node)?;
        self.drop_later(apart);
        Some(Place::from(apart))
    }

    /// The values at `values`, `element`s, as a column of `i64` in their order and equal exactly
    /// where they are: numbers of a shorter type and `bool`s converted, a text as the number
    /// `text_numbers` gives it, and floats and `u64`s as `float_codes` and `unsigned_codes` do. A
    /// new array is dropped when the statement ends. `None` after a report.
    pub(crate) fn key_numbers(
        &mut self,
        values: Place,
        element: Type<'db>,
        node: NodeId,
    ) -> Option<Place> {
        let (compared, function) = match element.kind(self.db) {
            TypeKind::Str => return self.text_codes(values, node),
            TypeKind::Primitive(Primitive::Integer(Integer::U64)) => (element, "unsigned_codes"),
            TypeKind::Primitive(Primitive::Float(_)) => (self.float_type(), "float_codes"),
            TypeKind::Primitive(Primitive::Bool | Primitive::Integer(_)) => {
                return Some(self.converted(values, element, self.int_type(), node));
            }
            _ if let Some(dated) = self.dated(element) => {
                return self.dated_ranks(values, dated, node);
            }
            _ => {
                self.unsupported(node, "a key of this type");
                return None;
            }
        };
        let column = self.converted(values, element, compared, node);
        let positions = self.positions_type();
        let numbers = self.frame_call(function, Vec::new(), vec![column], positions, node)?;
        self.drop_later(numbers);
        Some(Place::from(numbers))
    }

    /// The rows `order` without those whose key in the column `key`, a place and its column, is
    /// `None` or NaN: they belong to no group, as in pandas. The array is dropped when the
    /// statement ends. `None` after a report.
    pub(crate) fn keyed_rows(
        &mut self,
        order: Local,
        (key, column): &(Place, &Column<'db>),
        node: NodeId,
    ) -> Option<Local> {
        let positions = self.positions_type();
        let (mut order, mut values, mut element) = (order, key.clone(), column.element);
        if let &TypeKind::Optional(inner) = element.kind(self.db) {
            let bits = values.clone().project(Projection::Field(VALIDITY));
            let read = vec![bits, Place::from(order)];
            order = self.frame_call("present_rows", Vec::new(), read, positions, node)?;
            self.drop_later(order);
            values = values.project(Projection::Field(VALUES));
            element = inner;
        }
        if self.is_float_key(element) {
            let read = vec![values, Place::from(order)];
            order = self.frame_call("kept_rows", vec![element], read, positions, node)?;
            self.drop_later(order);
        }
        Some(order)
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

    /// The name or the choice `node` writes: the text of a string literal without its quotes, and
    /// that of a name as it stands, `price` in `df.price.value_counts()`.
    pub(crate) fn written_text(&self, node: NodeId) -> &'db str {
        let text = self.text_of(node);
        if self.tree.kind(node) != SyntaxKind::StringLiteral {
            return text;
        }
        text.get(1..text.len().saturating_sub(1)).unwrap_or(text)
    }

    /// The column of `columns` that `node`, a string literal or a name, gives, with its position in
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
