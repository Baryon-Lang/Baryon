//! The `fits` module (decision 0044): `fits.getheader`, `fits.getdata` and `fits.writeto`,
//! each a call of a [`Builtin::ArrayFile`] that can fail with `OSError`, and the reads and
//! writes of a `Header`'s values, each a call of a library function.
//!
//! - `fits.getheader(filename, ext)` writes the HDU's cards straight into the `Header`'s one
//!   field, a `list[str]`. An `ext` left out is 0, the primary HDU.
//! - `fits.getdata(filename, ext)` passes the path and the HDU; the element type and rank are
//!   the destination's. Where the destination is a `DataFrame`, the checker recorded the call
//!   as `fits.table`, a binary table that the `fits_table` module reads (decision 0079).
//!   `fits.writeto` of a frame the checker recorded as `fits.write_table`, a binary table that
//!   module writes (roadmap 4.2.5.2).
//! - `fits.writeto(filename, data, header, overwrite)` borrows the array and the header's
//!   cards; an `overwrite` left out is `False`, and a header left out passes no cards, which
//!   tells the runtime to write `AstroPy`'s `EXTEND` card.
//! - `header[key]`, `key in header` and `header[key] = value` are calls the checker recorded
//!   on the subscript, the comparison or the target, of functions of `<std>/fits.byn`:
//!   [`Builder::is_library_access`] finds them, and [`Builder::call`] lowers each.
//!
//! Each call's error edge goes where any failing call's does (the `errors` module).

use crate::builder::Builder;
use mir::{
    Argument, ArrayFile, Builtin, Constant, ConstantValue, Operand, Place, Projection, Rvalue,
};
use syntax::{NodeId, SyntaxKind};
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The call `node` of the `fits` built-in `name` into `place`; `arguments` are as the
    /// checker recorded them, `None` for one left out.
    pub(crate) fn fits_call(
        &mut self,
        place: Place,
        name: &str,
        arguments: &[Option<NodeId>],
        node: NodeId,
    ) {
        let int = self.int_type();
        match (name, arguments) {
            ("fits.table", &[Some(path), ext]) => {
                return self.frame_read_fits(place, path, ext, node);
            }
            ("fits.write_table", &[Some(path), Some(frame), overwrite]) => {
                return self.frame_write_fits(place, path, frame, overwrite, node);
            }
            _ => {}
        }
        let (method, given, place) = match (name, arguments) {
            ("fits.getheader" | "fits.getdata", &[Some(path), ext]) => {
                let path = self.text_argument(path);
                let ext = Argument::Owned(ext.map_or_else(
                    || Operand::Constant(Constant::integer(int, 0)),
                    |ext| self.operand_as(ext, int),
                ));
                if name == "fits.getdata" {
                    // No decoded pixels: an empty `Array[u8, 1]`, as for any HDU that is not a
                    // tile-compressed image, which the standard library does not decode yet.
                    let decoded = self.no_decoded_pixels(node);
                    (ArrayFile::FitsData, vec![path, ext, decoded], place)
                } else {
                    // The `Header`'s one field, its cards.
                    let cards = place.project(Projection::Field(0));
                    (ArrayFile::FitsHeader, vec![path, ext], cards)
                }
            }
            ("fits.writeto", &[Some(path), Some(data), overwrite, header]) => {
                let path = self.text_argument(path);
                let data = Argument::Borrow(self.borrow(data));
                let bool = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
                let overwrite = Argument::Owned(overwrite.map_or_else(
                    || {
                        Operand::Constant(Constant {
                            ty: bool,
                            value: ConstantValue::Bool(false),
                        })
                    },
                    |overwrite| self.operand(overwrite),
                ));
                // The `checksum` flag: false, as `CHECKSUM` cards are not written yet.
                let checksum = Argument::Owned(Operand::Constant(Constant {
                    ty: bool,
                    value: ConstantValue::Bool(false),
                }));
                let mut given = vec![path, data, overwrite, checksum];
                if let Some(header) = header {
                    let cards = self.borrow(header).project(Projection::Field(0));
                    given.push(Argument::Borrow(cards));
                }
                (ArrayFile::FitsWrite, given, place)
            }
            _ => return self.unsupported(node, "these arguments of a `fits` function"),
        };
        self.raising_call(Builtin::ArrayFile(method), given, place, node);
    }

    /// An empty `Array[u8, 1]`, borrowed: the decoded pixels `FitsData` takes for an HDU that is
    /// not a tile-compressed image. Dropped when the statement ends.
    fn no_decoded_pixels(&mut self, node: NodeId) -> Argument<'db> {
        let byte = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U8)),
        );
        let bytes = Type::new(
            self.db,
            TypeKind::Array {
                element: byte,
                rank: 1,
            },
        );
        let decoded = self.temporary(bytes, node);
        let length = Operand::Constant(Constant::integer(self.int_type(), 0));
        self.assign(
            Place::from(decoded),
            Rvalue::NewArray(bytes, vec![length]),
            node,
        );
        self.drop_later(decoded);
        Argument::Borrow(Place::from(decoded))
    }

    /// Whether `node`, a subscript or a comparison, is a read of a `Header`, or the target of a
    /// write to one: a call of a library function the checker recorded at it. A `NetCDF`
    /// `ds.variables[name]` is one too, and `var[:]` and the target of `var[:] = values`, each
    /// a built-in call (decision 0047), as are an HDF5 dataset's `dset[...]` and the target of
    /// `f.attrs[name] = values` of an array (decision 0052).
    pub(crate) fn is_library_access(&self, node: NodeId) -> bool {
        matches!(
            self.tree.kind(node),
            SyntaxKind::Subscript | SyntaxKind::Compare
        ) && self
            .typed
            .call(node)
            .is_some_and(|call| match &call.callee {
                types::Callee::Function(_) => true,
                types::Callee::Builtin(name) => {
                    matches!(
                        name.as_str(),
                        "netCDF4.read" | "netCDF4.write" | "h5by.read" | "h5by.set_array"
                    )
                }
                _ => false,
            })
    }

    /// `header[key] = value` or `var[:] = values`, the assignment to the subscript `target`, as
    /// the call the checker recorded at the target, whose result is `None`.
    pub(crate) fn library_store(&mut self, target: NodeId) {
        let nothing = Type::new(self.db, TypeKind::None);
        let result = self.temporary(nothing, target);
        self.call(Place::from(result), target);
    }
}
