//! Sorting the rows of a frame (decision 0045, roadmap 3.13.5): `df.sort_values(...)`, a new
//! frame with the same columns and the rows in the order of one or more of them.
//!
//! The sort is Baryon code in the standard library's `<std>/frames.byn` (decision 0038): a
//! stable merge sort of row positions by one column. Sorting by several columns is that sort
//! once for each, the last column first, since a stable sort keeps the order the sorts
//! before it made among equal values. Then `taken` copies each column in the final order.
//! The cost is `n log n` comparisons for each column sorted by, and one copy of the frame.
//!
//! A column of `str` is sorted by integers that stand for its text, which the library's
//! `text_numbers` gives (`<std>/frame_keys.byn`): a few passes over that column, a sort of its
//! different texts, and two arrays of `n` integers.
//!
//! A column that may hold `None` is sorted by the values that are there, and its rows that
//! hold `None` come last in both directions, in the order they had (decision 0045): the row
//! positions are split in two by the validity bitmap, the first part is sorted, and the two
//! are put end to end again, three more arrays of positions. `na_position="first"` (roadmap
//! 3.13.16) puts the rows with a missing value first instead: the rows that hold `None`, then
//! those that hold NaN, which costs one more pass over a column of real numbers.

use crate::builder::Builder;
use crate::optional_arrays::VALUES;
use mir::{Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Float, Integer, Primitive, Type, TypeKind};

/// The field of a `Time` that holds its Julian date's whole days, `jd1`.
const DAYS: u32 = 0;
/// The field of a `Time` that holds the rest of its Julian date, `jd2`.
const PART_OF_DAY: u32 = 1;

impl<'db> Builder<'db> {
    /// The call `call` of `sort_values` on the frame `frame`, into `place`. The checker has
    /// made sure of the columns named and of `ascending`. `node` is the call, or the
    /// `[["a", "b"]]` that picks columns of it, and only the columns of `node` are copied.
    pub(crate) fn frame_sort(&mut self, place: Place, frame: NodeId, call: NodeId, node: NodeId) {
        let written: Vec<NodeId> = self
            .tree
            .child(call, Role::Arguments)
            .into_iter()
            .flat_map(|list| self.tree.children_with(list, Role::Item))
            .collect();
        let (mut by, mut ascending, mut first) = (None, None, false);
        for argument in written {
            if self.tree.kind(argument) != SyntaxKind::Keyword {
                by = Some(argument);
                continue;
            }
            let value = self.tree.child(argument, Role::Value);
            let name = self.tree.child(argument, Role::Name);
            match name.map(|name| self.text_of(name)) {
                Some("by") => by = value,
                Some("ascending") => ascending = value,
                Some("na_position") => {
                    first = value.is_some_and(|value| self.written_text(value) == "first");
                }
                _ => {}
            }
        }
        let Some(by) = by else {
            return self.unsupported(node, "this sort");
        };
        let keys = self.listed(by);
        // The directions are computed first, in the order written, each once.
        let directions: Vec<Local> = ascending
            .map(|ascending| self.listed(ascending))
            .unwrap_or_default()
            .into_iter()
            .map(|direction| {
                let operand = self.operand(direction);
                self.held(self.boolean_type(), operand, direction)
            })
            .collect();
        let source = self.borrow(frame);
        let by = (keys.as_slice(), directions.as_slice(), first);
        let Some(order) = self.sorted_rows((frame, &source), by, node) else {
            return;
        };
        self.each_column(place, frame, &source, ("taken", &Place::from(order)), node);
    }

    /// The rows of the frame `frame`, borrowed at `source`, in the order of the columns `keys`,
    /// each a name written in the program, in the directions of the same places, the one direction
    /// given or rising for none, and with missing values first when `first`. The positions are
    /// dropped when the statement of `node` ends. `None` after a report.
    fn sorted_rows(
        &mut self,
        (frame, source): (NodeId, &Place),
        (keys, directions, first): (&[NodeId], &[Local], bool),
        node: NodeId,
    ) -> Option<Local> {
        let columns = self.frame_columns(frame)?;
        let rising = self.held_flag(true, node);
        let count = self.counted_rows(frame, source, node);
        let positions = self.positions_type();
        let start = vec![Place::from(count)];
        let mut order = self.frame_call("row_positions", Vec::new(), start, positions, node)?;
        self.drop_later(order);
        for (index, &key) in keys.iter().enumerate().rev() {
            let Some((position, column)) = self.named_column(columns, key) else {
                self.unsupported(key, "this column to sort by");
                return None;
            };
            // One direction is for every column; a list gives one for each.
            let direction = match directions {
                [] => rising,
                [one] => *one,
                several => several.get(index).copied().unwrap_or(rising),
            };
            let values = source.clone().project(Projection::Field(position));
            order = self.ordered_by(values, column.element, (order, direction, first), key)?;
        }
        Some(order)
    }

    /// The call `node` of `nlargest`, when `largest`, or `nsmallest` on the frame `frame`, into
    /// `place`: the first rows of that sort. Cost: that of `sort_values`, and a copy of the rows
    /// given.
    pub(crate) fn extreme_rows(
        &mut self,
        place: Place,
        (frame, largest): (NodeId, bool),
        node: NodeId,
    ) {
        let (positional, _) = self.call_arguments(node);
        let given = |builder: &Self, at: usize, name: &str| {
            let written = positional.get(at).copied();
            written.or_else(|| builder.keyword_of(node, name))
        };
        let (Some(count), Some(by)) = (given(self, 0, "n"), given(self, 1, "columns")) else {
            return self.unsupported(node, "this method of a `DataFrame`");
        };
        let int = self.int_type();
        let count = self.operand_as(count, int);
        let count = Place::from(self.held(int, count, node));
        let direction = self.held_flag(!largest, node);
        let source = self.borrow(frame);
        let keys = self.listed(by);
        let sorted = self.sorted_rows((frame, &source), (&keys, &[direction], false), node);
        let Some(order) = sorted else {
            return;
        };
        let positions = self.positions_type();
        let read = vec![Place::from(order), count];
        let Some(rows) = self.frame_call("leading_rows", Vec::new(), read, positions, node) else {
            return;
        };
        self.drop_later(rows);
        self.each_column(place, frame, &source, ("taken", &Place::from(rows)), node);
    }

    /// The row positions `by.0` put in the order of the column stored at `values`, whose
    /// elements are `element`s, rising when the `bool` local `by.1` is true, with the rows
    /// that hold a missing value first when `by.2`, as `na_position="first"` asks: one
    /// stable sort by one key of `sort_values`, at `key`. The new positions are dropped when the
    /// statement ends. `None` after a report.
    ///
    /// A column of `str` is sorted by the integers that stand for its text. A column that
    /// may hold `None` is sorted by the values that are there, and the rows that hold `None`
    /// go last in both directions, in the order they had. Put first, the rows that hold
    /// `None` come before those that hold NaN, the mirror of their order when last; the
    /// library's `missing_first` moves the NaN rows of a column of real numbers.
    fn ordered_by(
        &mut self,
        values: Place,
        element: Type<'db>,
        (mut order, direction, first): (Local, Local, bool),
        key: NodeId,
    ) -> Option<Local> {
        if self.is_object(element) {
            // A time is a whole or half day and the rest of one, from -0.5 to 0.5, so the days
            // decide and the rest orders equal days: a stable sort by the rest, then by the days.
            let float = self.float_type();
            for part in [PART_OF_DAY, DAYS] {
                let values = values.clone().project(Projection::Field(part));
                order = self.ordered_by(values, float, (order, direction, first), key)?;
            }
            return Some(order);
        }
        let positions = self.positions_type();
        let (mut values, mut element, mut order) = (values, element, order);
        let mut gone = None;
        if let &TypeKind::Optional(inner) = element.kind(self.db) {
            let (there, rest) = self.split_missing(&values, order, key)?;
            values = values.project(Projection::Field(VALUES));
            element = inner;
            order = there;
            gone = Some(rest);
        }
        if matches!(element.kind(self.db), TypeKind::Str) {
            values = self.text_codes(values, key)?;
            element = self.int_type();
        }
        if let Some(dated) = self.dated(element) {
            values = self.dated_ranks(values, dated, key)?;
            element = self.int_type();
        }
        let flags = matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool));
        let (function, type_arguments) = if flags {
            ("ordered_flags", Vec::new())
        } else {
            ("ordered", vec![element])
        };
        let floats = matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Float(_))
        );
        let column = values.clone();
        let arguments = vec![values, Place::from(order), Place::from(direction)];
        let mut sorted = self.frame_call(function, type_arguments, arguments, positions, key)?;
        self.drop_later(sorted);
        if first && floats {
            let arguments = vec![column, Place::from(sorted)];
            sorted = self.frame_call("missing_first", vec![element], arguments, positions, key)?;
            self.drop_later(sorted);
        }
        if let Some(gone) = gone {
            let mut ends = vec![Place::from(sorted), Place::from(gone)];
            if first {
                ends.reverse();
            }
            let int = self.int_type();
            sorted = self.frame_call("joined", vec![int], ends, positions, key)?;
            self.drop_later(sorted);
        }
        Some(sorted)
    }

    /// `a.argsort()` on the rank-1 array `array`, into `place`: the positions of its elements
    /// in rising order, with equal elements in the order they stand in and NaN last. It is
    /// the sort `sort_values` uses, on one column that is the array. Cost: about `n`
    /// steps, on every core for a long array of floats, or `n log n` comparisons
    /// (`<std>/frame_order.byn`), and up to six arrays of `n` numbers. A text array is
    /// put in the order of Python's `<` on `str` by [`Builder::text_codes`]. An array with
    /// missing values has the positions of its `None`s last, after any NaN, in the order
    /// they stand in, as a column of `sort_values` has: three more arrays of positions.
    pub(crate) fn array_argsort(&mut self, place: Place, array: NodeId, node: NodeId) {
        let int = self.int_type();
        let positions = self.ty(node);
        let whole = self.borrow(array);
        let (mut source, mut element, count) =
            if let Some(inner) = self.optional_array_element(array) {
                let values = whole.clone().project(Projection::Field(VALUES));
                (
                    values,
                    inner,
                    self.optional_array_length(&whole, inner, node),
                )
            } else if self.is_text_array(array) {
                let text = Type::new(self.db, TypeKind::Str);
                (whole.clone(), text, self.text_array_length(&whole, node))
            } else if let TypeKind::Array { element, .. } = self.ty(array).kind(self.db) {
                let count = self.temporary(int, node);
                self.assign(Place::from(count), Rvalue::Length(whole.clone(), 0), node);
                (whole.clone(), *element, Operand::Copy(Place::from(count)))
            } else {
                return self.unsupported(node, "`argsort` of this value");
            };
        let start = vec![Place::from(self.held(int, count, node))];
        let Some(mut order) = self.frame_call("row_positions", Vec::new(), start, positions, node)
        else {
            return;
        };
        self.drop_later(order);
        // The positions of the `None`s are set aside and put after the sorted rest.
        let mut gone = None;
        if self.optional_array_element(array).is_some() {
            let Some((there, rest)) = self.split_missing(&whole, order, node) else {
                return;
            };
            order = there;
            gone = Some(rest);
        }
        // A text array is sorted by the whole numbers that stand for its text.
        if matches!(element.kind(self.db), TypeKind::Str) {
            let Some(codes) = self.text_codes(source, node) else {
                return;
            };
            (source, element) = (codes, int);
        }
        // So is one of dates or spans.
        if let Some(dated) = self.dated(element) {
            let Some(ranks) = self.dated_ranks(source, dated, node) else {
                return;
            };
            (source, element) = (ranks, int);
        }
        let rising = Operand::Constant(Constant {
            ty: self.boolean_type(),
            value: ConstantValue::Bool(true),
        });
        let rising = self.held(self.boolean_type(), rising, node);
        let flags = matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool));
        let (function, type_arguments) = if flags {
            ("ordered_flags", Vec::new())
        } else {
            ("ordered", vec![element])
        };
        let arguments = vec![source, Place::from(order), Place::from(rising)];
        let Some(mut sorted) =
            self.frame_call(function, type_arguments, arguments, positions, node)
        else {
            return;
        };
        if let Some(gone) = gone {
            self.drop_later(sorted);
            let ends = vec![Place::from(sorted), Place::from(gone)];
            let Some(joined) = self.frame_call("joined", vec![int], ends, positions, node) else {
                return;
            };
            sorted = joined;
        }
        self.assign(place, Rvalue::Use(Operand::Move(Place::from(sorted))), node);
    }

    /// The type a column of `element`s is sorted as: `i64` for a shorter integer and `f64` for
    /// `f32`, which hold the same values in the same order and have the faster sorts of
    /// `<std>/frame_order.byn`, and any other type as itself.
    pub(crate) fn sorted_as(&self, element: Type<'db>) -> Type<'db> {
        match element.kind(self.db) {
            TypeKind::Primitive(Primitive::Float(Float::F32)) => self.float_type(),
            TypeKind::Primitive(Primitive::Integer(
                Integer::I8
                | Integer::I16
                | Integer::I32
                | Integer::U8
                | Integer::U16
                | Integer::U32,
            )) => self.int_type(),
            _ => element,
        }
    }

    /// The items of the list `node`, or `node` itself when it is not a list written out:
    /// `"price"` and `["price"]` both name one column.
    pub(crate) fn listed(&self, node: NodeId) -> Vec<NodeId> {
        if self.tree.kind(node) == SyntaxKind::List {
            self.tree.children_with(node, Role::Item).collect()
        } else {
            vec![node]
        }
    }
}
