//! pandas's methods that walk down a column (roadmap 3.13.46): `a.shift(1)`, `a.rank()`,
//! `a.rolling(5).mean()` and the rest, and the same work inside each group of a grouping,
//! `df.groupby("key")["a"].shift(1)` and `df.groupby("key")["a"].transform("sum")`.
//!
//! The loops are in the library's `<std>/frame_walks.byn` and `<std>/frame_windows.byn`, which
//! take a column as `f64`s with NaN where nothing is there, and `starts`, where each group begins.
//! A whole column is one group. For a grouping the values of each group are put side by side first,
//! and the results put back into the frame's order.

use crate::builder::Builder;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Primitive, Type, TypeKind};

/// The rows of a column in its groups.
struct Grouped {
    /// The rows, those of one group side by side.
    order: Local,
    /// Where each group begins in `order`, and after the last where it ends.
    starts: Local,
    /// The number of rows of the frame.
    count: Local,
}

/// The ways `rank` places equal values, in the order the library numbers them.
const TIES: [&str; 5] = ["average", "min", "max", "first", "dense"];

impl<'db> Builder<'db> {
    /// The call `node` of `method`, `walk_shift` for `a.shift(1)` or `window_mean` for
    /// `a.rolling(5).mean()`, into `place`.
    pub(crate) fn column_walk(&mut self, place: Place, method: &str, array: NodeId, node: NodeId) {
        let made = match method.strip_prefix("window_") {
            Some(reduction) => self.window_reduced(reduction, node),
            None => self.walked(&method["walk_".len()..], array, node),
        };
        match made {
            Some(made) => self.assign(place, Rvalue::Use(Operand::Move(Place::from(made))), node),
            None => self.unsupported(node, "this method of a column"),
        }
    }

    /// The result of `array.method(...)`, the call `node`. `None` when the library is missing.
    fn walked(&mut self, method: &str, array: NodeId, node: NodeId) -> Option<Local> {
        let returns = self.ty(node);
        let element = match *self.ty(array).kind(self.db) {
            TypeKind::Array { element, .. } => element,
            _ if self.is_text_array(array) => Type::new(self.db, TypeKind::Str),
            _ => self.float_type(),
        };
        match method {
            "between" => return self.between(array, element, node),
            "shift" | "ffill" | "bfill"
                if matches!(self.elements_of(array).kind(self.db), TypeKind::Str) =>
            {
                return self.text_walked(method, array, node);
            }
            "mean" => {
                let source = self.borrow(array);
                return self.frame_call("share_true", Vec::new(), vec![source], returns, node);
            }
            "idxmax" | "argmax" => return self.extreme_place(array, true, node),
            "idxmin" | "argmin" => return self.extreme_place(array, false, node),
            "abs" | "tolist" | "to_list" => {
                let source = self.borrow(array);
                let (function, types) = match (method, element.kind(self.db)) {
                    ("abs", _) => ("absolute", vec![element]),
                    (_, TypeKind::Str) => ("listed_texts", Vec::new()),
                    _ => ("listed_numbers", vec![element]),
                };
                return self.frame_call(function, types, vec![source], returns, node);
            }
            _ => {}
        }
        // A rank and a running extreme read the elements as they are; the rest read floats.
        let kept = matches!(method, "rank" | "cummax" | "cummin")
            && matches!(self.ty(array).kind(self.db), TypeKind::Array { .. });
        let through = if kept { element } else { self.float_type() };
        let values = if kept {
            self.borrow(array)
        } else {
            self.column_floats(array, node)?
        };
        if method == "corr" {
            let other = self.walk_given(node, 0, "other")?;
            let read = vec![values, self.column_floats(other, node)?];
            return self.frame_call("together", Vec::new(), read, returns, node);
        }
        if matches!(method, "median" | "quantile") {
            let mut read = vec![values];
            let mut function = "median_there";
            if let Some(q) = self.walk_given(node, 0, "q") {
                let float = self.float_type();
                let q = self.operand_as(q, float);
                read.push(Place::from(self.held(float, q, node)));
                function = "quantile_there";
            }
            return self.frame_call(function, Vec::new(), read, returns, node);
        }
        let positions = self.positions_type();
        let count = self.temporary(self.int_type(), node);
        self.assign(Place::from(count), Rvalue::Length(values.clone(), 0), node);
        let read = vec![Place::from(count)];
        let starts = self.frame_call("one_group", Vec::new(), read.clone(), positions, node)?;
        self.drop_later(starts);
        if method == "rank" {
            let start = self.frame_call("row_positions", Vec::new(), read, positions, node)?;
            self.drop_later(start);
            let rising = Place::from(self.held_flag(true, node));
            let read = vec![values.clone(), Place::from(start), rising];
            let order = self.frame_call("ordered", vec![through], read, positions, node)?;
            self.drop_later(order);
            return self.ranked((values, through), (order, starts), node);
        }
        self.walked_column(method, (values, through), starts, node)
    }

    /// The row of the largest value of `array`, or of the smallest when not `largest`, the call
    /// `node`, among those that are there.
    fn extreme_place(&mut self, array: NodeId, largest: bool, node: NodeId) -> Option<Local> {
        let source = self.borrow(array);
        let (values, element, bits) = match self.optional_array_element(array) {
            Some(element) => (
                source.clone().project(Projection::Field(VALUES)),
                element,
                Some(source.project(Projection::Field(VALIDITY))),
            ),
            None => (source, self.element(self.ty(array)), None),
        };
        let positions = self.positions_type();
        let count = self.temporary(self.int_type(), node);
        self.assign(Place::from(count), Rvalue::Length(values.clone(), 0), node);
        let read = vec![Place::from(count)];
        let mut rows = self.frame_call("row_positions", Vec::new(), read, positions, node)?;
        self.drop_later(rows);
        if let Some(bits) = bits {
            let read = vec![bits, Place::from(rows)];
            rows = self.frame_call("present_rows", Vec::new(), read, positions, node)?;
            self.drop_later(rows);
        }
        let largest = Place::from(self.held_flag(largest, node));
        let read = vec![values, Place::from(rows), largest];
        self.frame_call("extreme_row", vec![element], read, self.int_type(), node)
    }

    /// The result of the walk `method`, the call `node`, of the column `values` of `element`s whose
    /// groups begin at `starts`: an array as long as `values`.
    fn walked_column(
        &mut self,
        method: &str,
        (values, element): (Place, Type<'db>),
        starts: Local,
        node: NodeId,
    ) -> Option<Local> {
        let int = self.int_type();
        let result = self.array_of(element);
        let mut read = vec![values, Place::from(starts)];
        let (function, types) = match method {
            "shift" | "diff" | "pct_change" => {
                let periods = match self.walk_given(node, 0, "periods") {
                    Some(periods) => self.operand_as(periods, int),
                    None => Operand::Constant(Constant::integer(int, 1)),
                };
                read.push(Place::from(self.held(int, periods, node)));
                let function = match method {
                    "shift" => "moved_rows",
                    "diff" => "changed_rows",
                    _ => "grown_rows",
                };
                (function, Vec::new())
            }
            "ffill" | "bfill" => {
                read.push(Place::from(self.held_flag(method == "bfill", node)));
                ("carried_rows", Vec::new())
            }
            "cummax" | "cummin" => {
                read.push(Place::from(self.held_flag(method == "cummax", node)));
                ("furthest_rows", vec![element])
            }
            "interpolate" => {
                read.truncate(1);
                ("joined_rows", Vec::new())
            }
            "cumsum" if element == int => ("summed_whole_rows", Vec::new()),
            "cumprod" if element == int => ("whole_products_so_far", Vec::new()),
            "cumprod" => ("products_so_far", Vec::new()),
            "cumsum" => ("summed_rows", Vec::new()),
            _ => return None,
        };
        self.frame_call(function, types, read, result, node)
    }

    /// The places of `values`, of `element`s, by the call `node` of `rank`, whose rows stand in
    /// `order` by group and value, each group from its place in `starts`.
    fn ranked(
        &mut self,
        (values, element): (Place, Type<'db>),
        (order, starts): (Local, Local),
        node: NodeId,
    ) -> Option<Local> {
        let int = self.int_type();
        let method = self.walk_given(node, 0, "method");
        let method = method.map_or(TIES[0], |method| self.written_text(method));
        let ties = TIES.iter().position(|name| *name == method)?;
        let ties = Operand::Constant(Constant::integer(int, i128::try_from(ties).ok()?));
        let ties = self.held(int, ties, node);
        let rising = self.walk_flag(node, (1, "ascending"), true);
        let share = self.walk_flag(node, (2, "pct"), false);
        let read = vec![
            values,
            Place::from(order),
            Place::from(starts),
            Place::from(ties),
            Place::from(self.held_flag(rising, node)),
            Place::from(self.held_flag(share, node)),
        ];
        let result = self.array_of(self.float_type());
        self.frame_call("ranked_rows", vec![element], read, result, node)
    }

    /// `array.between(left, right, inclusive=...)`, the call `node`, of an array of `element`s: a
    /// mask. Whole numbers are compared as they are when all three are of one type, or as `i64`s,
    /// and others as `f64`s.
    fn between(&mut self, array: NodeId, element: Type<'db>, node: NodeId) -> Option<Local> {
        let low = self.walk_given(node, 0, "left")?;
        let high = self.walk_given(node, 1, "right")?;
        let inclusive = self.walk_given(node, 2, "inclusive");
        let inclusive = inclusive.map_or("both", |inclusive| self.written_text(inclusive));
        let (int, returns) = (self.int_type(), self.ty(node));
        let is_whole = |builder: &Self, ty: Type<'db>| {
            matches!(
                ty.kind(builder.db),
                TypeKind::Primitive(Primitive::Integer(_))
            )
        };
        let mut read;
        // The bounds are computed in the order written, which keywords may reverse.
        let evaluated;
        let (function, types) = if matches!(element.kind(self.db), TypeKind::Str) {
            read = vec![self.borrow(array)];
            evaluated = self.evaluate_in_order(&[low, high]);
            read.extend([self.borrow(low), self.borrow(high)]);
            ("texts_between", Vec::new())
        } else {
            let types = [element, self.ty(low), self.ty(high)];
            let whole = types.into_iter().all(|ty| is_whole(self, ty))
                && matches!(self.ty(array).kind(self.db), TypeKind::Array { .. });
            // Numbers of one type stay in it: a `u64` may be past the largest `i64`.
            let one_type = types.into_iter().all(|ty| ty == element);
            let through = match (whole, one_type) {
                (true, true) => element,
                (true, false) => int,
                (false, _) => self.float_type(),
            };
            let values = if whole {
                let source = self.borrow(array);
                self.converted(source, element, through, node)
            } else {
                self.column_floats(array, node)?
            };
            read = vec![values];
            evaluated = self.evaluate_in_order(&[low, high]);
            for bound in [low, high] {
                let bound = self.operand_as(bound, through);
                read.push(Place::from(self.held(through, bound, node)));
            }
            ("numbers_between", vec![through])
        };
        self.forget_evaluated(&evaluated);
        for side in ["left", "right"] {
            let kept = inclusive == "both" || inclusive == side;
            read.push(Place::from(self.held_flag(kept, node)));
        }
        self.frame_call(function, types, read, returns, node)
    }

    /// `array.rolling(window, ...).reduction()`, the call `node`.
    fn window_reduced(&mut self, reduction: &str, node: NodeId) -> Option<Local> {
        let int = self.int_type();
        let windows = self
            .tree
            .child(node, Role::Function)
            .and_then(|function| self.tree.child(function, Role::Value))?;
        let array = self
            .tree
            .child(windows, Role::Function)
            .and_then(|function| self.tree.child(function, Role::Value))?;
        let values = self.column_floats(array, node)?;
        let window = self.walk_given(windows, 0, "window")?;
        let least = self.walk_given(windows, 1, "min_periods");
        // The two are computed in the order written, which keywords may reverse.
        let written: Vec<NodeId> = [Some(window), least].into_iter().flatten().collect();
        let evaluated = self.evaluate_in_order(&written);
        let window = self.operand_as(window, int);
        let window = self.held(int, window, node);
        let least = match least {
            Some(least) => self.operand_as(least, int),
            None => Operand::Constant(Constant::integer(int, -1)),
        };
        let least = self.held(int, least, node);
        self.forget_evaluated(&evaluated);
        let center = self.walk_flag(windows, (2, "center"), false);
        let center = self.held_flag(center, node);
        let mut read = vec![values];
        read.extend([window, least, center].map(Place::from));
        let (function, flag) = match reduction {
            "sum" => ("window_sums", Some(false)),
            "mean" => ("window_sums", Some(true)),
            "min" => ("window_extremes", Some(false)),
            "max" => ("window_extremes", Some(true)),
            "median" => ("window_medians", None),
            "count" => ("window_counts", None),
            _ => {
                let ddof = match self.walk_given(node, 0, "ddof") {
                    Some(ddof) => self.operand_as(ddof, int),
                    None => Operand::Constant(Constant::integer(int, 1)),
                };
                read.push(Place::from(self.held(int, ddof, node)));
                ("window_spreads", Some(reduction == "std"))
            }
        };
        if let Some(flag) = flag {
            read.push(Place::from(self.held_flag(flag, node)));
        }
        let returns = self.ty(node);
        self.frame_call(function, Vec::new(), read, returns, node)
    }

    /// The call `node` of `method` on one column of a grouping of the frame `frame`,
    /// `df.groupby("key")["a"].shift(1)`, or `df.groupby("key").cumcount()`, into `place`.
    ///
    /// Cost: a sort of the rows by the numbers that stand for their keys, a copy of the column with
    /// the values of each group side by side, the walk, and a pass that puts the results back.
    pub(crate) fn walk_groups(&mut self, place: Place, method: &str, frame: NodeId, node: NodeId) {
        match self.group_walked(method, frame, node) {
            Some(made) => self.assign(place, Rvalue::Use(Operand::Move(Place::from(made))), node),
            None => self.unsupported(node, "this method of a grouping"),
        }
    }

    /// The array [`Builder::walk_groups`] stores. `None` when the library is missing.
    fn group_walked(&mut self, method: &str, frame: NodeId, node: NodeId) -> Option<Local> {
        let columns = self.frame_columns(frame)?;
        let grouping = self.grouping_call(node)?;
        let (by, _) = self.grouping_arguments(grouping)?;
        let source = self.borrow(frame);
        let mut keys = Vec::new();
        for key in self.listed(by) {
            let (position, column) = self.named_column(columns, key)?;
            keys.push((source.clone().project(Projection::Field(position)), column));
        }
        let count = self.counted_rows(frame, &source, node);
        let groups = self.groups(count, &keys, false, node)?;
        let rows = Grouped {
            order: groups.order,
            starts: groups.starts,
            count,
        };
        let int = self.int_type();
        let given = self.element(self.ty(node));
        if method == "cumcount" {
            let positions = self.positions_type();
            let read = vec![Place::from(rows.starts)];
            let made = self.frame_call("numbered_rows", Vec::new(), read, positions, node)?;
            self.drop_later(made);
            return self.put_back((Place::from(made), int), &rows, given, node);
        }
        let function = self.tree.child(node, Role::Function)?;
        let chosen = self.tree.child(function, Role::Value)?;
        let (position, column) = if self.tree.kind(chosen) == SyntaxKind::Subscript {
            self.named_column(columns, self.tree.child(chosen, Role::Index)?)?
        } else {
            let name = self.text_of(self.tree.child(chosen, Role::Attribute)?);
            (0_u32..)
                .zip(columns)
                .find(|(_, column)| column.name == name)?
        };
        let stored = source.project(Projection::Field(position));
        let float = self.float_type();
        // A column that may hold `None` is read as pandas's column with NaN.
        let (values, element) = match *column.element.kind(self.db) {
            TypeKind::Optional(element) => (self.nan_for_gaps(&stored, element, node)?, float),
            _ => (stored, column.element),
        };
        if method == "transform" {
            let how = self.walk_given(node, 0, "func")?;
            let how = self.written_text(how);
            let how = crate::frame_groups::REDUCTIONS
                .iter()
                .position(|name| *name == how)?;
            let how = i128::try_from(how).ok()?;
            let read = Column {
                name: column.name.clone(),
                element,
            };
            let reduced = self.transformed_type(&read, how, given);
            let new = Column {
                name: column.name.clone(),
                element: reduced,
            };
            let made = match how {
                10 => self.group_sizes(&groups, node)?,
                11 => self.group_distinct(&groups, (values, &read), node)?,
                _ => self.group_column(&groups, (values, &read), how, &new, node)?,
            };
            self.drop_later(made.local);
            let made = self.converted(made, reduced, given, node);
            let missing = self.missing_value(given, node);
            let read = vec![
                made,
                Place::from(rows.order),
                Place::from(rows.starts),
                Place::from(rows.count),
                missing,
            ];
            let result = self.array_of(given);
            return self.frame_call("spread_groups", vec![given], read, result, node);
        }
        let whole = matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(_))
        );
        if method == "rank" {
            return self.group_ranked((values, element), &keys, &rows, node);
        }
        let through = match method {
            "cummax" | "cummin" => element,
            "cumsum" | "cumprod" if whole => int,
            _ => float,
        };
        let values = self.converted(values, element, through, node);
        let line = self.array_of(through);
        let read = vec![values, Place::from(rows.order)];
        let beside = self.frame_call("gathered", vec![through], read, line, node)?;
        self.drop_later(beside);
        let beside = (Place::from(beside), through);
        let made = self.walked_column(method, beside, rows.starts, node)?;
        self.drop_later(made);
        self.put_back((Place::from(made), through), &rows, given, node)
    }

    /// `rank` of the column `values` of `element`s inside the groups of `rows`, made by `keys`: the
    /// rows are sorted by the value and then by the key, each sort keeping the order of the one
    /// before.
    fn group_ranked(
        &mut self,
        (values, element): (Place, Type<'db>),
        keys: &[(Place, &Column<'db>)],
        rows: &Grouped,
        node: NodeId,
    ) -> Option<Local> {
        let (int, positions) = (self.int_type(), self.positions_type());
        let read = vec![Place::from(rows.count)];
        let start = self.frame_call("row_positions", Vec::new(), read, positions, node)?;
        self.drop_later(start);
        let rising = Place::from(self.held_flag(true, node));
        let read = vec![values.clone(), Place::from(start), rising.clone()];
        let mut order = self.frame_call("ordered", vec![element], read, positions, node)?;
        self.drop_later(order);
        for key in keys {
            order = self.keyed_rows(order, key, node)?;
        }
        let (key, _) = self.group_key(keys, false, node)?;
        let read = vec![key, Place::from(order), rising];
        let order = self.frame_call("ordered", vec![int], read, positions, node)?;
        self.drop_later(order);
        self.ranked((values, element), (order, rows.starts), node)
    }

    /// A column in the frame's order of the values `made`, of `element`s, which stand in the order
    /// of `rows`, as `given`s, with NaN in a row of no group.
    fn put_back(
        &mut self,
        (made, element): (Place, Type<'db>),
        rows: &Grouped,
        given: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let made = self.converted(made, element, given, node);
        let missing = self.missing_value(given, node);
        let read = vec![
            made,
            Place::from(rows.order),
            Place::from(rows.count),
            missing,
        ];
        let result = self.array_of(given);
        self.frame_call("scattered", vec![given], read, result, node)
    }

    /// The type `agg` gives the reduction `how` of `column`, when the whole call gives `given`s:
    /// `given`, unless a key that may be missing made the result a column of floats.
    fn transformed_type(&self, column: &Column<'db>, how: i128, given: Type<'db>) -> Type<'db> {
        let is_float =
            |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Float(_)));
        let counted = matches!(how, 5 | 10 | 11);
        if is_float(given) && (counted || (matches!(how, 0..=4 | 12) && !is_float(column.element)))
        {
            return if counted || matches!(how, 0 | 12) {
                self.int_type()
            } else {
                column.element
            };
        }
        given
    }

    /// A place that holds what a row of no group is given in a column of `element`s: NaN for
    /// floats. A column of whole numbers has no such row, so its 0 is never read.
    fn missing_value(&mut self, element: Type<'db>, node: NodeId) -> Place {
        let float = matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Float(_))
        );
        let value = if float {
            Constant {
                ty: element,
                value: ConstantValue::Float(f64::NAN.to_bits()),
            }
        } else {
            Constant::integer(element, 0)
        };
        Place::from(self.held(element, Operand::Constant(value), node))
    }

    /// The place of the column `array` as `f64`s, with NaN for each `None`: the column itself when
    /// that is what it holds. A new array is dropped when the statement ends.
    pub(crate) fn column_floats(&mut self, array: NodeId, node: NodeId) -> Option<Place> {
        let float = self.float_type();
        if let Some(element) = self.optional_array_element(array) {
            let source = self.borrow(array);
            return self.nan_for_gaps(&source, element, node);
        }
        let element = self.element(self.ty(array));
        let source = self.borrow(array);
        Some(self.converted(source, element, float, node))
    }

    /// The value given to the parameter `name` of the call `call`, at `position` or by name. `None`
    /// when it is left out, or `None` is written.
    pub(crate) fn walk_given(&self, call: NodeId, position: usize, name: &str) -> Option<NodeId> {
        let (positional, _) = self.call_arguments(call);
        let given = positional
            .get(position)
            .copied()
            .or_else(|| self.keyword_of(call, name))?;
        (self.tree.kind(given) != SyntaxKind::None).then_some(given)
    }

    /// The `True` or `False` written for the parameter `name` of the call `call`, or `default`.
    pub(crate) fn walk_flag(
        &self,
        call: NodeId,
        (position, name): (usize, &str),
        default: bool,
    ) -> bool {
        self.walk_given(call, position, name)
            .map_or(default, |flag| self.text_of(flag) == "True")
    }
}
