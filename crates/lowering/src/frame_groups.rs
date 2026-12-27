//! Grouping the rows of a frame (decision 0045, roadmap 3.13.7):
//! `df.groupby(keys).agg(name=("column", "reduction"), ...)`, a new frame with one row for
//! each group: the key columns, then one column for each argument of `agg`.
//!
//! The work is Baryon code in the standard library's `<std>/frames.byn` (decision 0038). The keys,
//! whatever their types and however many, become one column of whole numbers
//! ([`Builder::group_key`], roadmap 3.13.45), and each reduction is one pass over one column that
//! takes each row to its key's place, on every core. Only when a reduction needs the rows of a
//! group next to each other ([`Builder::needs_no_sort`], roadmap 3.13.28, 3.13.31, 3.13.33 and
//! 3.13.44) are the rows sorted by those numbers first. The groups come out in the keys' order. The
//! library reduces `f64` and `i64` columns only, so a column of another number type is converted
//! here first, and the result converted back where pandas keeps the column's type. Cost for `n`
//! rows: a few passes for the keys, a sort of the different keys when they are texts, floats or far
//! apart, and one pass for each new column. A column of `str` reduced by `agg` is read as the
//! integers the library's `text_numbers` gives for its text. A row whose key is `None` is in no
//! group, and a column that may hold `None` is reduced by the values that are there
//! ([`Builder::group_optional`]).

use crate::builder::Builder;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{BinaryOperator, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Column, Float, Integer, Primitive, Type, TypeKind};

/// The reductions of `agg`, each at the number the library's `group_floats` and
/// `group_integers` know it by. `size` and `nunique` are counted by the
/// [`frame_group_counts`](crate::frame_group_counts) module, and `prod` and `quantile`, which is a
/// method alone, have library functions of their own.
pub(crate) const REDUCTIONS: [&str; 14] = [
    "sum", "min", "max", "first", "last", "count", "mean", "var", "std", "median", "size",
    "nunique", "prod", "quantile",
];

/// The number that stands for a function of the program among the numbers of [`REDUCTIONS`]
/// (roadmap 3.13.75).
pub(crate) const BY_FUNCTION: i128 = 100;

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
    /// The place of the column of whole numbers that stands for the keys: the library's
    /// `keyed_sums` reads it to sum each group in one pass over the rows (roadmap 3.13.21).
    /// `None` for groups made from other groups.
    pub(crate) key: Option<Place>,
    /// Whether `order` holds only the first row of each group, which is all that the library's
    /// `frame_sums.byn` needs of it (roadmap 3.13.28).
    pub(crate) firsts: bool,
    /// The place of the fraction that `quantile` was given, an `f64`, for that reduction alone.
    pub(crate) share: Option<Place>,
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
        let by_function = reductions.iter().any(|(.., how)| *how == BY_FUNCTION);
        let unsorted = !by_function && self.needs_no_sort(columns, &reductions);
        let share = self.quantile_share(&reductions, node);
        let Some(mut groups) = self.groups(count, &keys, unsorted, node) else {
            return;
        };
        groups.share = share;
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
                (BY_FUNCTION, Some(read)) => self.group_called(&groups, read, argument),
                (_, Some(read)) => match read.1.element.kind(self.db) {
                    TypeKind::Str | TypeKind::Struct(_) => {
                        self.group_text(&groups, read, how, argument)
                    }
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

    /// The place of the fraction the call `node` gives `quantile`, when that is its reduction: 0.5
    /// when it is left out. `None` for the other `reductions`.
    fn quantile_share(
        &mut self,
        reductions: &[(NodeId, String, i128)],
        node: NodeId,
    ) -> Option<Place> {
        reductions.first().filter(|(.., how)| *how == 13)?;
        let float = self.float_type();
        let share = match self.walk_given(node, 0, "q") {
            Some(share) => self.operand_as(share, float),
            None => Operand::Constant(Constant {
                ty: float,
                value: ConstantValue::Float(0.5_f64.to_bits()),
            }),
        };
        Some(Place::from(self.held(float, share, node)))
    }

    /// The `count` rows of a frame sorted into groups by `keys`, each a key column's place
    /// and its column: rows with a missing key left out, the rest sorted by the keys, and the
    /// start of each group found. When `unsorted` says that no reduction needs the rows in order,
    /// they are not sorted: the library's `group_firsts` finds the first row of each group.
    pub(crate) fn groups(
        &mut self,
        count: Local,
        keys: &[(Place, &Column<'db>)],
        unsorted: bool,
        node: NodeId,
    ) -> Option<Groups> {
        let positions = self.positions_type();
        let (key, known) = self.group_key(keys, unsorted, node)?;
        let floats = self.sorted_floats(keys, node)?;
        // Each function that gives an order has another that takes the one that is known first.
        let after = |known: &Option<Place>, arguments: Vec<Place>| {
            known.iter().cloned().chain(arguments).collect::<Vec<_>>()
        };
        let chosen = |plain, with_known| if known.is_some() { with_known } else { plain };
        let mut order = if unsorted {
            let function = chosen("group_firsts", "known_firsts");
            let read = after(&known, vec![key.clone(), floats.clone()]);
            self.frame_call(function, Vec::new(), read, positions, node)?
        } else {
            let function = chosen("row_positions", "known_rows");
            let start = after(&known, vec![Place::from(count)]);
            self.frame_call(function, Vec::new(), start, positions, node)?
        };
        self.drop_later(order);
        // The library has left out the rows with no float for the key already.
        let left_out =
            unsorted && matches!(keys, [(_, column)] if self.is_float_key(column.element));
        for key in keys.iter().filter(|_| !left_out) {
            order = self.keyed_rows(order, key, node)?;
        }
        if !unsorted {
            let function = chosen("key_order", "known_order");
            let arguments = after(&known, vec![key.clone(), Place::from(order), floats]);
            order = self.frame_call(function, Vec::new(), arguments, positions, node)?;
            self.drop_later(order);
        }
        // The rows of one key lie together, so the library finds where each run ends without
        // reading every row.
        let function = chosen("run_starts", "known_starts");
        let arguments = after(&known, vec![key.clone(), Place::from(order)]);
        let starts = self.frame_call(function, Vec::new(), arguments, positions, node)?;
        self.drop_later(starts);
        Some(Groups {
            order,
            starts,
            count,
            gaps: false,
            key: Some(key),
            firsts: unsorted,
            share: None,
        })
    }

    /// The place of a new array holding one value for each group of `groups`: the values of
    /// `read`, a column's place and its column, reduced the way `how` numbers, as the column
    /// `new` of the result. Integers are reduced as [`Builder::whole_through`] says
    /// where the result is an integer and as `f64` where it is a mean, a spread or a median; floats
    /// always as `f64`.
    pub(crate) fn group_column(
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
            (true, false) => ("group_integers", self.whole_through(column.element)),
            (true, true) => ("group_present_integers", self.whole_through(column.element)),
            (false, _) => ("group_floats", float),
        };
        let values = self.converted(values, column.element, through, node);
        // A sum (0) or a mean (6) of floats by one key of whole numbers is one pass over
        // the rows in the library's `keyed_sums`, which takes the key column too.
        let keyed = groups
            .key
            .clone()
            .filter(|_| !whole && matches!(how, 0 | 6));
        let code = Operand::Constant(Constant::integer(int, how));
        let code = self.held(int, code, node);
        let (order, starts) = (Place::from(groups.order), Place::from(groups.starts));
        let taken = groups.key.clone().filter(|_| groups.firsts);
        let (function, arguments) = if how == 9 {
            ("group_medians", self.side_by_side(groups, values, node))
        } else if how == 12 {
            let function = if whole {
                "group_whole_products"
            } else {
                "group_products"
            };
            (function, vec![values, order, starts])
        } else if how == 13 {
            let mut read = self.side_by_side(groups, values, node);
            read.push(groups.share.clone()?);
            ("group_quantiles", read)
        } else if let Some(key) = keyed {
            let firsts = Place::from(self.held_flag(groups.firsts, node));
            let read = vec![values, key, order, starts, firsts, Place::from(code)];
            ("keyed_sums", read)
        } else if let Some(key) = taken {
            let function = match how {
                _ if whole => "keyed_integers",
                7 | 8 => "keyed_spreads",
                _ => "keyed_floats",
            };
            (
                function,
                vec![values, key, order, starts, Place::from(code)],
            )
        } else {
            (function, vec![values, order, starts, Place::from(code)])
        };
        let array = self.array_of(through);
        let types = if whole { vec![through] } else { Vec::new() };
        let reduced = self.frame_call(function, types, arguments, array, node)?;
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
    /// Numbers of one key's groups that are not sorted are reduced by
    /// [`Builder::unsorted_optional`]. Otherwise the rows where the column is `None` leave the
    /// groups (the library's `present_rows` and `present_starts`), and the values that stay are
    /// reduced as a column of them would be ([`Builder::group_column`]). Where the checker made
    /// `new` a column that may hold `None`, for `min`, `max`, `first` and `last`, the library's
    /// `group_bits` marks the groups left with no value as `None`. Cost: two more passes over the
    /// rows.
    pub(crate) fn group_optional(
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
        if groups.firsts {
            return self.unsorted_optional(groups, (stored, element), how, new, node);
        }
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
        match self.with_bits(given, reduced.local, marks, node) {
            Operand::Move(column) => Some(column),
            _ => None,
        }
    }

    /// The place of a new array holding one value for each group of `groups`: the texts or
    /// the times of `read`, a column of them, reduced the way `how` numbers. `count` (5) is the
    /// size of each group, which `group_integers` gives for any column, here the rows'
    /// positions. For the others the library's `group_rows` picks one row of each group, which
    /// `text_taken` copies for texts and `taken` for times: `min` (1) and `max` (2) by the whole
    /// numbers that `text_numbers` gives a column of texts and `ranked` one of times, `first` (3)
    /// and `last` (4) by the groups alone. Cost: one pass and the copy, and for `min` and `max`
    /// a sort of the column.
    pub(crate) fn group_text(
        &mut self,
        groups: &Groups,
        (values, column): (Place, &Column<'db>),
        how: i128,
        node: NodeId,
    ) -> Option<Place> {
        let int = self.int_type();
        let positions = self.positions_type();
        if how == 5 && groups.firsts {
            return self.group_sizes(groups, node);
        }
        let compared = match how {
            1 | 2 if self.is_object(column.element) => {
                let ranked = ("ranked", column.element);
                let ranks = self.object_call(ranked, vec![values.clone()], positions, node)?;
                self.drop_later(ranks);
                Place::from(ranks)
            }
            1 | 2 if let Some(dated) = self.dated(column.element) => {
                self.dated_ranks(values.clone(), dated, node)?
            }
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
            let counts = self.frame_call(function, vec![int], arguments, positions, node)?;
            return Some(Place::from(counts));
        }
        let rows = self.frame_call("group_rows", Vec::new(), arguments, positions, node)?;
        self.drop_later(rows);
        let taken = self.taken_column(values, column, Place::from(rows), node)?;
        Some(Place::from(taken))
    }

    /// The type a column of `element`s, whole numbers or `bool`s, is reduced as where the result is
    /// whole: `u64` as it is, since no signed number holds every `u64`, and any other as `i64`.
    pub(crate) fn whole_through(&self, element: Type<'db>) -> Type<'db> {
        match element.kind(self.db) {
            TypeKind::Primitive(Primitive::Integer(Integer::U64)) => element,
            _ => self.int_type(),
        }
    }

    /// The place of the array `array`, whose elements are `from`, with its elements as `to`:
    /// `array` itself when the two are one type, and otherwise a new array, dropped when the
    /// statement ends. Dates and spans become the whole numbers that order them. Cost: one pass, and
    /// the new array.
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
        if let Some(dated) = self.dated(from) {
            return self
                .dated_ranks(array.clone(), dated, node)
                .unwrap_or(array);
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
