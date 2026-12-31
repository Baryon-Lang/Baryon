//! The `fits` module (decision 0044): `fits.getheader`, `fits.getdata` and `fits.writeto`,
//! each a call of a [`Builtin::ArrayFile`] that can fail with `OSError`, and the reads and
//! writes of a `Header`'s values, each a call of a library function.
//!
//! - `fits.getheader(filename, ext)` reads the HDU's cards, a `list[str]`, and moves them into
//!   the `Header`'s one field. An `ext` left out is 0, the primary HDU. The cards of a
//!   tile-compressed image go through `<std>/fits_gzip.byn`'s `cards_read` on the way, which
//!   gives the image's instead of its table's (roadmap 4.2.19.26), and reads those of a gzipped
//!   file (roadmap 4.2.19.29).
//! - `fits.getdata(filename, ext, checksum=checksum)` checks the file's checksums first when
//!   `checksum` is given, asks `<std>/fits.byn`'s `_tiles` to decode the HDU when it is a
//!   tile-compressed image, then passes the path, the HDU and the decoded pixels; the element type
//!   and rank are the destination's. An `ext` left out is `AstroPy`'s choice, which
//!   `_first_image` makes. Where the destination is a `DataFrame`, the checker recorded the call
//!   as `fits.table`, a binary table that the `fits_table` module reads (decision 0079).
//!   `fits.writeto` of a frame the checker recorded as `fits.write_table`, a binary table that
//!   module writes (roadmap 4.2.5.2).
//!   For the `data` of an `HDU`, `<std>/fits_made.byn`'s `hdu_held` stands in for `_tiles`: of one
//!   the program made, whose path is empty, it gives a FITS file in memory for the runtime to read
//!   in the file's place (roadmap 4.2.19.4).
//! - `fits.writeto(filename, data, header, overwrite, checksum=checksum)` borrows the array
//!   and the header's cards; an `overwrite` or `checksum` left out is `False`, and a header
//!   left out passes no cards, which tells the runtime to write `AstroPy`'s `EXTEND` card.
//! - `header[key]`, `key in header`, `header[key] = value`, `header.comments[key]` and
//!   `card.value` are calls the checker recorded on the subscript, the comparison, the
//!   attribute or the target, of functions of `<std>/fits_header_access.byn`:
//!   [`Builder::is_library_access`] finds them, and [`Builder::call`] lowers each.
//!
//! Each call's error edge goes where any failing call's does (the `errors` module).

use crate::builder::Builder;
use mir::{
    Argument, ArrayFile, Builtin, Callee, Constant, ConstantValue, Operand, Place, Projection,
    Rvalue,
};
use syntax::{NodeId, SyntaxKind};
use types::{Item, Primitive, Type, TypeKind};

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
            ("fits.section", [Some(section), items @ ..]) => {
                self.fits_section(place, *section, items, node);
            }
            ("fits.table", &[Some(path), ext]) => {
                self.frame_read_fits(place, path, ext, node);
            }
            ("fits.write_table", &[Some(path), Some(frame), overwrite]) => {
                self.frame_write_fits(place, path, frame, overwrite, node);
            }
            ("fits.getdata", &[Some(path), ext, checksum]) => {
                self.fits_getdata(place, path, (ext, checksum), node);
            }
            ("fits.getdata_header", &[Some(path), ext, checksum]) => {
                self.fits_getdata_header(place, path, (ext, checksum), node);
            }
            ("fits.PrimaryHDU" | "fits.ImageHDU", &[data, header, name_given, version]) => {
                let primary = name == "fits.PrimaryHDU";
                let named = (header, name_given, version);
                self.fits_image_hdu(place, (data, primary), named, node);
            }
            ("fits.BinTableHDU", &[Some(frame), header, name, version]) => {
                self.fits_table_hdu(place, frame, (header, name, version), node);
            }
            ("fits.GroupData", &[Some(images), bitpix, pardata, parnames]) => {
                self.fits_group_data(place, images, (bitpix, pardata, parnames), node);
            }
            ("fits.append", &[Some(path), Some(data), header, checksum]) => {
                self.fits_append(place, path, (data, header), checksum, node);
            }
            ("fits.update", &[Some(path), Some(data), header, Some(ext), version]) => {
                self.fits_update(place, path, (data, header), (ext, version), node);
            }
            ("fits.set_data", &[Some(hdu), Some(data)]) => {
                self.fits_set_data(place, hdu, data, node);
            }
            ("fits.stream", &[Some(hdu), Some(data)]) => {
                self.fits_stream(place, hdu, data, node);
            }
            ("fits.writeto", &[Some(path), Some(data), overwrite, header, checksum]) => {
                let flags = (overwrite, checksum);
                self.fits_writeto(place, (path, data), header, flags, node);
            }
            ("fits.getheader", &[Some(path), ext]) => {
                let path = self.borrow(path);
                let ext = ext.map_or_else(
                    || Operand::Constant(Constant::integer(int, 0)),
                    |ext| self.operand_as(ext, int),
                );
                let ext = Place::from(self.held(int, ext, node));
                let ty = self.ty(node);
                self.fits_getheader(place, (path, ext), ty, node);
            }
            _ => self.unsupported(node, "these arguments of a `fits` function"),
        }
    }

    /// `fits.writeto(path, data, header, overwrite, checksum=checksum)` of an image, the call
    /// `node`, whose result `None` goes into `place`. `<std>/gzip_named.byn` first says where the
    /// runtime writes the plain file: at `path`, or beside it when that name ends in `.gz`; and
    /// then makes the gzip file of it (roadmap 4.2.19.48). Each call goes to the error edge of
    /// `node`.
    fn fits_writeto(
        &mut self,
        place: Place,
        (path, data): (NodeId, NodeId),
        header: Option<NodeId>,
        (overwrite, checksum): (Option<NodeId>, Option<NodeId>),
        node: NodeId,
    ) {
        let (Some(naming), Some(packing)) = (
            self.library_item("gzip_named", "image_name"),
            self.library_item("gzip_named", "packed"),
        ) else {
            return self.unsupported(node, "`fits.writeto` without the standard library");
        };
        let path = self.borrow(path);
        let data = self.borrow(data);
        let overwrite = self.fits_flag(overwrite);
        let overwrite = Place::from(self.held(self.boolean_type(), overwrite, node));
        let checksum = self.fits_flag(checksum);
        let cards = header.map(|header| self.borrow(header).project(Projection::Field(0)));
        let callee = |item| Callee::Function {
            item,
            type_arguments: Vec::new(),
        };
        let plain = self.temporary(Type::new(self.db, TypeKind::Str), node);
        self.drop_later(plain);
        let plain = Place::from(plain);
        let named = vec![
            Argument::Borrow(path.clone()),
            Argument::Borrow(overwrite.clone()),
        ];
        self.raising_callee(callee(naming), named, plain.clone(), node);
        let mut given = vec![
            Argument::Borrow(plain.clone()),
            Argument::Borrow(data),
            Argument::Owned(Operand::Copy(overwrite)),
            Argument::Owned(checksum),
        ];
        given.extend(cards.map(Argument::Borrow));
        let nothing = Type::new(self.db, TypeKind::None);
        let written = Place::from(self.temporary(nothing, node));
        let write = Builtin::ArrayFile(ArrayFile::FitsWrite);
        self.raising_call(write, given, written, node);
        let both = vec![Argument::Borrow(plain), Argument::Borrow(path)];
        self.raising_callee(callee(packing), both, place, node);
    }

    /// `fits.getheader(path, ext)` into `place`, of the type `ty`: the runtime reads the cards, and
    /// `<std>/fits_gzip.byn`'s `cards_read` turns those of a tile-compressed image's table into the
    /// image's, as `AstroPy` gives them (roadmap 4.2.19.26), and reads those of a gzipped file, of
    /// which the runtime gives none (roadmap 4.2.19.29). The header is written at once, as
    /// [`Self::wrapped_call`] says.
    pub(crate) fn fits_getheader(
        &mut self,
        place: Place,
        (path, ext): (Place, Place),
        ty: Type<'db>,
        node: NodeId,
    ) {
        let Some(item) = self.library_item("fits_gzip", "cards_read") else {
            return self.unsupported(node, "`fits.getheader` without the standard library");
        };
        let texts = Type::new(self.db, TypeKind::List(Type::new(self.db, TypeKind::Str)));
        let read = Place::from(self.temporary(texts, node));
        self.raising_call(
            Builtin::ArrayFile(ArrayFile::FitsHeader),
            vec![
                Argument::Borrow(path.clone()),
                Argument::Owned(Operand::Copy(ext.clone())),
            ],
            read.clone(),
            node,
        );
        let cards = Place::from(self.temporary(texts, node));
        let callee = Callee::Function {
            item,
            type_arguments: Vec::new(),
        };
        let given = vec![
            Argument::Borrow(path),
            Argument::Borrow(ext),
            Argument::Owned(Operand::Move(read)),
        ];
        self.raising_callee(callee, given, cards.clone(), node);
        self.assign(
            place,
            Rvalue::Aggregate(ty, vec![Operand::Move(cards)]),
            node,
        );
    }

    /// The value of a flag of `fits.writeto` or `fits.getdata`, `False` when left out.
    pub(crate) fn fits_flag(&mut self, flag: Option<NodeId>) -> Operand<'db> {
        let bool = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        flag.map_or_else(
            || {
                Operand::Constant(Constant {
                    ty: bool,
                    value: ConstantValue::Bool(false),
                })
            },
            |flag| self.operand(flag),
        )
    }

    /// `fits.getdata(path, ext, checksum=checksum)` of an image into `place`: when `checksum`
    /// is given, the runtime first checks the file's checksums (roadmap 4.2.5.5); then
    /// `<std>/fits.byn`'s `_tiles(path, ext)` decodes the image when the HDU is a
    /// tile-compressed one (roadmap 4.2.5.3), and gives an empty `Array[u8, 1]` for any other
    /// HDU; then the runtime reads the image, taking the decoded pixels when there are any. An
    /// `ext` left out is what `_first_image(path)` gives, `AstroPy`'s choice: the primary HDU, or
    /// HDU 1 when the primary HDU has no axes, where a compressed image always is. Each call goes
    /// to the `getdata` call's error edge. Gives the places that hold the path and the HDU, or
    /// `None` after a report.
    pub(crate) fn fits_getdata(
        &mut self,
        place: Place,
        path: NodeId,
        (ext, checksum): (Option<NodeId>, Option<NodeId>),
        node: NodeId,
    ) -> Option<(Place, Place)> {
        let (Some(tiles), Some(first)) = (
            self.library_item("fits", "_tiles"),
            self.library_item("fits", "_first_image"),
        ) else {
            self.unsupported(node, "`fits.getdata` without the standard library");
            return None;
        };
        // An HDU that the program made has no file; the library function gives its bytes.
        let (hdu, path, given) = self.fits_place(path, ext, node);
        let held = hdu.and_then(|hdu| Some((self.library_item("fits_made", "hdu_held")?, hdu)));
        if checksum.is_some() {
            let checking = Argument::Owned(self.fits_flag(checksum));
            let nothing = Type::new(self.db, TypeKind::None);
            let checked = Place::from(self.temporary(nothing, node));
            let given = vec![Argument::Borrow(path.clone()), checking];
            let verify = Builtin::ArrayFile(ArrayFile::FitsVerify);
            self.raising_call(verify, given, checked, node);
        }
        let ext = given.unwrap_or_else(|| self.fits_first_hdu(first, path.clone(), node));
        let decoded = self.temporary(self.fits_bytes_type(), node);
        self.drop_later(decoded);
        let (item, given) = match held {
            Some((held, hdu)) => (held, vec![hdu]),
            None => (tiles, vec![path.clone(), ext.clone()]),
        };
        let callee = Callee::Function {
            item,
            type_arguments: Vec::new(),
        };
        let given = given.into_iter().map(Argument::Borrow).collect();
        self.raising_callee(callee, given, Place::from(decoded), node);
        let given = vec![
            Argument::Borrow(path.clone()),
            Argument::Owned(Operand::Copy(ext.clone())),
            Argument::Borrow(Place::from(decoded)),
        ];
        self.raising_call(Builtin::ArrayFile(ArrayFile::FitsData), given, place, node);
        Some((path, ext))
    }

    /// The path and the HDU number, held in a temporary, that a read of `node` names: the
    /// arguments `path` and `ext`, or for `hdu.data`, whose two arguments are both the `HDU`, the
    /// first two fields of its first, `_place` (`<std>/fits_open.byn`), after the `HDU` itself.
    pub(crate) fn fits_place(
        &mut self,
        path: NodeId,
        ext: Option<NodeId>,
        node: NodeId,
    ) -> (Option<Place>, Place, Option<Place>) {
        if ext == Some(path) {
            let mut hdu = self.borrow(path);
            if Some(self.ty(path)) != self.fits_hdu_type() {
                // A `GroupData` or a `Group`, whose first field is the HDU of its images.
                hdu = hdu.project(Projection::Field(0));
            }
            let held = hdu.clone().project(Projection::Field(0));
            let number = held.clone().project(Projection::Field(1));
            return (Some(hdu), held.project(Projection::Field(0)), Some(number));
        }
        let given = self.fits_given_hdu(ext, node);
        (None, self.borrow(path), given)
    }

    /// The HDU number that `ext`, the argument of the `fits.getdata` call `node`, gives, held in
    /// a temporary; `None` when the call has no `ext`.
    pub(crate) fn fits_given_hdu(&mut self, ext: Option<NodeId>, node: NodeId) -> Option<Place> {
        let int = self.int_type();
        let number = self.operand_as(ext?, int);
        Some(Place::from(self.held(int, number, node)))
    }

    /// The HDU that a `fits.getdata` call `node` without an `ext` reads of the file `path`: what
    /// the library function `chooser` gives. It is chosen before the read, not asked for with a
    /// number that means none, as every number is one a program may give (roadmap 1.9.1344,
    /// Neon's issue #1923). The call goes to the `getdata` call's error edge.
    ///
    /// Cost at run time: the primary header is read once more.
    pub(crate) fn fits_first_hdu(
        &mut self,
        chooser: Item<'db>,
        path: Place,
        node: NodeId,
    ) -> Place {
        let hdu = Place::from(self.temporary(self.int_type(), node));
        let callee = Callee::Function {
            item: chooser,
            type_arguments: Vec::new(),
        };
        self.raising_callee(callee, vec![Argument::Borrow(path)], hdu.clone(), node);
        hdu
    }

    /// Whether `node`, a subscript, a comparison or an attribute, is a read of a `Header` or of
    /// a `Card`'s value, or the target of a write to a header: a call of a library function the
    /// checker recorded at it. A `NetCDF`
    /// `ds.variables[name]` is one too, and `var[:]` and the target of `var[:] = values`, each
    /// a built-in call (decision 0047), as are an HDF5 dataset's `dset[...]` and the target of
    /// `f.attrs[name] = values` of an array (decision 0052), and `Array.load(path)["x"]` of a
    /// `.npz` archive (decision 0043).
    pub(crate) fn is_library_access(&self, node: NodeId) -> bool {
        matches!(
            self.tree.kind(node),
            SyntaxKind::Subscript | SyntaxKind::Compare | SyntaxKind::Attribute
        ) && self
            .typed
            .call(node)
            .is_some_and(|call| match &call.callee {
                types::Callee::Function(_) => true,
                types::Callee::Builtin(name) => {
                    matches!(
                        name.as_str(),
                        "fits.getdata"
                            | "fits.section"
                            | "fits.set_data"
                            | "fits.table"
                            | "netCDF4.read"
                            | "netCDF4.write"
                            | "h5by.read"
                            | "h5by.set_array"
                            | "Array.load[...]"
                            | "Unit.physical_type"
                            | "Unit.equals"
                            | "Unit.differs"
                    )
                }
                _ => false,
            })
    }

    /// `header[key] = value`, `var[:] = values`, or `x[i] = value` and `del x[i]` on a struct
    /// (decision 0101), the statement on the subscript `target`, as
    /// the call the checker recorded at the target, whose result is `None`.
    pub(crate) fn library_store(&mut self, target: NodeId) {
        let nothing = Type::new(self.db, TypeKind::None);
        let result = self.temporary(nothing, target);
        self.call(Place::from(result), target);
    }
}
