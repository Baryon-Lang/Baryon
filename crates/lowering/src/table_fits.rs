//! `Table.read` and `Table.write` of a FITS file, and the choice between it and an ECSV file
//! (decision 0100, rule 4, roadmap 4.2.6.7).
//!
//! The numbers of a FITS table are read and written as `fits.getdata` and `fits.writeto` do it
//! ([`crate::fits_table`]). What those leave out, the units, is Baryon code in
//! `<std>/astrobaryon_table_fits.byn`:
//!
//! 1. `table_is_fits` says from the file's name and `format=` which of the two it is.
//! 2. To read, `fits_first_table`, or `fits_hdu_numbered` or `fits_hdu_named` of
//!    `<std>/astrobaryon_table_fits_hdus.byn` for a call with `hdu=`, says which HDU holds the
//!    table. `fits_table_open` checks the table's header against the frame's fields, and gives
//!    the plan for reading the columns, the number that converts each to its field's unit, and for
//!    each column of times what `fits_times` of `<std>/astrobaryon_table_fits_times.byn` needs to
//!    make it.
//! 3. To write, `fits_table_units` gives what each column's `TUNITn` card holds, and for a frame
//!    with a column of positions `fits_described` of
//!    `<std>/astrobaryon_table_fits_positions.byn` gives the lines of comment that name their
//!    frame.

use crate::builder::Builder;
use crate::optional_arrays::VALUES;
use crate::table_files::{TableFields, values_of};
use mir::{Argument, Constant, Local, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::NodeId;
use types::{Column, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Asks the library whether the file whose path, `format=` and `readme=` are at `file` is FITS,
    /// and lowers `fits` for when it is and `ecsv` for when it is not.
    pub(crate) fn table_by_format(
        &mut self,
        file: &[Place; 3],
        node: NodeId,
        fits: impl FnOnce(&mut Self),
        ecsv: impl FnOnce(&mut Self),
    ) {
        let is_fits = Place::from(self.temporary(self.boolean_type(), node));
        let given = file.iter().cloned().map(Argument::Borrow).collect();
        if !self.csv_call("table_is_fits", given, is_fits.clone(), node) {
            return;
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

    /// Lowers the `Table.read` call `node` when it says which table of the file it reads, with
    /// `hdu=` or `table_id=`, and says whether it does. Only a FITS file has HDUs and only a
    /// `VOTable` has such `ID`s, so one reader is built. The rest is as for [`Self::table_read_fits`] and
    /// [`Self::table_read_ecsv`].
    pub(crate) fn table_read_chosen(
        &mut self,
        place: &Place,
        columns: (&[Column<'db>], &[Column<'db>]),
        file: &[Place; 3],
        fields: &TableFields,
        node: NodeId,
    ) -> bool {
        if let Some(written) = self.keyword_of(node, "hdu") {
            if let Some(hdu) = self.table_hdu(file, written, node) {
                let from = (file[0].clone(), Some(hdu));
                self.table_read_fits(place.clone(), columns, from, fields, node);
            }
            return true;
        }
        let Some(written) = self.keyword_of(node, "table_id") else {
            return false;
        };
        let chosen = Some(self.table_id(written, node));
        self.table_read_ecsv(place.clone(), columns, (file, chosen), fields, node);
        true
    }

    /// The number of the HDU that `written`, the `hdu=` of the `Table.read` call `node`, chooses in
    /// the file whose path, `format=` and `readme=` are at `file`: a number, or a name that the
    /// library looks up when the program runs. `None` after a report.
    pub(crate) fn table_hdu(
        &mut self,
        file: &[Place; 3],
        written: NodeId,
        node: NodeId,
    ) -> Option<Place> {
        let named = matches!(self.ty(written).kind(self.db), TypeKind::Str);
        let find = if named {
            "fits_hdu_named"
        } else {
            "fits_hdu_numbered"
        };
        let mut given = file.to_vec();
        given.push(self.borrow(written));
        let given = given.into_iter().map(Argument::Borrow).collect();
        let hdu = Place::from(self.temporary(self.int_type(), node));
        self.csv_call(find, given, hdu.clone(), node).then_some(hdu)
    }

    /// The text and the number by which `<std>/astrobaryon_table_votable.byn` finds the table that
    /// `written`, the `table_id=` of the `Table.read` call `node`, chooses: the `ID` given, or the
    /// number given and an empty text.
    pub(crate) fn table_id(&mut self, written: NodeId, node: NodeId) -> [Place; 2] {
        let given = self.borrow(written);
        if matches!(self.ty(written).kind(self.db), TypeKind::Str) {
            let int = self.int_type();
            let unnumbered = Operand::Constant(Constant::integer(int, -1));
            return [given, Place::from(self.held(int, unnumbered, node))];
        }
        let text = Type::new(self.db, TypeKind::Str);
        let unnamed = self.table_text_constant("");
        [Place::from(self.held(text, unnamed, node)), given]
    }

    /// `Table.read` of the table in the HDU numbered at `hdu` of the FITS file named at `path`, its
    /// first table for `None`, into `place`: the columns `columns` of the
    /// frame, as the checker found them `checked`, with `fields` what the library is told of
    /// each.
    pub(crate) fn table_read_fits(
        &mut self,
        place: Place,
        (checked, columns): (&[Column<'db>], &[Column<'db>]),
        (path, hdu): (Place, Option<Place>),
        fields: &TableFields,
        node: NodeId,
    ) {
        let hdu = if let Some(hdu) = hdu {
            hdu
        } else {
            let first = Place::from(self.temporary(self.int_type(), node));
            let given = vec![Argument::Borrow(path.clone())];
            if !self.csv_call("fits_first_table", given, first.clone(), node) {
                return;
            }
            first
        };
        let whole = Type::new(self.db, TypeKind::List(self.int_type()));
        let factors = Type::new(self.db, TypeKind::List(self.float_type()));
        let opened = vec![whole, factors, self.texts_type()];
        let opened = Type::new(self.db, TypeKind::Tuple(opened));
        let opened = self.temporary(opened, node);
        let given = [path.clone(), hdu]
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
        if let Some(built) = self.fits_columns_read(columns, sources, None, Some(&converted), node)
        {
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
        self.fits_columns_write(place, (frame, stored), given, Some(fields), node);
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
