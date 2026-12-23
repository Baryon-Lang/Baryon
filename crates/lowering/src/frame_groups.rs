//! Grouping the rows of a frame (decision 0045, roadmap 3.13.7):
//! `df.groupby(keys).agg(name=("column", "reduction"), ...)`, a new frame with one row for
//! each group: the key columns, then one column for each argument of `agg`.
//!
//! The work is Baryon code in the standard library's `<std>/frames.byn` (decision 0038).
//! The rows are sorted by the keys with the stable sort `sort_values` uses, so the rows of a
//! group are next to each other and the groups come out in the keys' order; then each
//! reduction is one pass over one column. The library reduces `f64` and `i64` columns only,
//! so a column of another number type is converted here first, and the result converted
//! back where pandas keeps the column's type. Cost for `n` rows: `n log n` comparisons for
//! each key column, and one pass for each new column. One key that is sorted as whole
//! numbers takes shorter ways, with the same results (roadmap 3.13.21): the library's
//! `run_starts` finds where each group starts without reading every row, and its
//! `keyed_sums` sums floats in one pass over the rows as they are stored, on every core. When
//! every reduction is such a sum or mean, the rows are not sorted either (roadmap 3.13.27).
//! A key of `str`
//! is grouped by the
//! integers the library's `text_codes` gives for its text, and copied with `text_taken`; a
//! column of `str` reduced by `agg` is read as those integers too. A row whose key is `None`
//! is in no group, and a column that may hold `None` is reduced by the values that are there
//! ([`Builder::group_optional`]).

use crate::builder::Builder;
use crate::frames::erase;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Float, Integer, Primitive, Type, TypeKind};

/// The reductions of `agg`, each at the number the library's `group_floats` and
/// `group_integers` know it by. The last two, `size` and `nunique`, are counted by the
/// [`frame_group_counts`](crate::frame_group_counts) module.
pub(crate) const REDUCTIONS: [&str; 12] = [
    "sum", "min", "max", "first", "last", "count", "mean", "var", "std", "median", "size",
    "nunique",
];

/// The rows of a frame sorted into groups: what each reduction reads.
pub(crate) struct Groups {
    /// The local holding the rows' positions, sorted by the keys.
    pub(crate) order: Local,
    /// The local holding where each group starts in `order`, and last where `order` ends.
    pub(crate) starts: Local,
    /// The local holding how many rows the frame has, those left out of `order` included.
    pub(crate) count: Local,
    /// Whether a group may have no rows, which the groups of a column that may hold `None`
    /// may once its `None`s are left out. The library's `group_integers` reads the first
    /// row of every group, so such groups go through `group_present_integers`.
    pub(crate) gaps: bool,
    /// The key column's place when the rows are grouped by one column of whole numbers:
    /// the library's `keyed_sums` reads it to sum each group in one pass over the rows
    /// (roadmap 3.13.21). `None` for several keys, a key of floats, or groups made from
    /// other groups.
    pub(crate) key: Option<Place>,
    /// Whether `order` holds only the first row of each group, which is all that `keyed_sums`
    /// needs of it (roadmap 3.13.27).
    pub(crate) firsts: bool,
}

impl<'db> Builder<'db> {
    /// The call `node`, `frame.groupby(...).agg(...)`, into `place`. The checker has made
    /// sure of every column and reduction named.
    pub(crate) fn frame_agg(&mut self, place: Place, frame: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let (Some(columns), Some(result)) = (self.frame_columns(frame), self.frame_columns(node))
        else {
            return self.unsupported(node, "this `groupby`");
        };
        let grouping = self.grouping_call(node);
        let Some((by, sorted)) = grouping.and_then(|call| self.grouping_arguments(call)) else {
            return self.unsupported(node, "this `groupby`");
        };
        let source = self.borrow(frame);
        let mut keys = Vec::new();
        for key in self.listed(by) {
            let Some((position, column)) = self.named_column(columns, key) else {
                return self.unsupported(key, "this column to group by");
            };
            keys.push((source.clone().project(Projection::Field(position)), column));
        }
        let count = self.counted_rows(frame, &source, node);
        let Some(reductions) = self.group_reductions(node, &result[keys.len()..]) else {
            return self.unsupported(node, "this reduction of a grouping");
        };
        let sums = self.only_sums(columns, &reductions, &result[keys.len()..]);
        let Some(groups) = self.groups(count, &keys, sums, node) else {
            return;
        };
        let positions = self.positions_type();
        let arguments = vec![Place::from(groups.order), Place::from(groups.starts)];
        let Some(firsts) = self.frame_call("group_keys", Vec::new(), arguments, positions, node)
        else {
            return;
        };
        self.drop_later(firsts);
        // With `sort=False` the groups come in the order their first rows have.
        let Some((firsts, turn)) = self.first_seen(firsts, sorted, node) else {
            return;
        };
        let mut made = Vec::with_capacity(result.len());
        for (key, column) in &keys {
            let rows = ("taken", &Place::from(firsts));
            let Some(taken) = self.chosen_column(key.clone(), column, rows, node) else {
                return;
            };
            made.push(taken);
        }
        for ((argument, read, how), new) in reductions.into_iter().zip(&result[keys.len()..]) {
            let found = (0_u32..)
                .zip(columns)
                .find(|(_, column)| column.name == read);
            let read = found.map(|(position, column)| {
                (source.clone().project(Projection::Field(position)), column)
            });
            let column = match (how, read) {
                (10, _) => self.group_sizes(&groups, argument),
                (_, None) => return self.unsupported(argument, "this column of a grouping"),
                (11, Some(read)) => self.group_distinct(&groups, read, argument),
                (_, Some(read)) => match read.1.element.kind(self.db) {
                    TypeKind::Str => self.group_text(&groups, read, how, argument),
                    TypeKind::Optional(_) => self.group_optional(&groups, read, how, new, argument),
                    _ => self.group_column(&groups, read, how, new, argument),
                },
            };
            let Some(column) = column else {
                return;
            };
            let column = match &turn {
                Some(turn) => {
                    self.drop_later(column.local);
                    self.chosen_column(column, new, ("taken", turn), argument)
                }
                None => Some(Operand::Move(column)),
            };
            let Some(column) = column else {
                return;
            };
            made.push(column);
        }
        self.assign(place, Rvalue::Aggregate(ty, made), node);
    }

    /// The `count` rows of a frame sorted into groups by `keys`, each a key column's place
    /// and its column: rows with a missing key left out, the rest sorted by the keys, the
    /// last key first, and the start of each group found. When `sums` says that `keyed_sums`
    /// makes every reduction, one key of whole numbers is not sorted: the library's
    /// `group_firsts` finds the first row of each group.
    pub(crate) fn groups(
        &mut self,
        count: Local,
        keys: &[(Place, &Column<'db>)],
        sums: bool,
        node: NodeId,
    ) -> Option<Groups> {
        let positions = self.positions_type();
        let boolean = self.boolean_type();
        if let (true, [key]) = (sums, keys)
            && let Some(key) = self.whole_key(key, node)
        {
            return self.first_groups(count, key, node);
        }
        let start = vec![Place::from(count)];
        let mut order = self.frame_call("row_positions", Vec::new(), start, positions, node)?;
        self.drop_later(order);
        // A `bool` key is sorted and compared as the integers 0 and 1, and a key of `str`
        // as the integers that stand for its text.
        let int = self.int_type();
        let mut sorted: Vec<(Place, Type<'db>)> = Vec::with_capacity(keys.len());
        for (key, column) in keys {
            sorted.push(match column.element.kind(self.db) {
                // A row whose key is `None` belongs to no group, as in pandas, so it leaves
                // `order` here and the key is then compared by its values alone.
                &TypeKind::Optional(element) => {
                    let bits = key.clone().project(Projection::Field(VALIDITY));
                    let arguments = vec![bits, Place::from(order)];
                    order =
                        self.frame_call("present_rows", Vec::new(), arguments, positions, node)?;
                    self.drop_later(order);
                    let values = key.clone().project(Projection::Field(VALUES));
                    match element.kind(self.db) {
                        TypeKind::Primitive(Primitive::Bool) => {
                            (self.converted(values, element, int, node), int)
                        }
                        TypeKind::Str => (self.text_codes(values, node)?, int),
                        _ => (values, element),
                    }
                }
                TypeKind::Str => (self.text_codes(key.clone(), node)?, int),
                TypeKind::Primitive(Primitive::Bool) => {
                    (self.converted(key.clone(), column.element, int, node), int)
                }
                _ => (key.clone(), column.element),
            });
        }
        let rising = self.held_flag(true, node);
        for key in &sorted {
            if matches!(
                key.1.kind(self.db),
                TypeKind::Primitive(Primitive::Float(_))
            ) {
                let arguments = vec![key.0.clone(), Place::from(order)];
                let kept = self.frame_call("kept_rows", vec![key.1], arguments, positions, node)?;
                self.drop_later(kept);
                order = kept;
            }
        }
        for key in sorted.iter().rev() {
            let arguments = vec![key.0.clone(), Place::from(order), Place::from(rising)];
            order = self.frame_call("ordered", vec![key.1], arguments, positions, node)?;
            self.drop_later(order);
        }
        // One key of whole numbers: the sorted rows of one value lie together, so the
        // library finds where each run ends without reading every row.
        let key = match sorted.as_slice() {
            [(key, ty)] if *ty == int => Some(key.clone()),
            _ => None,
        };
        let starts = if let Some(key) = &key {
            let arguments = vec![key.clone(), Place::from(order)];
            self.frame_call("run_starts", Vec::new(), arguments, positions, node)?
        } else {
            let flags = self.array_of(boolean);
            let unmarked = vec![Place::from(order)];
            let mut marks = self.frame_call("no_marks", Vec::new(), unmarked, flags, node)?;
            self.drop_later(marks);
            for key in &sorted {
                let arguments = vec![key.0.clone(), Place::from(order), Place::from(marks)];
                marks = self.frame_call("group_marks", vec![key.1], arguments, flags, node)?;
                self.drop_later(marks);
            }
            let marks = vec![Place::from(marks)];
            self.frame_call("group_starts", Vec::new(), marks, positions, node)?
        };
        self.drop_later(starts);
        Some(Groups {
            order,
            starts,
            count,
            gaps: false,
            key,
            firsts: false,
        })
    }

    /// The place of a new array holding one value for each group of `groups`: the values of
    /// `read`, a column's place and its column, reduced the way `how` numbers, as the column
    /// `new` of the result. Integers are reduced as `i64` where the result is an integer and
    /// as `f64` where it is a mean, a spread or a median; floats always as `f64`.
    fn group_column(
        &mut self,
        groups: &Groups,
        (values, column): (Place, &Column<'db>),
        how: i128,
        new: &Column<'db>,
        node: NodeId,
    ) -> Option<Place> {
        let int = self.int_type();
        let float = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
        let is_float =
            |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Float(_)));
        let whole = !is_float(column.element) && !is_float(new.element);
        let (function, through) = match (whole, groups.gaps) {
            (true, false) => ("group_integers", int),
            (true, true) => ("group_present_integers", int),
            (false, _) => ("group_floats", float),
        };
        let values = self.converted(values, column.element, through, node);
        // A sum (0) or a mean (6) of floats by one key of whole numbers is one pass over
        // the rows in the library's `keyed_sums`, which takes the key column too.
        let keyed = groups
            .key
            .clone()
            .filter(|_| !whole && matches!(how, 0 | 6));
        let how = Operand::Constant(Constant::integer(int, how));
        let how = self.held(int, how, node);
        let (order, starts) = (Place::from(groups.order), Place::from(groups.starts));
        let (function, arguments) = if let Some(key) = keyed {
            let firsts = Place::from(self.held_flag(groups.firsts, node));
            let read = vec![values, key, order, starts, firsts, Place::from(how)];
            ("keyed_sums", read)
        } else {
            (function, vec![values, order, starts, Place::from(how)])
        };
        let array = self.array_of(through);
        let reduced = self.frame_call(function, Vec::new(), arguments, array, node)?;
        if through == new.element {
            return Some(Place::from(reduced));
        }
        self.drop_later(reduced);
        let result = self.converted_new(&Place::from(reduced), new.element, node);
        Some(Place::from(result))
    }

    /// The place of a new column holding one value for each group of `groups`: the values
    /// of `read`, a column that may hold `None`, reduced the way `how` numbers, as the
    /// column `new` of the result.
    ///
    /// The rows where the column is `None` leave the groups (the library's `present_rows`
    /// and `present_starts`), and the values that stay are reduced as a column of them
    /// would be ([`Builder::group_column`]). Where the checker made `new` a column that may
    /// hold `None`, for `min`, `max`, `first` and `last`, the library's `group_bits` marks
    /// the groups left with no value as `None`. Cost: two more passes over the rows.
    fn group_optional(
        &mut self,
        groups: &Groups,
        (stored, column): (Place, &Column<'db>),
        how: i128,
        new: &Column<'db>,
        node: NodeId,
    ) -> Option<Place> {
        let &TypeKind::Optional(element) = column.element.kind(self.db) else {
            return None;
        };
        let bits = stored.clone().project(Projection::Field(VALIDITY));
        let there = self.present_groups(groups, bits, node)?;
        let starts = there.starts;
        let values = Column {
            name: column.name.clone(),
            element,
        };
        let read = (stored.project(Projection::Field(VALUES)), &values);
        let text = matches!(element.kind(self.db), TypeKind::Str);
        let &TypeKind::Optional(given) = new.element.kind(self.db) else {
            if text {
                return self.group_text(&there, read, how, node);
            }
            return self.group_column(&there, read, how, new, node);
        };
        let plain = Column {
            name: new.name.clone(),
            element: given,
        };
        let reduced = if text {
            self.group_text(&there, read, how, node)?
        } else {
            self.group_column(&there, read, how, &plain, node)?
        };
        let bytes = self.array_of(Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U8)),
        ));
        let arguments = vec![Place::from(starts)];
        let marks = self.frame_call("group_bits", Vec::new(), arguments, bytes, node)?;
        let whole = erase(self.db, new.array(self.db));
        let parts = vec![Operand::Move(reduced), Operand::Move(Place::from(marks))];
        let column = self.temporary(whole, node);
        self.assign(Place::from(column), Rvalue::Aggregate(whole, parts), node);
        Some(Place::from(column))
    }

    /// The place of a new array holding one value for each group of `groups`: the texts of
    /// `read`, a column of `str`, reduced the way `how` numbers. `count` (5) is the size of
    /// each group, which `group_integers` gives for any column, here the rows' positions.
    /// For the others the library's `group_rows` picks one row of each group, whose texts
    /// `text_taken` copies: `min` (1) and `max` (2) by the whole numbers `text_codes` gives
    /// the column, `first` (3) and `last` (4) by the groups alone. Cost: one pass and the
    /// copy, and for `min` and `max` a sort of the column, comparing text.
    fn group_text(
        &mut self,
        groups: &Groups,
        (values, column): (Place, &Column<'db>),
        how: i128,
        node: NodeId,
    ) -> Option<Place> {
        let int = self.int_type();
        let positions = self.positions_type();
        let compared = match how {
            1 | 2 => self.text_codes(values.clone(), node)?,
            5 => {
                let count = vec![Place::from(groups.count)];
                let rows = self.frame_call("row_positions", Vec::new(), count, positions, node)?;
                self.drop_later(rows);
                Place::from(rows)
            }
            // `group_rows` does not read the numbers for the first or last row of a group.
            _ => Place::from(groups.order),
        };
        let how_held = Operand::Constant(Constant::integer(int, how));
        let how_held = self.held(int, how_held, node);
        let arguments = vec![
            compared,
            Place::from(groups.order),
            Place::from(groups.starts),
            Place::from(how_held),
        ];
        if how == 5 {
            // A group may be empty once the rows that hold `None` have left it.
            let function = if groups.gaps {
                "group_present_integers"
            } else {
                "group_integers"
            };
            let counts = self.frame_call(function, Vec::new(), arguments, positions, node)?;
            return Some(Place::from(counts));
        }
        let rows = self.frame_call("group_rows", Vec::new(), arguments, positions, node)?;
        self.drop_later(rows);
        let taken = self.taken_column(values, column, Place::from(rows), node)?;
        Some(Place::from(taken))
    }

    /// The place of the array `array`, whose elements are `from`, with its elements as `to`:
    /// `array` itself when the two are one type, and otherwise a new array, dropped when the
    /// statement ends. Cost: one pass, and the new array.
    pub(crate) fn converted(
        &mut self,
        array: Place,
        from: Type<'db>,
        to: Type<'db>,
        node: NodeId,
    ) -> Place {
        if from == to {
            return array;
        }
        let new = self.converted_new(&array, to, node);
        self.drop_later(new);
        Place::from(new)
    }

    /// A new array of rank 1 holding each element of `array` converted to the number type
    /// `to`, which the caller owns. An array made into `bool` is one of `i64`.
    pub(crate) fn converted_new(&mut self, array: &Place, to: Type<'db>, node: NodeId) -> Local {
        let length = self.temporary(self.int_type(), node);
        self.assign(Place::from(length), Rvalue::Length(array.clone(), 0), node);
        let length = Operand::Copy(Place::from(length));
        let is_flag = matches!(to.kind(self.db), TypeKind::Primitive(Primitive::Bool));
        let ty = self.array_of(to);
        let new = self.temporary(ty, node);
        self.assign(
            Place::from(new),
            Rvalue::NewArray(ty, vec![length.clone()]),
            node,
        );
        self.loop_nest(&[length], &mut Vec::new(), node, &mut |builder, indices| {
            let from = array.clone().project(Projection::Index(indices.to_vec()));
            let to_place = Place::from(new).project(Projection::Index(indices.to_vec()));
            let value = if is_flag {
                // A backend converts no number to `bool`; a flag is a number that is not 0.
                let zero = Operand::Constant(Constant::integer(builder.int_type(), 0));
                Rvalue::Binary(BinaryOperator::NotEqual, Operand::Copy(from), zero)
            } else {
                Rvalue::Convert(Operand::Copy(from), to)
            };
            builder.assign(to_place, value, node);
        });
        new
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

    /// The type of an array of rank 1 of `element`.
    pub(crate) fn array_of(&self, element: Type<'db>) -> Type<'db> {
        Type::new(self.db, TypeKind::Array { element, rank: 1 })
    }

    /// The type of an array of row positions, `Array[i64, 1]`.
    pub(crate) fn positions_type(&self) -> Type<'db> {
        self.array_of(Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        ))
    }
}
