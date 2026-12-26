//! Changing a FITS file or an HDU (roadmap 4.2.19.5). `fits.append`, `fits.update` and `hdu.data =
//! image` first make an HDU of the program's array or frame, as `fits.ImageHDU` and
//! `fits.BinTableHDU` do (the `fits_make` module), then hand it to a function of
//! `<std>/fits_update.byn`:
//!
//! - `hdu_appended(path, hdu, checksum)`, whose HDU is a primary one, as a file that is not there
//!   yet needs;
//! - `hdu_updated(path, hdu, number)` or `hdu_updated_named(path, hdu, name, version)`, a version
//!   left out being 1, as in `AstroPy`;
//! - `hdu_data_set(hdu, made)`, which changes the program's HDU.
//!
//! Each fails with the errors its signature declares, at the call or the assignment.

use crate::builder::Builder;
use mir::{Argument, Callee, Constant, Operand, Place, Projection};
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// `fits.append(path, data, header, checksum=checksum)`, the call `node`, into `place`.
    pub(crate) fn fits_append(
        &mut self,
        place: Place,
        path: NodeId,
        data: (NodeId, Option<NodeId>),
        checksum: Option<NodeId>,
        node: NodeId,
    ) {
        let path = self.borrow(path);
        let Some(made) = self.fits_new_hdu(data, true, node) else {
            return;
        };
        let bool = self.boolean_type();
        let checksum = self.fits_flag(checksum);
        let checksum = Place::from(self.held(bool, checksum, node));
        let given = vec![
            Argument::Borrow(path),
            Argument::Owned(made),
            Argument::Borrow(checksum),
        ];
        self.csv_call("hdu_appended", given, place, node);
    }

    /// `fits.update(path, data, header, ext, version)`, the call `node`, into `place`.
    pub(crate) fn fits_update(
        &mut self,
        place: Place,
        path: NodeId,
        data: (NodeId, Option<NodeId>),
        (ext, version): (NodeId, Option<NodeId>),
        node: NodeId,
    ) {
        let path = self.borrow(path);
        let Some(made) = self.fits_new_hdu(data, false, node) else {
            return;
        };
        let mut given = vec![Argument::Borrow(path), Argument::Owned(made)];
        let which = self.borrow(ext);
        let function = match self.ty(ext).kind(self.db) {
            TypeKind::Str => {
                let int = self.int_type();
                let version = match version {
                    Some(version) => self.operand_as(version, int),
                    None => Operand::Constant(Constant::integer(int, 1)),
                };
                given.push(Argument::Borrow(which));
                given.push(Argument::Borrow(Place::from(self.held(int, version, node))));
                "hdu_updated_named"
            }
            TypeKind::Tuple(_) => {
                for part in 0..2 {
                    given.push(Argument::Borrow(
                        which.clone().project(Projection::Field(part)),
                    ));
                }
                "hdu_updated_named"
            }
            _ => {
                given.push(Argument::Borrow(which));
                "hdu_updated"
            }
        };
        self.csv_call(function, given, place, node);
    }

    /// `hdu.data = data`, the assignment to the attribute `node`, whose result, nothing, goes
    /// into `place`. The HDU of `data` is made before the program's is changed.
    pub(crate) fn fits_set_data(&mut self, place: Place, hdu: NodeId, data: NodeId, node: NodeId) {
        let Some(made) = self.fits_new_hdu((data, None), false, node) else {
            return;
        };
        let Some(changed) = self.changed_place(hdu) else {
            return;
        };
        let given = vec![Argument::InOut(changed), Argument::Owned(made)];
        self.csv_call("hdu_data_set", given, place, node);
    }

    /// `hdu.write(data)` of a `fits.StreamingHDU`, the call `node`, whose `bool` goes into `place`:
    /// `stream_written` of `<std>/fits_stream.byn` with an image HDU of `data`, which holds its
    /// numbers as a file does.
    pub(crate) fn fits_stream(&mut self, place: Place, hdu: NodeId, data: NodeId, node: NodeId) {
        let Some(item) = self.library_item("fits_stream", "stream_written") else {
            return self.unsupported(node, "`hdu.write` without the standard library");
        };
        let Some(Operand::Move(made)) = self.fits_new_hdu((data, None), false, node) else {
            return;
        };
        let Some(changed) = self.changed_place(hdu) else {
            return;
        };
        let callee = Callee::Function {
            item,
            type_arguments: Vec::new(),
        };
        let given = vec![Argument::InOut(changed), Argument::Borrow(made)];
        self.raising_callee(callee, given, place, node);
    }

    /// The HDU of `data`, an array or a frame, with the cards of `header`, in a temporary of the
    /// statement: a primary one for an array when `primary`, else an extension. `None` after a
    /// report.
    fn fits_new_hdu(
        &mut self,
        (data, header): (NodeId, Option<NodeId>),
        primary: bool,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let Some(hdu): Option<Type<'db>> = self.fits_hdu_type() else {
            self.unsupported(node, "a FITS HDU without the standard library");
            return None;
        };
        let made = self.temporary(hdu, node);
        let named = (header, None, None);
        if self.frame_columns(data).is_some() {
            self.fits_table_hdu(Place::from(made), data, named, node);
        } else {
            self.fits_image_hdu(Place::from(made), (Some(data), primary), named, node);
        }
        self.drop_later(made);
        Some(Operand::Move(Place::from(made)))
    }
}
