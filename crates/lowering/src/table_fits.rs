//! `Table.read` and `Table.write` of a FITS file, and the choice between it and an ECSV file
//! (decision 0100, rule 4, roadmap 4.2.6.7).
//!
//! The numbers of a FITS table are read and written as `fits.getdata` and `fits.writeto` do it
//! ([`crate::fits_table`]). What those leave out, the units, is Baryon code in
//! `<std>/astrobaryon_table_fits.byn`:
//!
//! 1. `table_is_fits` says from the file's name and `format=` which of the two it is.
//! 2. To read, `fits_table_open` checks the table's header against the frame's fields, and gives
//!    the plan for reading the columns, the number that converts each to its field's unit, and for
//!    each column of times what `fits_times` of `<std>/astrobaryon_table_fits_times.byn` needs to
//!    make it.
//! 3. To write, `fits_table_units` gives what each column's `TUNITn` card holds.
//!
//! A column of positions is not read from FITS or written to it yet: `table_is_fits` raises for a
//! frame that has one, so such a frame needs the ECSV half alone.

use crate::builder::Builder;
use crate::optional_arrays::VALUES;
use crate::table_files::{TableFields, values_of};
use mir::{Argument, Local, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::NodeId;
use types::{Column, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Asks the library whether the file whose path and `format=` are at `file` is FITS, and
    /// lowers `fits` for when it is and `ecsv` for when it is not. `columns` are the frame's, and
    /// `fields` what the library is told of each.
    pub(crate) fn table_by_format(
        &mut self,
        (columns, file, fields): (&[Column<'db>], &[Place; 2], &TableFields),
        node: NodeId,
        fits: impl FnOnce(&mut Self),
        ecsv: impl FnOnce(&mut Self),
    ) {
        let is_fits = Place::from(self.temporary(self.boolean_type(), node));
        let given = file
            .iter()
            .cloned()
            .chain([Place::from(fields[0]), Place::from(fields[1])])
            .map(Argument::Borrow)
            .collect();
        if !self.csv_call("table_is_fits", given, is_fits.clone(), node) {
            return;
        }
        if columns
            .iter()
            .any(|column| self.is_position(column.element))
        {
            return ecsv(self);
        }
        let (then, otherwise) = (self.new_block(), self.new_block());
        let condition = Operand::Copy(is_fits);
        self.terminate(
            TerminatorKind::Branch {
                condition,
                then,
                otherwise,
            },
            node,
        );
        // What each half holds is dropped at its own end, since the other never made it.
        let mut join = None;
        self.start(then);
        self.enter();
        fits(self);
        self.leave(node);
        self.jump(&mut join, node);
        self.start(otherwise);
        self.enter();
        ecsv(self);
        self.leave(node);
        self.jump(&mut join, node);
        self.join(join);
    }

    /// `Table.read` of the FITS file named at `path` into `place`: the columns `columns` of the
    /// frame, as the checker found them `checked`, with `fields` what the library is told of
    /// each.
    pub(crate) fn table_read_fits(
        &mut self,
        place: Place,
        (checked, columns): (&[Column<'db>], &[Column<'db>]),
        path: Place,
        fields: &TableFields,
        node: NodeId,
    ) {
        let whole = Type::new(self.db, TypeKind::List(self.int_type()));
        let factors = Type::new(self.db, TypeKind::List(self.float_type()));
        let opened = vec![whole, factors, self.texts_type()];
        let opened = Type::new(self.db, TypeKind::Tuple(opened));
        let opened = self.temporary(opened, node);
        let given = [path.clone()]
            .into_iter()
            .chain(fields.iter().copied().map(Place::from))
            .map(Argument::Borrow)
            .collect();
        if !self.csv_call("fits_table_open", given, Place::from(opened), node) {
            return;
        }
        self.drop_later(opened);
        let part = |field| Place::from(opened).project(Projection::Field(field));
        let sources = (part(0), path, Place::from(fields[0]));
        let converted = (checked, part(1), Some(part(2)));
        if let Some(built) = self.fits_columns_read(columns, sources, Some(&converted), node) {
            self.assign(place, Rvalue::Aggregate(self.ty(node), built), node);
        }
    }

    /// `Table.write` of the frame `frame`, stored at `stored`, to the FITS file named at `path`,
    /// `overwrite` being whether it replaces a file there already. Gives nothing, into `place`.
    pub(crate) fn table_write_fits(
        &mut self,
        place: Place,
        ((frame, stored), overwrite): ((NodeId, Place), Place),
        path: Place,
        fields: &TableFields,
        node: NodeId,
    ) {
        let names = Place::from(fields[0]);
        let units = self.temporary(self.texts_type(), node);
        let told = [fields[2], fields[3]].map(Place::from);
        let given = [path.clone(), names.clone()].into_iter().chain(told);
        let given = given.map(Argument::Borrow).collect();
        if !self.csv_call("fits_table_units", given, Place::from(units), node) {
            return;
        }
        self.drop_later(units);
        let given = [path, names, Place::from(units), overwrite];
        self.fits_columns_write(place, (frame, stored), given, node);
    }

    /// Makes the column `values`, whose field is of the type `written`, hold the very numbers of
    /// a file's `f32`s where a field of `f64`s reads them: the item of the list `kinds` at the
    /// column's `position` says so. Does nothing for a field of another type.
    pub(crate) fn table_widened(
        &mut self,
        values: Local,
        written: Type<'db>,
        (kinds, position): (Place, Local),
        node: NodeId,
    ) {
        let (element, optional) = values_of(self.db, written);
        let number = match element.kind(self.db) {
            TypeKind::Quantity { value, .. } => *value,
            _ => element,
        };
        if number != self.float_type() {
            return;
        }
        let mut column = Place::from(values);
        if optional {
            column = column.project(Projection::Field(VALUES));
        }
        let read = vec![kinds, Place::from(position)];
        self.frame_update("ecsv_widened", Vec::new(), (vec![column], read), node);
    }

    /// Multiplies the column `values`, whose field is of the type `written`, by the number that
    /// converts it to its field's unit: the item of the list `factors` at the column's
    /// `position`. Does nothing for a field that is not a quantity.
    pub(crate) fn table_converted(
        &mut self,
        values: Local,
        written: Type<'db>,
        (factors, position): (Place, Local),
        node: NodeId,
    ) {
        let TypeKind::Quantity { value, .. } = written.kind(self.db) else {
            return;
        };
        let convert = if *value == self.float_type() {
            "ecsv_converted"
        } else {
            "ecsv_converted_single"
        };
        let changed = vec![Place::from(values)];
        let read = vec![factors, Place::from(position)];
        self.frame_update(convert, Vec::new(), (changed, read), node);
    }
}
