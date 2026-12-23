//! `TimeSeries.read(path, format="tess.fits")` of `astrobaryon.timeseries`: a light curve of the
//! TESS or Kepler telescope read into a frame with a column of times (decision 0100, rule 8,
//! roadmap 4.2.6.10).
//!
//! The file is a FITS table, read as `Table.read` reads one ([`crate::table_fits`]). What a light
//! curve adds is Baryon code in `<std>/astrobaryon_light_curves.byn`: `light_curve_open` gives the
//! plan for its columns and says which rows have a time, and `light_curve_column` makes the times.
//! The whole table is read, then the rows with a time are chosen from it as `df[mask]` chooses
//! them.

use crate::builder::Builder;
use mir::{Argument, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Type, TypeKind};

impl Builder<'_> {
    /// The call `node` of `TimeSeries.read` into `place`, the frame's type being the call's own;
    /// `given` holds the values it computes, the path first.
    ///
    /// Cost at run time: what `fits.getdata` costs, the times read twice more, and one copy of the
    /// rows that have a time.
    pub(crate) fn time_series_read(
        &mut self,
        place: Place,
        given: &[Option<NodeId>],
        node: NodeId,
    ) {
        let (Some(checked), Some(columns), &[Some(path), ..]) =
            (self.checked_columns(node), self.frame_columns(node), given)
        else {
            return self.unsupported(node, "`TimeSeries.read` without the frame's type");
        };
        let path = self.borrow(path);
        let format = self.table_keyword("format", node);
        let Some(fields) = self.table_fields(checked, node) else {
            return;
        };
        let list = |element| Type::new(self.db, TypeKind::List(element));
        let opened = vec![
            list(self.int_type()),
            list(self.float_type()),
            self.array_of(self.boolean_type()),
        ];
        let opened = self.temporary(Type::new(self.db, TypeKind::Tuple(opened)), node);
        let given = [path.clone(), format]
            .into_iter()
            .chain(fields.iter().copied().map(Place::from))
            .map(Argument::Borrow)
            .collect();
        if !self.csv_call("light_curve_open", given, Place::from(opened), node) {
            return;
        }
        self.drop_later(opened);
        let part = |field| Place::from(opened).project(Projection::Field(field));
        let sources = (part(0), path, Place::from(fields[0]));
        let converted = (checked, part(1), None);
        let Some(built) = self.fits_columns_read(columns, sources, None, Some(&converted), node)
        else {
            return;
        };
        let ty = self.ty(node);
        let whole = self.temporary(ty, node);
        self.assign(Place::from(whole), Rvalue::Aggregate(ty, built), node);
        self.drop_later(whole);
        let chosen = self.temporary(ty, node);
        let timed = ("masked", &part(2));
        self.each_column(Place::from(chosen), node, &Place::from(whole), timed, node);
        self.assign(place, Rvalue::Use(Operand::Move(Place::from(chosen))), node);
    }
}
