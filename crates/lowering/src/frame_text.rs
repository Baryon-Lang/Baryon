//! A frame as text (decision 0045): what `print(df)` writes and what a frame in an f-string
//! becomes, which is the table pandas prints for the same frame.
//!
//! The formatting is written in Baryon, in the standard library's `<std>/frames.byn`
//! (decision 0038), so this module only calls it: one call for each column, which gives the
//! column's cells as text, a column of `str` among them, then one call that lays the cells
//! out. A frame's columns are known when compiling, so the calls are chosen here by each
//! column's element type, and MIR, the passes and the backend see only calls of Baryon
//! functions.

use crate::builder::Builder;
use crate::dates::Dated;
use crate::frames::erase;
use crate::optional_arrays::{VALIDITY, VALUES};
use crate::text_arrays::{BYTES, OFFSETS};
use mir::{Argument, Callee, Constant, ConstantValue, Operand, Place, Projection, Rvalue};
use mir::{Local, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Float, Item, Primitive, Type, TypeKind};

/// How much of a frame its text shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Written {
    /// What `print` writes: the first and last rows of a long frame, and the columns that fit.
    Short,
    /// Every row and column, with the row numbers: `df.to_string()`.
    Whole,
    /// Every row and column without the row numbers: `df.to_string(index=False)`.
    Plain,
}

impl<'db> Builder<'db> {
    /// The place to read as text where the expression `node`, of type `ty` and borrowed at
    /// `place`, is printed or formatted in an f-string: a frame's table, the elements of an
    /// array with missing values with `None` for each gap (the library's `optional_shown`),
    /// a tuple, a list, a dict or a `T | None` that holds such an array or a frame (the
    /// `shown_holders` module),
    /// a `Quantity[unit] | None` with its unit ([`Builder::optional_quantity_text`]),
    /// a text array's elements as `NumPy` shows them, which the library's `text_shown` writes,
    /// each into a new `str` dropped with the statement's temporaries, a `Path`'s text
    /// ([`Builder::text_place`]), and any other value as it is. `inside` says that the text is
    /// that of the value inside another one, as `f"{x!r}"` writes it.
    pub(crate) fn shown_place(
        &mut self,
        node: NodeId,
        place: Place,
        ty: Type<'db>,
        inside: bool,
    ) -> Place {
        if let Some(element) = self.optional_array_element(node) {
            if let Some(shown) = self.optional_array_text(&place, element, node) {
                self.drop_later(shown);
                return Place::from(shown);
            }
            return place;
        }
        if let Some(shown) = self.optional_quantity_text(node, &place) {
            return shown;
        }
        // The type the checker gave, in which an array with missing values is still one.
        if let Some(shown) = self
            .typed
            .expression(node)
            .and_then(|written| self.holder_text(&place, written, (inside, node)))
        {
            return shown;
        }
        if self.is_text_array(node) {
            let text = Type::new(self.db, TypeKind::Str);
            let arguments = vec![place.clone()];
            if let Some(shown) = self.frame_call("text_shown", Vec::new(), arguments, text, node) {
                self.drop_later(shown);
                return Place::from(shown);
            }
            return place;
        }
        if let Some(shown) = self.dated_text(&place, ty, node) {
            return shown;
        }
        match self.frame_text(node, &place) {
            Some(text) => text,
            None => self.text_place(place, ty),
        }
    }

    /// The text, a new `str` the caller owns, of the array with missing values of
    /// `element`s stored at `place`, as `print` writes it: the library's `optional_shown`,
    /// or `text_optional_shown` for text. `None` after a report.
    pub(crate) fn optional_array_text(
        &mut self,
        place: &Place,
        element: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let text = Type::new(self.db, TypeKind::Str);
        let arguments = vec![
            place.clone().project(Projection::Field(VALUES)),
            place.clone().project(Projection::Field(VALIDITY)),
        ];
        if matches!(element.kind(self.db), TypeKind::Str) {
            self.frame_call("text_optional_shown", Vec::new(), arguments, text, node)
        } else {
            self.frame_call("optional_shown", vec![element], arguments, text, node)
        }
    }

    /// The cells, a new `list[str]`, of the column that may hold `None` stored at `column`,
    /// whose values are `element`s: the library's `optional_float_cells` for `f64`,
    /// `optional_single_cells` for `f32` and `optional_cells` for integers and `bool`, each
    /// of which writes `<NA>` for a missing value. The cells of text are those of its
    /// values, from `text_cells`, with `<NA>` put in by `gap_cells`; that list is added to
    /// `made`, for the caller to drop. `whole` holds whether every row is written. `None` after a
    /// report.
    fn optional_cells(
        &mut self,
        column: &Place,
        (element, whole): (Type<'db>, &Place),
        made: &mut Vec<Local>,
        node: NodeId,
    ) -> Option<Local> {
        let text = Type::new(self.db, TypeKind::Str);
        let list = Type::new(self.db, TypeKind::List(text));
        if matches!(element.kind(self.db), TypeKind::Str) {
            let values = column.clone().project(Projection::Field(VALUES));
            let plain = self.frame_call(
                "text_cells",
                Vec::new(),
                vec![values, whole.clone()],
                list,
                node,
            )?;
            made.push(plain);
            let int = self.int_type();
            let count = self.optional_array_length(column, element, node);
            let count = Place::from(self.held(int, count, node));
            let bits = column.clone().project(Projection::Field(VALIDITY));
            let arguments = vec![Place::from(plain), bits, count, whole.clone()];
            return self.frame_call("gap_cells", Vec::new(), arguments, list, node);
        }
        let (function, type_arguments) = match element.kind(self.db) {
            TypeKind::Primitive(Primitive::Float(Float::F64)) => {
                ("optional_float_cells", Vec::new())
            }
            TypeKind::Primitive(Primitive::Float(Float::F32)) => {
                ("optional_single_cells", Vec::new())
            }
            _ => ("optional_cells", vec![element]),
        };
        let arguments = vec![
            column.clone().project(Projection::Field(VALUES)),
            column.clone().project(Projection::Field(VALIDITY)),
            whole.clone(),
        ];
        self.frame_call(function, type_arguments, arguments, list, node)
    }

    /// The cells, a new `list[str]`, of the column of `element`s stored at `column`, every row's
    /// when `whole` holds true; see [`Builder::optional_cells`] for `made`. `None` after a report.
    fn column_cells(
        &mut self,
        column: Place,
        (element, whole, plain): (Type<'db>, &Place, bool),
        made: &mut Vec<Local>,
        node: NodeId,
    ) -> Option<Local> {
        let list = Type::new(self.db, TypeKind::List(Type::new(self.db, TypeKind::Str)));
        let (function, types) = match *element.kind(self.db) {
            TypeKind::Optional(inner) => {
                return self.optional_cells(&column, (inner, whole), made, node);
            }
            TypeKind::Struct(_) if let Some(dated) = self.dated(element) => {
                let name = match dated {
                    Dated::Moment => "moment_cells",
                    Dated::Span => "span_cells",
                };
                let arguments = vec![column, whole.clone()];
                return self.dated_call((name, Vec::new()), arguments, list, node);
            }
            TypeKind::Struct(_) => {
                let arguments = vec![column, whole.clone()];
                return self.object_call(("cells", element), arguments, list, node);
            }
            TypeKind::Primitive(Primitive::Float(Float::F64)) if plain => {
                ("plain_float_cells", Vec::new())
            }
            TypeKind::Primitive(Primitive::Float(Float::F32)) if plain => {
                ("plain_single_cells", Vec::new())
            }
            TypeKind::Primitive(Primitive::Float(Float::F64)) => ("float_cells", Vec::new()),
            TypeKind::Primitive(Primitive::Float(Float::F32)) => ("single_cells", Vec::new()),
            TypeKind::Str => ("text_cells", Vec::new()),
            _ => ("cells", vec![element]),
        };
        self.frame_call(function, types, vec![column, whole.clone()], list, node)
    }

    /// Whether a column whose elements are of type `element` holds text: `str`, or `str` that
    /// may be `None`.
    pub(crate) fn holds_text(&self, element: Type<'db>) -> bool {
        match element.kind(self.db) {
            TypeKind::Str => true,
            TypeKind::Optional(inner) => matches!(inner.kind(self.db), TypeKind::Str),
            _ => false,
        }
    }

    /// The place of the text of the frame the expression `node` gives, which `frame` holds: a
    /// new `str`, dropped with the statement's temporaries. `None`, with nothing lowered, when
    /// `node` is not a frame.
    ///
    /// Cost at run time: the library formats only the rows it shows, at most 60, so the text
    /// costs the same for a frame of any length.
    fn frame_text(&mut self, node: NodeId, frame: &Place) -> Option<Place> {
        let columns = self.checked_columns(node)?;
        let (result, made) =
            self.table_text(columns, self.ty(node), (frame, Written::Short), node)?;
        for local in made {
            self.drop_later(local);
        }
        self.drop_later(result);
        Some(Place::from(result))
    }

    /// The text of the frame of `columns`, as the checker found them, so that their units are
    /// shown (decision 0100), stored at `frame` as the tuple type `storage`: a
    /// new `str` the caller owns, with the lists made on the way, which the caller drops
    /// once the text is made. A frame printed alone leaves them to the statement's end; one
    /// inside a list is written in a loop, so each turn drops its own (the `shown_holders`
    /// module). What stands beside `frame` says how much of it is written.
    /// `None` after a report.
    pub(crate) fn table_text(
        &mut self,
        columns: &[Column<'db>],
        storage: Type<'db>,
        (frame, written): (&Place, Written),
        node: NodeId,
    ) -> Option<(Local, Vec<Local>)> {
        let whole = Place::from(self.held_flag(written != Written::Short, node));
        let mut made = Vec::new();
        let text = Type::new(self.db, TypeKind::Str);
        let list = Type::new(self.db, TypeKind::List(text));
        let mut cells = Vec::with_capacity(columns.len());
        let mut names = Vec::with_capacity(columns.len());
        let mut units = Vec::with_capacity(columns.len());
        let mut flags = Vec::with_capacity(columns.len());
        let boolean = self.boolean_type();
        for (position, column) in (0..).zip(columns) {
            let unit = match column.element.kind(self.db) {
                TypeKind::Quantity { unit, .. } => unit.to_string(),
                _ => String::new(),
            };
            let unit = Operand::Constant(Constant {
                ty: text,
                value: ConstantValue::Str(unit),
            });
            let column = &column.map(|ty| erase(self.db, ty));
            flags.push(Operand::Constant(Constant {
                ty: boolean,
                value: ConstantValue::Bool(self.holds_text(column.element)),
            }));
            let stored = frame.clone().project(Projection::Field(position));
            // What a column of positions is written in depends on what it holds.
            units.push(if self.is_object(column.element) {
                let asked = ("unit", column.element);
                self.object_result(asked, vec![stored.clone()], text, node)?
            } else {
                unit
            });
            let asked = (column.element, &whole, written == Written::Plain);
            let formatted = self.column_cells(stored, asked, &mut made, node)?;
            cells.push(Operand::Move(Place::from(formatted)));
            names.push(Operand::Constant(Constant {
                ty: text,
                value: ConstantValue::Str(column.name.clone()),
            }));
        }
        let headings = self.temporary(list, node);
        self.assign(Place::from(headings), Rvalue::Aggregate(list, names), node);
        // Each column's unit, empty for one with none: a second line of headings when any has one.
        let unit_lines = self.temporary(list, node);
        self.assign(
            Place::from(unit_lines),
            Rvalue::Aggregate(list, units),
            node,
        );
        // Which columns hold `str`: the library gives their headings no room for a sign.
        let flag_list = Type::new(self.db, TypeKind::List(boolean));
        let text_columns = self.temporary(flag_list, node);
        let aggregate = Rvalue::Aggregate(flag_list, flags);
        self.assign(Place::from(text_columns), aggregate, node);
        let table_type = Type::new(self.db, TypeKind::List(list));
        let table = self.temporary(table_type, node);
        let aggregate = Rvalue::Aggregate(table_type, cells);
        self.assign(Place::from(table), aggregate, node);
        made.extend([headings, unit_lines, text_columns, table]);
        let count = self.temporary(self.int_type(), node);
        let first = frame.clone().project(Projection::Field(0));
        let stored = match storage.kind(self.db) {
            TypeKind::Tuple(stored) => stored.first().copied(),
            _ => None,
        };
        let rows = self.column_length(first, stored, node);
        self.assign(Place::from(count), Rvalue::Use(rows), node);
        let arguments = vec![
            Place::from(headings),
            Place::from(unit_lines),
            Place::from(table),
            Place::from(text_columns),
            Place::from(count),
            whole,
        ];
        let function = if written == Written::Plain {
            "plain_text"
        } else {
            "frame_text"
        };
        let result = self.frame_call(function, Vec::new(), arguments, text, node)?;
        Some((result, made))
    }

    /// The column of `str` at `column` as whole numbers that stand for its text in keys:
    /// equal texts have one number, and a text that comes first by `<` has the smaller one
    /// (the library's `text_numbers`). A sort, `drop_duplicates` and the like then work on the
    /// numbers as on any column of `i64`. The new array is dropped when the statement ends.
    /// Cost: a few passes over the column, a sort of its distinct texts and the array of 8 bytes for
    /// each row.
    /// `None` after a report when the library is missing.
    pub(crate) fn text_codes(&mut self, column: Place, node: NodeId) -> Option<Place> {
        self.text_numbers(column, true, node)
    }

    /// [`Builder::text_codes`], whose numbers are in the order of the texts only when `sort` asks
    /// for it: a join needs to know no more than which texts are equal.
    pub(crate) fn text_numbers(
        &mut self,
        column: Place,
        sort: bool,
        node: NodeId,
    ) -> Option<Place> {
        let positions = self.positions_type();
        let sort = Place::from(self.held_flag(sort, node));
        let bytes = column.clone().project(Projection::Field(BYTES));
        let offsets = column.project(Projection::Field(OFFSETS));
        let arguments = vec![bytes, offsets, sort];
        let codes = self.frame_call("text_numbers", Vec::new(), arguments, positions, node)?;
        self.drop_later(codes);
        Some(Place::from(codes))
    }

    /// A new array of the elements of `column`'s values at `from` that stand at the
    /// positions `rows`, in that order: the library's `taken`, or `text_taken` for a column
    /// of `str`. The caller owns the result. `None` after a report.
    pub(crate) fn taken_column(
        &mut self,
        from: Place,
        column: &Column<'db>,
        rows: Place,
        node: NodeId,
    ) -> Option<Local> {
        let array = erase(self.db, column.array(self.db));
        let (function, types) = match column.element.kind(self.db) {
            TypeKind::Struct(_) if self.is_object(array) => {
                return self.object_call(("taken", array), vec![from, rows], array, node);
            }
            TypeKind::Str => ("text_taken", Vec::new()),
            _ => ("taken", vec![column.element]),
        };
        self.frame_call(function, types, vec![from, rows], array, node)
    }

    /// Calls the function `name` of `<std>/frames.byn`, `<std>/frame_choice.byn`,
    /// `<std>/frame_csv.byn`,
    /// `<std>/frame_csv_types.byn`, `<std>/frame_csv_write.byn`, `<std>/frame_joins.byn`,
    /// `<std>/frame_lookup.byn`, `<std>/frame_missing.byn`, `<std>/frame_outer.byn`,
    /// `<std>/frame_masks.byn`, `<std>/frame_order.byn`, `<std>/frame_distinct.byn` or
    /// `<std>/frame_sums.byn` with
    /// `type_arguments`, borrowing each of `arguments`, and gives the temporary of type
    /// `returns` that holds its result.
    /// The sort `ordered` of a column of integers or of floats is called as `ordered_integers`
    /// or `ordered_floats`, which sort `i64` and `f64` in about `n` steps (roadmap 3.13.12), with
    /// the column converted first when it is of a shorter type ([`Builder::sorted_as`]).
    /// `text_taken`, `text_masked`, `text_present` and `text_filled` name no function: compiled
    /// code copies the bytes ([`Builder::text_choice`]).
    /// The functions called this way take every parameter borrowed and raise nothing. `None`
    /// after reporting that the library's file or the function is missing, which happens only
    /// when the library's files were left out of the package.
    pub(crate) fn frame_call(
        &mut self,
        name: &str,
        type_arguments: Vec<Type<'db>>,
        arguments: Vec<Place>,
        returns: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        if matches!(
            name,
            "text_taken" | "text_masked" | "text_present" | "text_filled"
        ) {
            return self.text_choice(name, &arguments, returns, node);
        }
        let mut call = (name, type_arguments, arguments);
        if let ("ordered", [element]) = (name, call.1.as_slice()) {
            let (element, wide) = (*element, self.sorted_as(*element));
            let faster = [
                (self.int_type(), "ordered_integers"),
                (self.float_type(), "ordered_floats"),
            ];
            if let Some((_, function)) = faster.into_iter().find(|(ty, _)| *ty == wide) {
                call.2[0] = self.converted(call.2[0].clone(), element, wide, node);
                call = (function, Vec::new(), call.2);
            }
        }
        let (name, type_arguments, arguments) = call;
        if name == "taken" {
            return self.taken(type_arguments, arguments, returns, node);
        }
        let Some(item) = self.frame_function(name) else {
            self.unsupported(node, "a `DataFrame` as text without the standard library");
            return None;
        };
        let result = self.temporary(returns, node);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Function {
                item,
                type_arguments,
            },
            arguments: arguments.into_iter().map(Argument::Borrow).collect(),
            destination: Place::from(result),
            target: next,
            error: None,
        });
        Some(result)
    }

    /// The elements of a column at the positions an array holds, `arguments`, as a new array of
    /// the type `returns`: the library's `taken` fills an array that is allocated and not filled
    /// first, since writing ten million elements twice costs a third more than writing them once.
    fn taken(
        &mut self,
        types: Vec<Type<'db>>,
        arguments: Vec<Place>,
        returns: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let length = self.length(arguments.last()?, returns, 0, node);
        let chosen = self.temporary(returns, node);
        let new = Rvalue::NewArray(returns, vec![length]);
        self.assign(Place::from(chosen), new, node);
        let changed = vec![Place::from(chosen)];
        self.frame_update("taken", types, (changed, arguments), node);
        Some(chosen)
    }

    /// Calls the procedure `name` of the same files with `type_arguments`, which changes
    /// each of `changed` in place and borrows each of `read`, in that order, and returns
    /// nothing. Reports and does nothing when the library is missing.
    pub(crate) fn frame_update(
        &mut self,
        name: &str,
        type_arguments: Vec<Type<'db>>,
        (changed, read): (Vec<Place>, Vec<Place>),
        node: NodeId,
    ) {
        let Some(item) = self.frame_function(name) else {
            return self.unsupported(node, "a `DataFrame` as text without the standard library");
        };
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        let changed = changed.into_iter().map(Argument::InOut);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Function {
                item,
                type_arguments,
            },
            arguments: changed
                .chain(read.into_iter().map(Argument::Borrow))
                .collect(),
            destination: Place::from(nothing),
            target: next,
            error: None,
        });
    }

    /// The function `name`, defined at the top level of one of the library files lowering
    /// calls into: `<std>/frames.byn`, `<std>/astrobaryon_table_ecsv.byn`,
    /// `<std>/astrobaryon_table_ecsv_write.byn`, `<std>/astrobaryon_table_ecsv_times.byn`,
    /// `<std>/astrobaryon_table_ecsv_positions.byn`,
    /// `<std>/astrobaryon_table_fits.byn`, `<std>/astrobaryon_table_fits_times.byn`,
    /// `<std>/astrobaryon_table_fits_positions.byn`, `<std>/frame_choice.byn`,
    /// `<std>/frame_csv.byn`, `<std>/frame_csv_marks.byn`, `<std>/frame_csv_texts.byn`,
    /// `<std>/frame_csv_types.byn`,
    /// `<std>/frame_csv_write.byn`, `<std>/frame_joins.byn`, `<std>/frame_lookup.byn`,
    /// `<std>/frame_missing.byn`, `<std>/frame_outer.byn`, `<std>/frame_masks.byn`,
    /// `<std>/frame_order.byn`, `<std>/frame_distinct.byn`, `<std>/frame_holders.byn`,
    /// `<std>/frame_groups.byn`, `<std>/frame_info.byn`, `<std>/frame_members.byn`,
    /// `<std>/frame_middles.byn`, `<std>/frame_reshape.byn`, `<std>/frame_gaps.byn`,
    /// `<std>/frame_pairs.byn`,
    /// `<std>/frame_keys.byn`, `<std>/frame_sums.byn`, `<std>/frame_whole.byn`, the files of
    /// the Parquet reader and writer, `<std>/frame_parquet.byn`, `<std>/frame_parquet_ahead.byn`,
    /// `<std>/frame_parquet_put.byn` and `<std>/frame_parquet_write.byn`,
    /// `<std>/sort_keys.byn`, `<std>/text_columns.byn`,
    /// `<std>/text_repeats.byn`, `<std>/arrays.byn` and, last, `<std>/frame_dates.byn`. In
    /// `<std>/arrays.byn` `argmax`, `argmin`, `cumsum`, `cumprod` and
    /// `nonzero` are the array methods of those names, and `put_where` and `put_at` write an
    /// array to chosen elements. `None` when no file defines `name`. Costs one pass over the
    /// top-level statements of each file looked in.
    pub(crate) fn frame_function(&self, name: &str) -> Option<Item<'db>> {
        [
            "frames",
            "astrobaryon_table_ecsv",
            "astrobaryon_table_ecsv_write",
            "astrobaryon_table_ecsv_times",
            "astrobaryon_table_ecsv_positions",
            "astrobaryon_table_fits",
            "astrobaryon_table_fits_hdus",
            "astrobaryon_table_votable",
            "astrobaryon_table_fits_times",
            "astrobaryon_table_fits_positions",
            "astrobaryon_light_curves",
            "frame_choice",
            "frame_everyday",
            "frame_csv",
            "frame_csv_marks",
            "frame_csv_texts",
            "frame_csv_types",
            "frame_csv_write",
            "frame_info",
            "frame_joins",
            "frame_lookup",
            "frame_missing",
            "frame_numbers",
            "frame_outer",
            "frame_group_parts",
            "frame_bins",
            "frame_maps",
            "frame_masks",
            "frame_order",
            "frame_distinct",
            "frame_holders",
            "fits_made",
            "fits_update",
            "frame_fits",
            "frame_fits_columns",
            "frame_fits_put",
            "frame_fits_whole",
            "frame_fits_write",
            "frame_parquet",
            "frame_parquet_ahead",
            "frame_parquet_put",
            "frame_parquet_write",
            "sort_keys",
            "text_columns",
            "text_repeats",
            "frame_groups",
            "frame_members",
            "frame_middles",
            "frame_reshape",
            "frame_forms",
            "frame_gaps",
            "frame_pairs",
            "frame_keys",
            "frame_sums",
            "frame_walks",
            "frame_weights",
            "frame_whole",
            "frame_windows",
            "arrays",
            "frame_dates",
        ]
        .into_iter()
        .find_map(|module| self.library_function(module, name))
    }

    /// The function `name`, defined at the top level of the library's file `<std>/module.byn`.
    /// `None` when there is no such file or function. Costs one pass over the file's top-level
    /// statements.
    pub(crate) fn library_function(&self, module: &str, name: &str) -> Option<Item<'db>> {
        let file = database::modules(self.db, self.package).library(module)?;
        let tree = self.db.parse(file).tree();
        let text = file.source(self.db).text();
        let function = tree
            .children_with(tree.root(), Role::Body)
            .filter(|&statement| tree.kind(statement) == SyntaxKind::FunctionDefinition)
            .filter_map(|function| tree.child(function, Role::Name))
            .find(|&function| tree.text(function, text) == name)?;
        Some(Item::new(self.db, self.package, file, function))
    }
}
