//! FITS binary tables read into a frame (decision 0079, roadmap 4.2.5.1):
//! `fits.getdata(filename, ext)` where the context needs a `DataFrame`.
//!
//! The reader is Baryon code in the library, which knows nothing of the schema, so this
//! module calls it once for the file and once for each column the checker found in the
//! frame's type, as [`Builder::frame_read_parquet`] does for a Parquet file:
//!
//! 1. `fits_table_plan(path, ext, names)` of `<std>/frame_fits.byn` walks the file's headers
//!    to the table and plans the reading of the columns `names`. An `ext` left out is
//!    what that file's `fits_table_hdu(path)` gives, `AstroPy`'s choice: the primary HDU, or HDU
//!    1 when the primary has no data.
//! 2. `fits_table_read(plan, path)` of `<std>/frame_fits_columns.byn` reads the planned
//!    columns in one pass over the table's rows.
//! 3. For each column, in order, the function of `<std>/frame_fits_columns.byn` or
//!    `<std>/frame_fits_whole.byn` named after the type of its field, `fits_table_f64` or
//!    `fits_table_optional_str`, takes its column from what step 2 gave, borrowed `InOut`, and
//!    makes it what the frame stores.
//! 4. The columns move into the frame's tuple.
//!
//! For `hdu.data`, the calls of steps 1 and 2 are `hdu_table_plan(hdu, names)` and
//! `hdu_table_read(plan, hdu)` of `<std>/fits_open.byn`, which read the HDU's file, or the data an
//! HDU the program made holds (roadmap 4.2.19.4).
//!
//! Every call can fail, so each has the error edge of the `getdata` call; the error each
//! raises goes to that edge as it is, so every one of these functions declares the call's own
//! error type, `OSError | ValueError`. A column that is built stays an owning temporary until
//! the last call has returned, so an error in a later column frees the earlier ones.
//!
//! `fits.writeto(filename, frame, overwrite)` (roadmap 4.2.5.2) runs the other way, recorded
//! by the checker as `fits.write_table`:
//!
//! 1. For each column, in order, the function of `<std>/frame_fits_put.byn` named after the
//!    type of its field, `fits_put_f64` or `fits_put_optional_str`, borrows the column, its
//!    values and validity bitmap for one that may be `None`, and gives its bytes as the table
//!    stores them and its cards' values.
//! 2. `fits_table_write(path, names, units, columns, comments, rows, overwrite)` of
//!    `<std>/frame_fits_write.byn` writes the file. `fits.BinTableHDU` calls its `fits_table_file`
//!    for the same bytes in memory (the `fits_make` module).

use crate::builder::Builder;
use crate::frame_parquet::suffix;
use crate::frames::erase;
use crate::optional_arrays::{VALIDITY, VALUES};
use crate::table_files::TableFields;
use mir::{Argument, Constant, ConstantValue, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Column, Float, Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `fits.getdata(path, ext)` into `place`, the frame's type being the call's own, which the
    /// checker took from the context; `ext` is `None` when it is left out.
    ///
    /// Cost at run time: the library reads the headers up to the table, then the table's rows
    /// once, in chunks of about 256 KiB, copying out the columns the frame names. A column of
    /// the table that the frame's type does not name is never decoded.
    pub(crate) fn frame_read_fits(
        &mut self,
        place: Place,
        path: NodeId,
        ext: Option<NodeId>,
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let Some(columns) = self.frame_columns(node) else {
            return self.unsupported(node, "`fits.getdata` of a table without the frame's type");
        };
        let text = Type::new(self.db, TypeKind::Str);
        let int = self.int_type();
        let list = |item| Type::new(self.db, TypeKind::List(item));
        let name = |name: &str| Constant {
            ty: text,
            value: ConstantValue::Str(name.to_owned()),
        };
        let names = self.temporary(list(text), node);
        self.drop_later(names);
        let written = columns
            .iter()
            .map(|column| Operand::Constant(name(&column.name)))
            .collect();
        self.assign(
            Place::from(names),
            Rvalue::Aggregate(list(text), written),
            node,
        );
        let Some(first) = self.frame_function("fits_table_hdu") else {
            return self.unsupported(node, "`fits.getdata` of a table without the library");
        };
        let plan = self.temporary(list(int), node);
        let (hdu, path, given) = self.fits_place(path, ext, node);
        if let Some(hdu) = hdu {
            let given = [hdu.clone(), Place::from(names)].map(Argument::Borrow);
            if !self.csv_call("hdu_table_plan", given.into(), Place::from(plan), node) {
                return;
            }
            self.drop_later(plan);
            let given = vec![hdu.clone()];
            let Some(label) = self.frame_call("hdu_label", Vec::new(), given, text, node) else {
                return;
            };
            self.drop_later(label);
            let sources = (Place::from(plan), Place::from(label), Place::from(names));
            if let Some(built) = self.fits_columns_read(columns, sources, Some(hdu), None, node) {
                self.assign(place, Rvalue::Aggregate(ty, built), node);
            }
            return;
        }
        let ext = given.unwrap_or_else(|| self.fits_first_hdu(first, path.clone(), node));
        let given = [path.clone(), ext, Place::from(names)];
        let given = given.into_iter().map(Argument::Borrow).collect();
        if !self.csv_call("fits_table_plan", given, Place::from(plan), node) {
            return;
        }
        self.drop_later(plan);
        let plan = Place::from(plan);
        let names = Place::from(names);
        let Some(built) = self.fits_columns_read(columns, (plan, path, names), None, None, node)
        else {
            return;
        };
        self.assign(place, Rvalue::Aggregate(ty, built), node);
    }

    /// The columns of a frame, `columns`, read from the table that the plan at `plan` describes, in
    /// the file named at `path`, or in the `HDU` at `hdu`; the list at `names` names each, for an
    /// error. `converted` holds, for a table whose columns have units, the columns as the checker
    /// found them, the list of the numbers that convert each to its field's unit, and the list of
    /// what the file says of each column of times or of positions, which a light curve, whose one
    /// such column has rules of its own, does not have. `None` after a report.
    pub(crate) fn fits_columns_read(
        &mut self,
        columns: &[Column<'db>],
        (plan, path, names): (Place, Place, Place),
        hdu: Option<Place>,
        converted: Option<&(&[Column<'db>], Place, Option<Place>)>,
        node: NodeId,
    ) -> Option<Vec<Operand<'db>>> {
        let int = self.int_type();
        let read = self.temporary(self.fits_read_type(), node);
        let (reader, source) = match hdu {
            Some(hdu) => ("hdu_table_read", hdu),
            None => ("fits_table_read", path.clone()),
        };
        let given = [plan.clone(), source];
        let given = given.into_iter().map(Argument::Borrow).collect();
        if !self.csv_call(reader, given, Place::from(read), node) {
            return None;
        }
        self.drop_later(read);
        let read = Place::from(read);
        // The columns are owning temporaries of this scope while a later one may fail, and
        // the frame's once none can.
        self.enter();
        let mut built = Vec::with_capacity(columns.len());
        for (position, column) in (0_i128..).zip(columns) {
            if self.is_object(column.element) {
                let made = self.temporary(erase(self.db, column.array(self.db)), node);
                // Either takes its column off `read`, as the function of every column does.
                let taken = Argument::InOut(read.clone());
                let file = Argument::Borrow(path.clone());
                let kinds = converted.and_then(|(_, _, kinds)| kinds.clone());
                let (function, given) = if let Some(kinds) = kinds {
                    let position = Operand::Constant(Constant::integer(int, position));
                    let position = self.held(int, position, node);
                    let name = names.clone().project(Projection::Index(vec![position]));
                    let function = if self.is_position(column.element) {
                        "fits_positions"
                    } else {
                        "fits_times"
                    };
                    let [plan, position, name, kinds] =
                        [plan.clone(), Place::from(position), name, kinds].map(Argument::Borrow);
                    (function, vec![plan, position, file, taken, name, kinds])
                } else {
                    ("light_curve_column", vec![file, taken])
                };
                if !self.csv_call(function, given, Place::from(made), node) {
                    self.forget();
                    return None;
                }
                self.drop_later(made);
                built.push(Operand::Move(Place::from(made)));
                continue;
            }
            let (element, optional) = match column.element.kind(self.db) {
                TypeKind::Optional(value) => (*value, true),
                _ => (column.element, false),
            };
            let Some(suffix) = suffix(self.db, element) else {
                self.unsupported(node, "a FITS table's column of this type");
                self.forget();
                return None;
            };
            let function = if optional {
                format!("fits_table_optional_{suffix}")
            } else {
                format!("fits_table_{suffix}")
            };
            let written = converted.and_then(|(written, factors, _)| {
                let written = written.get(built.len())?;
                Some((written.element, factors.clone()))
            });
            let position = Operand::Constant(Constant::integer(int, position));
            let position = self.held(int, position, node);
            let given = vec![
                Argument::Borrow(plan.clone()),
                Argument::Borrow(Place::from(position)),
                Argument::Borrow(path.clone()),
                Argument::InOut(read.clone()),
                Argument::Borrow(names.clone().project(Projection::Index(vec![position]))),
            ];
            let stored = erase(self.db, column.array(self.db));
            let values = self.temporary(stored, node);
            if !self.csv_call(&function, given, Place::from(values), node) {
                self.forget();
                return None;
            }
            if let Some((written, factors)) = written {
                self.table_converted(values, written, (factors, position), node);
            }
            self.drop_later(values);
            built.push(Operand::Move(Place::from(values)));
        }
        self.forget();
        Some(built)
    }

    /// `fits.writeto(path, frame, overwrite)` of a frame, which gives nothing, into `place`:
    /// each column as the table stores it, from the library, then the file written by its
    /// `fits_table_write`; an `overwrite` left out is `False`.
    ///
    /// Cost at run time: every column's bytes are held, then the file is built in memory, the
    /// size of the table, and written in one call.
    pub(crate) fn frame_write_fits(
        &mut self,
        place: Place,
        path: NodeId,
        frame: NodeId,
        overwrite: Option<NodeId>,
        node: NodeId,
    ) {
        let Some(columns) = self.frame_columns(frame) else {
            return self.unsupported(node, "`fits.writeto` of a value that is not a frame");
        };
        let text = Type::new(self.db, TypeKind::Str);
        let boolean = self.boolean_type();
        let names = self.fits_column_names(columns, node);
        let units = Place::from(self.table_list(text, Vec::new(), node));
        let overwrite = overwrite.map_or_else(
            || {
                Operand::Constant(Constant {
                    ty: boolean,
                    value: ConstantValue::Bool(false),
                })
            },
            |overwrite| self.operand(overwrite),
        );
        let overwrite = Place::from(self.held(boolean, overwrite, node));
        let path = self.borrow(path);
        let stored = self.borrow(frame);
        self.fits_columns_write(
            place,
            (frame, stored),
            [path, names, units, overwrite],
            None,
            node,
        );
    }

    /// The names of `columns` in a list that the statement drops.
    pub(crate) fn fits_column_names(&mut self, columns: &[Column<'db>], node: NodeId) -> Place {
        let names = columns
            .iter()
            .map(|column| self.table_text_constant(&column.name))
            .collect();
        let text = Type::new(self.db, TypeKind::Str);
        Place::from(self.table_list(text, names, node))
    }

    /// Writes the frame `frame`, stored at `stored`, to a FITS file, and nothing into `place`.
    /// `given` holds the places of the path, of the lists of the columns' names and of what
    /// their `TUNIT` cards hold, and of whether a file there already is replaced. `fields` is what
    /// the library is told of each column, for a frame that may have one of positions.
    pub(crate) fn fits_columns_write(
        &mut self,
        place: Place,
        frame: (NodeId, Place),
        [path, names, units, overwrite]: [Place; 4],
        fields: Option<&TableFields>,
        node: NodeId,
    ) {
        let text = Type::new(self.db, TypeKind::Str);
        let placed = self.frame_columns(frame.0).is_some_and(|columns| {
            columns
                .iter()
                .any(|column| self.is_position(column.element))
        });
        let Some((columns, rows)) = self.fits_columns_put(frame, node) else {
            return;
        };
        let comments = match fields {
            Some(fields) if placed => {
                let comments = self.temporary(self.texts_type(), node);
                let given = [path.clone()]
                    .into_iter()
                    .chain(fields.iter().copied().map(Place::from))
                    .chain([columns.clone()])
                    .map(Argument::Borrow)
                    .collect();
                if !self.csv_call("fits_described", given, Place::from(comments), node) {
                    return;
                }
                self.drop_later(comments);
                comments
            }
            _ => self.table_list(text, Vec::new(), node),
        };
        let comments = Place::from(comments);
        let given = [path, names, units, columns, comments, rows, overwrite];
        let given = given.into_iter().map(Argument::Borrow).collect();
        self.csv_call("fits_table_write", given, place, node);
    }

    /// The columns of the frame `frame`, stored at `stored`, each as a FITS table holds it, in a
    /// list, and the number of rows. `None` after a report.
    pub(crate) fn fits_columns_put(
        &mut self,
        (frame, stored): (NodeId, Place),
        node: NodeId,
    ) -> Option<(Place, Place)> {
        let Some(columns) = self.frame_columns(frame) else {
            self.unsupported(node, "a FITS file of a value that is not a frame");
            return None;
        };
        let column_type = Type::new(
            self.db,
            TypeKind::Tuple(vec![self.bitmap_type(), self.texts_type()]),
        );
        // Each column's bytes are an owning temporary of this scope while a later column may
        // fail, and the list's once none can.
        self.enter();
        let mut built = Vec::with_capacity(columns.len());
        for (position, column) in (0_u32..).zip(columns) {
            let at = stored.clone().project(Projection::Field(position));
            let (element, optional) = match column.element.kind(self.db) {
                TypeKind::Optional(value) => (*value, true),
                _ => (column.element, false),
            };
            let suffix = if self.is_position(element) {
                Some("positions")
            } else if self.is_object(element) {
                Some("times")
            } else {
                suffix(self.db, element)
            };
            let Some(suffix) = suffix else {
                self.unsupported(node, "a FITS table's column of this type");
                self.forget();
                return None;
            };
            let (function, given) = if optional {
                let parts =
                    [VALUES, VALIDITY].map(|part| at.clone().project(Projection::Field(part)));
                (format!("fits_put_optional_{suffix}"), parts.to_vec())
            } else {
                (format!("fits_put_{suffix}"), vec![at])
            };
            let given = given.into_iter().map(Argument::Borrow).collect();
            let put = self.temporary(column_type, node);
            if !self.csv_call(&function, given, Place::from(put), node) {
                self.forget();
                return None;
            }
            self.drop_later(put);
            built.push(Operand::Move(Place::from(put)));
        }
        self.forget();
        let built = Place::from(self.table_list(column_type, built, node));
        let first = match self.ty(frame).kind(self.db) {
            TypeKind::Tuple(stored) => stored.first().copied(),
            _ => None,
        };
        let rows = stored.project(Projection::Field(0));
        let rows = self.column_length(rows, first, node);
        let rows = Place::from(self.held(self.int_type(), rows, node));
        Some((built, rows))
    }

    /// The type of what `fits_table_read` gives, `FitsRead` in `<std>/frame_fits_columns.byn`:
    /// `tuple[list[Array[f64, 1]], list[Array[f32, 1]], list[Array[u8, 1]]]`.
    fn fits_read_type(&self) -> Type<'db> {
        let list = |element| {
            let array = Type::new(self.db, TypeKind::Array { element, rank: 1 });
            Type::new(self.db, TypeKind::List(array))
        };
        let primitive = |primitive| Type::new(self.db, TypeKind::Primitive(primitive));
        let lists = vec![
            list(primitive(Primitive::Float(Float::F64))),
            list(primitive(Primitive::Float(Float::F32))),
            list(primitive(Primitive::Integer(Integer::U8))),
        ];
        Type::new(self.db, TypeKind::Tuple(lists))
    }
}
