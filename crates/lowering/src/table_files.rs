//! Astronomy tables read into a frame and written from one (decision 0100, roadmap 4.2.6):
//! `Table.read(path)` and `Table.write(frame, path)` of `astrobaryon.table`.
//!
//! The file is ECSV or FITS, which its name or `format=` says when the program runs, so each call
//! builds both and chooses; [`crate::table_fits`] holds the choice and the FITS half, and this file
//! the ECSV half. Its reader and writer are Baryon code in `<std>/astrobaryon_table_ecsv.byn` and
//! `<std>/astrobaryon_table_ecsv_write.byn`, which know nothing of the schema, so this module tells
//! them what each column's field holds ([`Builder::table_fields`]). To read:
//!
//! 1. `ecsv_cells` reads the file, checks its header against the fields, and gives the cells
//!    and, for each column, the number that converts it to its field's unit.
//! 2. The functions that read a column of a CSV file read each column's cells
//!    ([`Builder::csv_column`]).
//! 3. `ecsv_widened` rounds a column of `f64`s that the file holds as `f32`s to those, and
//!    `ecsv_converted` multiplies each column with a unit, in place.
//! 4. The columns move into the frame's tuple.
//!
//! A column of times or of sky positions is one value of a class, not an array, so `ecsv_times` of
//! `<std>/astrobaryon_table_ecsv_times.byn` or `ecsv_positions` of
//! `<std>/astrobaryon_table_ecsv_positions.byn` reads its cells in place of steps 2 and 3, with
//! what `ecsv_cells` found in the header: the scale of the times, the frame of the positions.
//!
//! To write, each column's cells as text come from the library, by the column's type, then
//! `ecsv_write` writes the file. A quantity is stored as its numbers, so only the lists of
//! step 1 know of units.

use crate::builder::Builder;
use crate::frame_parquet::suffix;
use crate::frames::erase;
use crate::optional_arrays::{VALIDITY, VALUES};
use crate::unit_text::unit_of_column;
use mir::{Argument, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role};
use types::{Column, Float, Primitive, Type, TypeDb, TypeKind};

/// The name an ECSV file gives the type of a column of `element`s, a float with a unit being
/// one of floats: `string`, `bool`, `int64`, `float32`. `None` for a type no table holds, which
/// the checker has refused.
fn datatype<'db>(db: &'db dyn TypeDb, element: Type<'db>) -> Option<String> {
    let name = suffix(db, element)?;
    Some(match name.split_at(1) {
        ("s", _) => "string".to_owned(),
        ("i", bits) => format!("int{bits}"),
        ("u", bits) => format!("uint{bits}"),
        ("f", bits) => format!("float{bits}"),
        _ => name.to_owned(),
    })
}

/// The type of the values of a column of `element`s, and whether each may be `None`.
pub(crate) fn values_of<'db>(db: &'db dyn TypeDb, element: Type<'db>) -> (Type<'db>, bool) {
    match element.kind(db) {
        TypeKind::Optional(value) => (*value, true),
        _ => (element, false),
    }
}

/// The lists that tell the library of a table's columns, in the order of
/// [`Builder::table_fields`].
pub(crate) type TableFields = [Local; 6];

impl<'db> Builder<'db> {
    /// The call `node` of `Table.function` into `place`; `given` holds the values it computes,
    /// as the checker recorded them, the frame and the path first.
    pub(crate) fn table_call(
        &mut self,
        place: Place,
        function: &str,
        given: &[Option<NodeId>],
        node: NodeId,
    ) {
        match (function, given) {
            ("read", &[Some(path), ..]) => self.table_read(place, path, node),
            ("write", &[Some(frame), Some(path), ..]) => {
                self.table_write(place, (frame, path), node);
            }
            _ => self.unsupported(node, "this function of `Table`"),
        }
    }

    /// `Table.read(path)` into `place`, the frame's type being the call's own, which the checker
    /// took from the context. The file's format is known only when the program runs, so both
    /// readers are built.
    ///
    /// Cost at run time: what `DataFrame.read_csv` or `fits.getdata` costs, the header, and one
    /// pass over each column whose unit is not the field's.
    fn table_read(&mut self, place: Place, path: NodeId, node: NodeId) {
        let (Some(checked), Some(columns)) = (self.checked_columns(node), self.frame_columns(node))
        else {
            return self.unsupported(node, "`Table.read` without the frame's type");
        };
        let path = self.borrow(path);
        let format = self.table_keyword("format", node);
        let readme = self.table_keyword("readme", node);
        let Some(fields) = self.table_fields(checked, node) else {
            return;
        };
        let file = [path.clone(), format, readme];
        if self.table_read_chosen(&place, (checked, columns), &file, &fields, node) {
            return;
        }
        let into = place.clone();
        self.table_by_format(
            &file,
            node,
            |builder| {
                let from = (path, None);
                builder.table_read_fits(into, (checked, columns), from, &fields, node);
            },
            |builder| {
                builder.table_read_ecsv(place, (checked, columns), (&file, None), &fields, node);
            },
        );
    }

    /// `Table.read` of the ECSV file whose path, `format=` and `readme=` are at `file` into `place`:
    /// the columns `columns` of the frame, as the checker found them `checked`, with `fields` what
    /// the library is told of each. `chosen` is what [`Self::table_id`] gives for a call with
    /// `table_id=`, which reads a `VOTable`.
    pub(crate) fn table_read_ecsv(
        &mut self,
        place: Place,
        (checked, columns): (&[Column<'db>], &[Column<'db>]),
        (file, chosen): (&[Place; 3], Option<[Place; 2]>),
        fields: &TableFields,
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let int = self.int_type();
        let names = Place::from(fields[0]);
        let factors = Type::new(self.db, TypeKind::List(self.float_type()));
        let bounds = self.csv_bounds_type();
        let found = vec![self.bitmap_type(), bounds, factors, self.texts_type(), int];
        let cells = self.temporary(Type::new(self.db, TypeKind::Tuple(found)), node);
        let cells_of = if chosen.is_some() {
            "votable_table_cells"
        } else {
            "ecsv_cells"
        };
        let given = file
            .iter()
            .cloned()
            .chain(chosen.into_iter().flatten())
            .chain(fields.iter().copied().map(Place::from))
            .map(Argument::Borrow)
            .collect();
        if !self.csv_call(cells_of, given, Place::from(cells), node) {
            return;
        }
        self.drop_later(cells);
        // The cells kept of each row: one for each column, then the further parts of positions.
        let count = Place::from(cells).project(Projection::Field(4));
        // The columns are owning temporaries of this scope while a later one may fail, and
        // the frame's once none can.
        self.enter();
        let mut built = Vec::with_capacity(columns.len());
        for ((position, column), written) in (0_i128..).zip(columns).zip(checked) {
            let position = Operand::Constant(Constant::integer(int, position));
            let position = self.held(int, position, node);
            let label = names.clone().project(Projection::Index(vec![position]));
            let at = (Place::from(position), count.clone());
            let values = if self.is_object(column.element) {
                let stored = erase(self.db, column.array(self.db));
                self.table_objects(cells, at, label, stored, node)
            } else {
                self.csv_column(cells, at, (label, column), node)
            };
            let Some(values) = values else {
                self.forget();
                return;
            };
            let kinds = Place::from(cells).project(Projection::Field(3));
            self.table_widened(values, written.element, (kinds, position), node);
            let factors = Place::from(cells).project(Projection::Field(2));
            self.table_converted(values, written.element, (factors, position), node);
            self.drop_later(values);
            built.push(Operand::Move(Place::from(values)));
        }
        self.forget();
        self.assign(place, Rvalue::Aggregate(ty, built), node);
    }

    /// `Table.write(frame, path)`, which gives nothing, into `place`. As for `Table.read`, both
    /// writers are built.
    ///
    /// Cost at run time: for an ECSV file, one text for each cell of the frame, all held until
    /// the file is written; for a FITS file, what `fits.writeto` costs.
    fn table_write(&mut self, place: Place, (frame, path): (NodeId, NodeId), node: NodeId) {
        let (Some(checked), Some(columns)) =
            (self.checked_columns(frame), self.frame_columns(frame))
        else {
            return self.unsupported(node, "`Table.write` of a value that is not a frame");
        };
        let stored = self.borrow(frame);
        let path = self.borrow(path);
        let format = self.table_keyword("format", node);
        let readme = self.table_keyword("readme", node);
        let boolean = self.boolean_type();
        let overwrite = if let Some(written) = self.keyword_of(node, "overwrite") {
            self.borrow(written)
        } else {
            let no = Operand::Constant(Constant {
                ty: boolean,
                value: ConstantValue::Bool(false),
            });
            Place::from(self.held(boolean, no, node))
        };
        let Some(fields) = self.table_fields(checked, node) else {
            return;
        };
        let file = [path.clone(), format, readme];
        let into = place.clone();
        let source = (frame, stored);
        let given = (source.clone(), overwrite.clone());
        self.table_by_format(
            &file,
            node,
            |builder| builder.table_write_fits(into, given, path, &fields, node),
            |builder| {
                builder.table_write_ecsv(
                    place,
                    (source, columns, checked),
                    (&file[..2], overwrite),
                    &fields,
                    node,
                );
            },
        );
    }

    /// `Table.write` of the frame `frame`, stored at `stored`, whose columns are `columns`, as the
    /// checker found them `checked`, to the ECSV file whose path and `format=` are at
    /// `file`; `overwrite` is whether it replaces a file there already. Gives nothing, into
    /// `place`.
    fn table_write_ecsv(
        &mut self,
        place: Place,
        ((frame, stored), columns, checked): ((NodeId, Place), &[Column<'db>], &[Column<'db>]),
        (file, overwrite): (&[Place], Place),
        fields: &TableFields,
        node: NodeId,
    ) {
        let list = self.texts_type();
        // The texts are owning temporaries of this scope while a column of times may still fail,
        // and the lists' once none can.
        self.enter();
        let mut cells = Vec::with_capacity(columns.len());
        let mut kinds = Vec::with_capacity(columns.len());
        for (position, column) in (0_u32..).zip(columns) {
            let at = stored.clone().project(Projection::Field(position));
            let kind = self.table_kind(at.clone(), column.element, node);
            let (Some(kind), Some(made)) = (kind, self.table_cells(at, column, node)) else {
                self.forget();
                return;
            };
            self.drop_later(made);
            kinds.push(kind);
            cells.push(Operand::Move(Place::from(made)));
        }
        self.forget();
        let text = Type::new(self.db, TypeKind::Str);
        let kinds = self.table_list(text, kinds, node);
        let table = self.table_list(list, cells, node);
        let first = match self.ty(frame).kind(self.db) {
            TypeKind::Tuple(stored) => stored.first().copied(),
            _ => None,
        };
        let rows = stored.project(Projection::Field(0));
        let rows = self.column_length(rows, first, node);
        let rows = Place::from(self.held(self.int_type(), rows, node));
        let in_latex = checked
            .iter()
            .map(|column| self.table_text_constant(&unit_of_column(self.db, column.element)))
            .collect();
        let in_latex = Place::from(self.table_list(text, in_latex, node));
        let given = file
            .iter()
            .cloned()
            .chain([overwrite])
            .chain(fields.iter().copied().map(Place::from))
            .chain([Place::from(kinds), Place::from(table), rows, in_latex])
            .map(Argument::Borrow)
            .collect();
        self.csv_call("ecsv_write", given, place, node);
    }

    /// What the file's header is to say of the column of `element`s stored at `at`, as one text
    /// that the scope then owns: the format, scale and precision of times, the frame and the parts
    /// of positions. An empty text for a column of numbers or text. `None` after a report.
    fn table_kind(&mut self, at: Place, element: Type<'db>, node: NodeId) -> Option<Operand<'db>> {
        if !self.is_object(element) {
            return Some(self.table_text_constant(""));
        }
        let text = Type::new(self.db, TypeKind::Str);
        let name = if self.is_position(element) {
            "ecsv_position_kind"
        } else {
            "ecsv_time_kind"
        };
        let kind = self.temporary(text, node);
        if !self.csv_call(name, vec![Argument::Borrow(at)], Place::from(kind), node) {
            return None;
        }
        self.drop_later(kind);
        Some(Operand::Move(Place::from(kind)))
    }

    /// The column of times or positions whose cells `cells` holds, as `ecsv_cells` gives them: the
    /// column at `at.0`, `at.1` cells being kept of each row, named, for an error, by the text at
    /// `label`, and of the type `stored`. `None` after a report.
    fn table_objects(
        &mut self,
        cells: Local,
        at: (Place, Place),
        label: Place,
        stored: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let part = |field| Place::from(cells).project(Projection::Field(field));
        let given = vec![part(0), part(1), part(3), at.0, at.1, label];
        let values = self.temporary(stored, node);
        let given = given.into_iter().map(Argument::Borrow).collect();
        let name = if self.is_position(stored) {
            "ecsv_positions"
        } else {
            "ecsv_times"
        };
        self.csv_call(name, given, Place::from(values), node)
            .then_some(values)
    }

    /// The type of a list of texts.
    pub(crate) fn texts_type(&self) -> Type<'db> {
        Type::new(self.db, TypeKind::List(Type::new(self.db, TypeKind::Str)))
    }

    /// The cells, a new `list[str]`, of the column stored at `at`, as a table's file has them.
    /// `None` after a report.
    fn table_cells(&mut self, at: Place, column: &Column<'db>, node: NodeId) -> Option<Local> {
        let text = Type::new(self.db, TypeKind::Str);
        let list = self.texts_type();
        if self.is_object(column.element) {
            // The one kind of cell that can fail: a leap second has no `datetime`, and a file does
            // not hold positions in every frame. A column of positions gives the cells of each of
            // its parts, one part after another.
            let name = if self.is_position(column.element) {
                "ecsv_position_cells"
            } else {
                "ecsv_time_cells"
            };
            let cells = self.temporary(list, node);
            let given = vec![Argument::Borrow(at)];
            return self
                .csv_call(name, given, Place::from(cells), node)
                .then_some(cells);
        }
        let (element, optional) = values_of(self.db, column.element);
        let values = if optional {
            at.clone().project(Projection::Field(VALUES))
        } else {
            at.clone()
        };
        let (function, types) = match element.kind(self.db) {
            TypeKind::Str => ("ecsv_text_cells", Vec::new()),
            TypeKind::Primitive(Primitive::Float(Float::F64)) => ("csv_float_cells", Vec::new()),
            TypeKind::Primitive(Primitive::Float(Float::F32)) => ("csv_single_cells", Vec::new()),
            _ => ("csv_plain_cells", vec![element]),
        };
        let mut given = vec![values];
        if function != "ecsv_text_cells" && types.is_empty() {
            // NaN is a number in this file, not a missing value.
            let nan = self.table_text_constant("nan");
            given.push(Place::from(self.held(text, nan, node)));
        }
        let cells = self.frame_call(function, types, given, list, node)?;
        if !optional {
            return Some(cells);
        }
        // The caller's scope forgets what it holds once the lists move into the table, and these
        // texts do not move: they are dropped here.
        self.enter();
        self.drop_later(cells);
        let bits = at.project(Projection::Field(VALIDITY));
        let given = vec![Place::from(cells), bits];
        let gaps = self.frame_call("ecsv_gaps", Vec::new(), given, list, node);
        self.leave(node);
        gaps
    }

    /// What the library is told of each of `columns`, a frame's as the checker found them: six
    /// lists, dropped with the statement's temporaries, that hold each column's name in the file,
    /// its type in ECSV's names, whether it is a quantity, its unit as `AstroPy` writes it, the
    /// unit's scale, and its irreducible units. The last three say nothing of a column with no
    /// unit. `None` after reporting a type no table holds.
    pub(crate) fn table_fields(
        &mut self,
        columns: &[Column<'db>],
        node: NodeId,
    ) -> Option<TableFields> {
        let boolean = self.boolean_type();
        let float = self.float_type();
        let renamed = self.renamed_columns(node);
        let mut names = Vec::with_capacity(columns.len());
        let mut types = Vec::with_capacity(columns.len());
        let mut quantities = Vec::with_capacity(columns.len());
        let mut units = Vec::with_capacity(columns.len());
        let mut scales = Vec::with_capacity(columns.len());
        let mut bases = Vec::with_capacity(columns.len());
        for column in columns {
            let (element, _) = values_of(self.db, column.element);
            let unit = match element.kind(self.db) {
                TypeKind::Quantity { unit, .. } => Some(unit),
                _ => None,
            };
            // The library finds the types of the cells of a class from what its value says.
            let datatype = if self.is_position(element) {
                "SkyCoord".to_owned()
            } else if self.is_object(element) {
                "Time".to_owned()
            } else if let Some(name) = datatype(self.db, erase(self.db, element)) {
                name
            } else {
                self.unsupported(node, "a table's column of this type");
                return None;
            };
            let decomposed = unit.map(types::Unit::decomposed);
            types.push(self.table_text_constant(&datatype));
            quantities.push(Operand::Constant(Constant {
                ty: boolean,
                value: ConstantValue::Bool(unit.is_some()),
            }));
            units
                .push(self.table_text_constant(&unit.map(ToString::to_string).unwrap_or_default()));
            let scale = decomposed.map_or(1.0, |unit| unit.scale());
            scales.push(Operand::Constant(Constant {
                ty: float,
                value: ConstantValue::Float(scale.to_bits()),
            }));
            let dimension = decomposed.map(|unit| unit.dimension().to_string());
            bases.push(self.table_text_constant(&dimension.unwrap_or_default()));
            names.push(self.name_in_file(column, &renamed, node)?);
        }
        let text = Type::new(self.db, TypeKind::Str);
        Some([
            self.table_list(text, names, node),
            self.table_list(text, types, node),
            self.table_list(boolean, quantities, node),
            self.table_list(text, units, node),
            self.table_list(float, scales, node),
            self.table_list(text, bases, node),
        ])
    }

    /// The name that `column` of the call `node` has in the file, for a list that owns its texts:
    /// what `renamed` gives for it, or its own. `None` after reporting that the library is
    /// missing.
    pub(crate) fn name_in_file(
        &mut self,
        column: &Column<'db>,
        renamed: &[(&'db str, NodeId)],
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let Some(&(_, name)) = renamed.iter().find(|(field, _)| *field == column.name) else {
            return Some(self.table_text_constant(&column.name));
        };
        let name = self.borrow(name);
        let text = Type::new(self.db, TypeKind::Str);
        let copy = self.frame_call("table_name", Vec::new(), vec![name], text, node)?;
        Some(Operand::Move(Place::from(copy)))
    }

    /// What `columns=` of the call `node` says: each field's name with the expression that gives
    /// its column's name in the file. Empty without the keyword.
    pub(crate) fn renamed_columns(&self, node: NodeId) -> Vec<(&'db str, NodeId)> {
        let Some(table) = self.keyword_of(node, "columns") else {
            return Vec::new();
        };
        self.tree
            .children_with(table, Role::Item)
            .filter_map(|entry| {
                let field = self.text_of(self.tree.child(entry, Role::Key)?);
                let field = field.get(1..field.len().checked_sub(1)?)?;
                Some((field, self.tree.child(entry, Role::Value)?))
            })
            .collect()
    }

    /// The place of the text that the call `node` gives as `keyword=`, and of an empty one without
    /// it.
    pub(crate) fn table_keyword(&mut self, keyword: &str, node: NodeId) -> Place {
        if let Some(written) = self.keyword_of(node, keyword) {
            return self.borrow(written);
        }
        let empty = self.table_text_constant("");
        Place::from(self.held(Type::new(self.db, TypeKind::Str), empty, node))
    }

    /// A new list of `items`, each of type `item`, which the statement drops.
    pub(crate) fn table_list(
        &mut self,
        item: Type<'db>,
        items: Vec<Operand<'db>>,
        node: NodeId,
    ) -> Local {
        let list = Type::new(self.db, TypeKind::List(item));
        let made = self.temporary(list, node);
        self.assign(Place::from(made), Rvalue::Aggregate(list, items), node);
        self.drop_later(made);
        made
    }

    /// The text `text` as an operand.
    pub(crate) fn table_text_constant(&self, text: &str) -> Operand<'db> {
        Operand::Constant(Constant {
            ty: Type::new(self.db, TypeKind::Str),
            value: ConstantValue::Str(text.to_owned()),
        })
    }
}
