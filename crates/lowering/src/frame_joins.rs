//! Joining two frames (decision 0045, roadmap 3.13.8): `left.merge(right, on=...)`, a new
//! frame with one row for each pair of rows whose key columns hold the same values.
//!
//! The work is Baryon code in the standard library (decision 0038). `matched_rows` of
//! `<std>/frame_lookup.byn` looks each row's key up among the other frame's (roadmap 3.13.27),
//! for a key given as one integer for each row. One key of numbers is that by itself. For any other
//! key the key columns of the two frames are put end to end, and `<std>/frame_keys.byn` makes them
//! one column of whole numbers (roadmap 3.13.45). Each column of the result is copied with `taken`,
//! or whole when the result has each of its rows once. Both frames are borrowed.
//! A key of `str` is joined on the integers the library's `text_numbers` gives for the text of
//! the two columns end to end, and a column of `str` is copied with `text_taken`. A key that
//! may hold `None` is joined as two columns ([`Builder::optional_keys`]), or, when it is the only
//! key and one of numbers, with one number in place of each `None`, and a column that
//! may hold `None` is copied with its validity bitmap. A key that `left_on=` and `right_on=`
//! give two names (roadmap 3.13.15) is matched the same way, and its two columns are then
//! copied like any column that is no key.
//!
//! `how="left"`, `"right"` and `"outer"` keep the rows that have no partner: `matched_rows` lists
//! the pairs of the first two and `outer_pairs` those of the last, and the
//! [`frame_outer`](crate::frame_outer) module builds the columns that then may hold `None`.
//! `how="cross"` lists every pair (roadmap 3.13.73). `validate=` looks for keys that repeat before
//! the rows are paired (roadmap 3.13.74).

use crate::builder::Builder;
use crate::frame_outer::Join;
use crate::frames::erase;
use crate::optional_arrays::{VALIDITY, VALUES};
use crate::text_arrays::{BYTES, OFFSETS};
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::{NodeId, SyntaxKind};
use types::{Column, Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The call `node`, `left.merge(right, on=...)` with `rest` the arguments after `left`
    /// as the checker recorded them, into `place`. The checker has made sure of the keys.
    pub(crate) fn frame_merge(
        &mut self,
        place: Place,
        left: NodeId,
        rest: &[NodeId],
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let Some(&right) = rest.first() else {
            return self.unsupported(node, "this `merge`");
        };
        let (Some(left_columns), Some(right_columns)) =
            (self.frame_columns(left), self.frame_columns(right))
        else {
            return self.unsupported(node, "this `merge`");
        };
        let Some(result) = self.frame_columns(node) else {
            return self.unsupported(node, "this `merge`");
        };
        let left_source = self.borrow(left);
        let right_source = self.borrow(right);
        // The columns of each key in the two frames, the left frame's first.
        let mut keys = Vec::new();
        let mut names = Vec::new();
        let [left_on, right_on] = ["left_on", "right_on"].map(|side| self.key_names(node, side));
        for (key, other) in left_on.into_iter().zip(right_on) {
            let (Some((left_at, column)), Some((right_at, found))) = (
                self.named_column(left_columns, key),
                self.named_column(right_columns, other),
            ) else {
                return self.unsupported(key, "this column to join on");
            };
            // A key with one name in both frames is one column of the result.
            if column.name == found.name {
                names.push(column.name.as_str());
            }
            let sides = [
                left_source.clone().project(Projection::Field(left_at)),
                right_source.clone().project(Projection::Field(right_at)),
            ];
            keys.push((sides, column.element, key));
        }
        let kind = self.join_kind(node);
        let count = self.counted_rows(left, &left_source, node);
        let rows = if keys.is_empty() {
            let others = self.counted_rows(right, &right_source, node);
            self.crossed_rows([count, others], node)
        } else {
            self.joined_rows(keys, count, kind, node)
        };
        let Some(rows) = rows.and_then(|rows| self.kept_pairs(rows, kind, node)) else {
            return;
        };
        let mut made = Vec::new();
        for (position, column) in (0_u32..).zip(left_columns) {
            let from = left_source.clone().project(Projection::Field(position));
            let given = result.get(made.len()).map(|column| column.element);
            let other = right_columns
                .iter()
                .position(|other| other.name == column.name)
                .and_then(|at| u32::try_from(at).ok())
                .filter(|_| names.contains(&column.name.as_str()));
            let taken = match other {
                // A key comes from whichever frame has the row.
                Some(other) => {
                    let other = right_source.clone().project(Projection::Field(other));
                    match kind {
                        Join::Inner | Join::Left => {
                            self.joined_column(from, column, (&rows, 0), (kind, given), node)
                        }
                        Join::Right => {
                            self.joined_column(other, column, (&rows, 1), (kind, given), node)
                        }
                        Join::Outer => self.either_key([from, other], column, &rows, node),
                    }
                }
                None => self.joined_column(from, column, (&rows, 0), (kind, given), node),
            };
            let Some(taken) = taken else {
                return;
            };
            made.push(taken);
        }
        for (position, column) in (0_u32..).zip(right_columns) {
            // The keys are already there; the right frame's would repeat them.
            if names.contains(&column.name.as_str()) {
                continue;
            }
            let from = right_source.clone().project(Projection::Field(position));
            let given = result.get(made.len()).map(|column| column.element);
            let Some(taken) = self.joined_column(from, column, (&rows, 1), (kind, given), node)
            else {
                return;
            };
            made.push(taken);
        }
        // `indicator=` adds a last column, which says where each row came from.
        if made.len() < result.len() {
            let texts = erase(self.db, Type::new(self.db, TypeKind::TextArray));
            let Some(marks) = self.frame_call("pair_marks", Vec::new(), rows.into(), texts, node)
            else {
                return;
            };
            made.push(Operand::Move(Place::from(marks)));
        }
        self.assign(place, Rvalue::Aggregate(ty, made), node);
    }

    /// The names of the keys of the `merge` call `node` in one of its frames: those of `on=`, which
    /// names each key once, or those of `side`, `left_on` or `right_on`. None for `how="cross"`,
    /// which has no key.
    fn key_names(&self, node: NodeId, side: &str) -> Vec<NodeId> {
        self.keyword_of(node, "on")
            .or_else(|| self.keyword_of(node, side))
            .map(|names| self.listed(names))
            .unwrap_or_default()
    }

    /// The column `column` of one of the two frames, stored at `from`, in a join of kind `kind`:
    /// its elements at the rows of that frame in the pairs, `rows.0` with the left frame's
    /// first, where `rows.1` is the frame's side, and `given` the type the result's elements have.
    /// The caller owns it. `None` after a report.
    ///
    /// The library gives no rows for the frame it reads in order when each of its rows is in
    /// one pair, as when every key is found once in the other frame, and the column is then
    /// copied whole.
    fn joined_column(
        &mut self,
        from: Place,
        column: &Column<'db>,
        (rows, side): (&[Place; 2], usize),
        (kind, given): (Join, Option<Type<'db>>),
        node: NodeId,
    ) -> Option<Operand<'db>> {
        if kind.leaves_gaps(side as i128) {
            return self.gap_column(from, (column.element, given?), &rows[side], node);
        }
        let in_order = usize::from(kind == Join::Right);
        if side != in_order {
            return self.chosen_column(from, column, ("taken", &rows[side]), node);
        }
        let int = self.int_type();
        let stored = erase(self.db, column.array(self.db));
        let made = Place::from(self.temporary(stored, node));
        let [given, pairs] = [&rows[side], &rows[1 - side]].map(|rows| {
            let length = self.temporary(int, node);
            self.assign(Place::from(length), Rvalue::Length(rows.clone(), 0), node);
            Operand::Copy(Place::from(length))
        });
        let whole = Place::from(self.temporary(self.boolean_type(), node));
        let differ = Rvalue::Binary(BinaryOperator::NotEqual, given, pairs);
        self.assign(whole.clone(), differ, node);
        let [copied, chosen, join] = [(); 3].map(|()| self.new_block());
        self.branch(Operand::Copy(whole), (copied, chosen), node);
        self.start(copied);
        let copy = self.column_copy(from.clone(), stored, node);
        self.assign(made.clone(), Rvalue::Use(copy), node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(chosen);
        let taken = self.chosen_column(from, column, ("taken", &rows[side]), node)?;
        self.assign(made.clone(), Rvalue::Use(taken), node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
        Some(Operand::Move(made))
    }

    /// The key columns that stand for one key of `merge` whose elements are `element`, from
    /// the key's column in each frame, `sides` with the left frame's first: one column for a
    /// key that holds no `None` ([`Builder::joined_key`]), and two for a key that may. Those
    /// two are whether each element is there, and its value with the filler under each
    /// `None`, so a `None` joins a `None` and no value, as a NaN joins a NaN. `None` after an
    /// error is reported.
    fn joined_keys(
        &mut self,
        sides: [Place; 2],
        element: Type<'db>,
        sort: bool,
        key: NodeId,
    ) -> Option<Vec<(Place, Type<'db>)>> {
        let &TypeKind::Optional(inner) = element.kind(self.db) else {
            return Some(vec![self.joined_key(sides, element, sort, key)?]);
        };
        if matches!(inner.kind(self.db), TypeKind::Str) {
            // Text is numbered over both frames at once, so the flags are made apart from
            // the values, which hold an empty text under each `None`.
            let [left, right] = sides;
            let flags = [
                Place::from(self.absence(&left, inner, key)?),
                Place::from(self.absence(&right, inner, key)?),
            ];
            let values = [left, right].map(|side| side.project(Projection::Field(VALUES)));
            let int = self.int_type();
            return Some(vec![
                self.joined_key(flags, int, sort, key)?,
                self.joined_key(values, inner, sort, key)?,
            ]);
        }
        let [left, right] = sides;
        let left = self.optional_keys(&left, inner, key)?;
        let right = self.optional_keys(&right, inner, key)?;
        let mut keys = Vec::with_capacity(2);
        for ((left_key, compared), (right_key, _)) in left.into_iter().zip(right) {
            keys.push(self.joined_key([left_key, right_key], compared, sort, key)?);
        }
        Some(keys)
    }

    /// The key column of the two frames end to end, `sides` with the left frame's first,
    /// whose elements are `element`, as a column the library's sort takes, and its element
    /// type: a key of `str` as the integers for its text (`joined_texts`, then `text_numbers`),
    /// a key of `bool` as the integers 0 and 1, and any other as it is. The new arrays are
    /// dropped when the statement ends. `None` after an error is reported.
    fn joined_key(
        &mut self,
        sides: [Place; 2],
        element: Type<'db>,
        sort: bool,
        key: NodeId,
    ) -> Option<(Place, Type<'db>)> {
        let int = self.int_type();
        if matches!(element.kind(self.db), TypeKind::Str) {
            let text = erase(self.db, Type::new(self.db, TypeKind::TextArray));
            let both =
                self.frame_call("joined_texts", Vec::new(), text_parts(&sides), text, key)?;
            self.drop_later(both);
            let codes = self.text_numbers(Place::from(both), sort, key)?;
            return Some((codes, int));
        }
        if let Some(both) = self.objects_joined(&sides, element, key) {
            // Ranked together, so that a naive date in one frame meets an aware one in the other,
            // and a time in one scale the same moment in another.
            self.drop_later(both);
            return Some((self.object_ranks(&Place::from(both), element, key)?, int));
        }
        let flag = matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool));
        let compared = if flag { int } else { element };
        let sides = sides.map(|side| self.converted(side, element, compared, key));
        let array = self.array_of(compared);
        let both = self.frame_call("joined", vec![compared], sides.to_vec(), array, key)?;
        self.drop_later(both);
        Some((Place::from(both), compared))
    }

    /// The rows of the left frame and those of the right one that a join of kind `kind` on
    /// `keys` pairs, two columns of positions of one length, with -1 for the frame that has no
    /// row. Each of `keys` is a key's column in each frame, its element type and where it is
    /// written; the left frame has `left_count` rows.
    ///
    /// The library's `matched_rows` looks the rows of one key of numbers up as they are, and its
    /// `matched_ids` those of any other key by the number [`Self::key_ids`] gives it. An outer
    /// join, whose rows follow the sorted keys, takes `outer_pairs`. `None` after an error is
    /// reported.
    fn joined_rows(
        &mut self,
        keys: Vec<([Place; 2], Type<'db>, NodeId)>,
        left_count: Local,
        kind: Join,
        node: NodeId,
    ) -> Option<[Place; 2]> {
        let positions = self.positions_type();
        let pair = Type::new(self.db, TypeKind::Tuple(vec![positions; 2]));
        let how = Operand::Constant(Constant::integer(self.int_type(), kind as i128));
        let how = Place::from(self.held(self.int_type(), how, node));
        if kind != Join::Outer
            && let [(sides, element, key)] = keys.as_slice()
            && let Some([left, right]) = self.key_codes(sides, *element, *key)
        {
            if !self.keys_validated("valid_keys", vec![left.clone(), right.clone()], node) {
                return None;
            }
            let arguments = vec![left, right, how];
            let rows = self.frame_call("matched_rows", Vec::new(), arguments, pair, node)?;
            return Some(self.both_rows(rows));
        }
        // Each key column of the two frames end to end, a `bool` key as the integers 0 and 1.
        let sort = kind == Join::Outer;
        let mut joined = Vec::with_capacity(keys.len());
        for (sides, element, key) in keys {
            joined.extend(self.joined_keys(sides, element, sort, key)?);
        }
        // Only an outer join needs its keys' order, or numbers close together: the others look them
        // up. Floats lie too far apart for that, and take numbers.
        let floats = joined
            .iter()
            .any(|(_, element)| self.is_float_key(*element));
        let ids = if sort || floats {
            self.key_ids(&joined, node)?
        } else {
            let mut numbers = Vec::with_capacity(joined.len());
            for (values, element) in joined {
                numbers.push(self.key_numbers(values, element, node)?);
            }
            self.folded_keys(numbers, false, node)?
        };
        let left_count = Place::from(left_count);
        if !self.keys_validated("valid_ids", vec![ids.clone(), left_count.clone()], node) {
            return None;
        }
        let (function, arguments) = match kind {
            Join::Outer => ("outer_pairs", vec![ids, left_count]),
            _ => ("matched_ids", vec![ids, left_count, how]),
        };
        let rows = self.frame_call(function, Vec::new(), arguments, pair, node)?;
        Some(self.both_rows(rows))
    }

    /// The two columns of positions in `rows`, a pair the library returned, which is dropped
    /// when the statement ends.
    pub(crate) fn both_rows(&mut self, rows: Local) -> [Place; 2] {
        self.drop_later(rows);
        [0, 1].map(|side| Place::from(rows).project(Projection::Field(side)))
    }

    /// One key of numbers of the two frames, its columns `sides` with elements `element`, as
    /// `i64`s that are equal exactly where two rows' keys are: a column of `i64` as it is, and
    /// for another number or a `bool` a new array, dropped when the statement ends. `None` for
    /// any other key, such as one of `str`, and after an error is reported. The rows of a key that
    /// may hold `None` where it does have one number that no key has (the library's `joined_gaps`).
    fn key_codes(
        &mut self,
        sides: &[Place; 2],
        element: Type<'db>,
        key: NodeId,
    ) -> Option<[Place; 2]> {
        if let &TypeKind::Optional(inner) = element.kind(self.db) {
            let values = sides
                .clone()
                .map(|side| side.project(Projection::Field(VALUES)));
            let [left, right] = self.key_codes(&values, inner, key)?;
            let [left_bits, right_bits] = sides
                .clone()
                .map(|side| side.project(Projection::Field(VALIDITY)));
            let positions = self.positions_type();
            let pair = Type::new(self.db, TypeKind::Tuple(vec![positions; 2]));
            let arguments = vec![left, left_bits, right, right_bits];
            let made = self.frame_call("joined_gaps", Vec::new(), arguments, pair, key)?;
            return Some(self.both_rows(made));
        }
        let TypeKind::Primitive(primitive) = element.kind(self.db) else {
            return None;
        };
        let (compared, coded) = match primitive {
            Primitive::Integer(Integer::U64) => (element, Some("unsigned_codes")),
            Primitive::Bool | Primitive::Integer(_) => (self.int_type(), None),
            Primitive::Float(_) => (self.float_type(), Some("float_codes")),
            Primitive::Complex(_) => return None,
        };
        let positions = self.positions_type();
        let mut numbers = Vec::with_capacity(2);
        for side in sides {
            let mut column = self.converted(side.clone(), element, compared, key);
            if let Some(function) = coded {
                let made = self.frame_call(function, Vec::new(), vec![column], positions, key)?;
                self.drop_later(made);
                column = Place::from(made);
            }
            numbers.push(column);
        }
        numbers.try_into().ok()
    }

    /// A number for each row of `keys`, columns of one length each with its element type:
    /// the same number for two rows exactly when every column holds the same value in both,
    /// two NaN counting as the same. The numbers are in the order of the keys and start at 0, in a
    /// range no wider than about the number of rows ([`Builder::key_numbers`], the library's
    /// `close_numbers`, `paired_keys` and `pair_rows`). `None` after an error is reported.
    pub(crate) fn key_ids(&mut self, keys: &[(Place, Type<'db>)], node: NodeId) -> Option<Place> {
        if let [(key, element)] = keys {
            let key = self.key_numbers(key.clone(), *element, node)?;
            let floats = self.is_float_key(*element);
            return self.numbered_keys("close_numbers", (key, floats), node);
        }
        let mut numbers = Vec::with_capacity(keys.len());
        for (key, element) in keys {
            let whole = self.key_numbers(key.clone(), *element, node)?;
            let float = self.float_type();
            let floats = self
                .is_float_key(*element)
                .then(|| self.converted(key.clone(), *element, float, node));
            numbers.push((whole, floats));
        }
        let (whole, _) = self.paired_columns(numbers, true, false, node)?;
        Some(whole)
    }

    /// The value the call `node` gives its keyword argument `name`, if it writes one.
    pub(crate) fn keyword_of(&self, node: NodeId, name: &str) -> Option<NodeId> {
        self.written(node)
            .into_iter()
            .filter(|&argument| self.tree.kind(argument) == SyntaxKind::Keyword)
            .find(|&argument| self.keyword_name(argument) == Some(name))
            .map(|argument| self.keyword_value(argument))
    }

    /// The name of the keyword argument `argument`, `on` in `on="symbol"`.
    pub(crate) fn keyword_name(&self, argument: NodeId) -> Option<&'db str> {
        self.tree
            .child(argument, syntax::Role::Name)
            .map(|name| self.text_of(name))
    }
}

/// The bytes and the offsets of each of two columns of text, `sides`, in turn: what the library's
/// functions that copy texts read.
pub(crate) fn text_parts(sides: &[Place; 2]) -> Vec<Place> {
    let part = |side: &Place, part: u32| side.clone().project(Projection::Field(part));
    sides
        .iter()
        .flat_map(|side| [part(side, BYTES), part(side, OFFSETS)])
        .collect()
}
