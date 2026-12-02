//! The `h5by` module's reads of HDF5 files (decision 0052): the file's description, the
//! deflated chunks a read needs inflated, and a dataset's values read; its writes, a new file
//! and each change to it; and the `netCDF4`
//! module's reads of a variable, which take the same arguments, since a NetCDF-4 file is HDF5
//! and its deflated chunks are inflated the same way.
//!
//! | Method | Runtime call |
//! | --- | --- |
//! | [`Hdf5Open`](mir::ArrayFile::Hdf5Open) | `baryon_rt_hdf5_open(path, length, out, error)` |
//! | [`Hdf5Chunks`](mir::ArrayFile::Hdf5Chunks) | `baryon_rt_hdf5_chunks(path, length, name, name_length, items, item_count, out, error)` |
//! | [`Hdf5Read`](mir::ArrayFile::Hdf5Read) | `baryon_rt_hdf5_read(path, length, name, name_length, items, item_count, inflated, sizes, element, rank, out, error)` |
//! | [`NetcdfChunks`](mir::ArrayFile::NetcdfChunks) | `baryon_rt_netcdf_chunks(path, length, name, name_length, items, item_count, out, error)` |
//! | [`NetcdfRead`](mir::ArrayFile::NetcdfRead) | `baryon_rt_netcdf_read(path, length, name, name_length, items, item_count, inflated, sizes, element, rank, out, error)` |
//! | [`Hdf5Create`](mir::ArrayFile::Hdf5Create) | `baryon_rt_hdf5_create(path, length, out, error)` |
//! | [`Hdf5Change`](mir::ArrayFile::Hdf5Change) | `baryon_rt_hdf5_change(writer, line, length, array, rank, element, out, error)` |
//!
//! A writer, the `_Writer | None` a `File` holds, is passed as its pointer, or null for `None`,
//! a file opened to read, which the runtime refuses with h5py's error. A change with no values
//! passes a null array.
//!
//! The items of a subscript are passed as a `NetCDF` call passes them, and the element type as
//! a FITS call does. The inflated chunks and their sizes are passed as the addresses of their
//! arrays' headers, as a write passes its array, so the runtime reads the elements they see.

use crate::Unsupported;
use crate::function::Function;
use mir::{Argument, ArrayFile, Place};
use types::{StandardType, TypeKind};

impl<'db> Function<'_, '_, 'db> {
    /// The runtime function an HDF5 call, or a `NetCDF` read, of `method` calls, and its
    /// parameters before the error's address, for `arguments` and the result's place
    /// `destination`.
    pub(super) fn hdf5_parameters(
        &mut self,
        method: ArrayFile,
        arguments: &[Argument<'db>],
        destination: &Place,
    ) -> Result<(&'static str, Vec<String>), Unsupported> {
        let name = method.name();
        let call = match (method, arguments) {
            (ArrayFile::Hdf5Open, [path]) => {
                let (bytes, length) = self.text_argument(path)?;
                let (out, _) = self.place(destination)?;
                let parameters = vec![
                    format!("ptr {bytes}"),
                    format!("i64 {length}"),
                    format!("ptr {out}"),
                ];
                ("baryon_rt_hdf5_open", parameters)
            }
            (ArrayFile::Hdf5Chunks | ArrayFile::NetcdfChunks, [path, dataset, items @ ..]) => {
                let (bytes, length) = self.text_argument(path)?;
                let (dataset, dataset_length) = self.text_argument(dataset)?;
                let (out, _) = self.place(destination)?;
                let (items, item_count) = self.subscript_items(items, name)?;
                let parameters = vec![
                    format!("ptr {bytes}"),
                    format!("i64 {length}"),
                    format!("ptr {dataset}"),
                    format!("i64 {dataset_length}"),
                    format!("ptr {items}"),
                    format!("i64 {item_count}"),
                    format!("ptr {out}"),
                ];
                let symbol = if method == ArrayFile::NetcdfChunks {
                    "baryon_rt_netcdf_chunks"
                } else {
                    "baryon_rt_hdf5_chunks"
                };
                (symbol, parameters)
            }
            (
                ArrayFile::Hdf5Read | ArrayFile::NetcdfRead,
                [
                    path,
                    dataset,
                    Argument::Borrow(inflated),
                    Argument::Borrow(sizes),
                    items @ ..,
                ],
            ) => {
                let (bytes, length) = self.text_argument(path)?;
                let (dataset, dataset_length) = self.text_argument(dataset)?;
                let (inflated, _) = self.place(inflated)?;
                let (sizes, _) = self.place(sizes)?;
                let (out, ty) = self.place(destination)?;
                let (element, rank) = self.array(ty)?;
                let code = self.fits_code(element, name)?;
                let (items, item_count) = self.subscript_items(items, name)?;
                let parameters = vec![
                    format!("ptr {bytes}"),
                    format!("i64 {length}"),
                    format!("ptr {dataset}"),
                    format!("i64 {dataset_length}"),
                    format!("ptr {items}"),
                    format!("i64 {item_count}"),
                    format!("ptr {inflated}"),
                    format!("ptr {sizes}"),
                    format!("i32 {code}"),
                    format!("i64 {rank}"),
                    format!("ptr {out}"),
                ];
                let symbol = if method == ArrayFile::NetcdfRead {
                    "baryon_rt_netcdf_read"
                } else {
                    "baryon_rt_hdf5_read"
                };
                (symbol, parameters)
            }
            (ArrayFile::Hdf5Create, [path]) => {
                let (bytes, length) = self.text_argument(path)?;
                let (out, _) = self.place(destination)?;
                let parameters = vec![
                    format!("ptr {bytes}"),
                    format!("i64 {length}"),
                    format!("ptr {out}"),
                ];
                ("baryon_rt_hdf5_create", parameters)
            }
            (ArrayFile::Hdf5Change, [Argument::Borrow(writer), line, values @ ..]) => (
                "baryon_rt_hdf5_change",
                self.change_parameters(writer, line, values, destination)?,
            ),
            _ => return Err(Unsupported::new(format!("`{name}` with these arguments"))),
        };
        Ok(call)
    }

    /// The parameters of `baryon_rt_hdf5_change` before the error's address: the `File`'s
    /// `writer`, the change's `line`, the array of `values` or null when the change has none,
    /// and the place `destination` of the lines that describe what it added.
    fn change_parameters(
        &mut self,
        writer: &Place,
        line: &Argument<'db>,
        values: &[Argument<'db>],
        destination: &Place,
    ) -> Result<Vec<String>, Unsupported> {
        let name = ArrayFile::Hdf5Change.name();
        let writer = self.writer(writer)?;
        let (bytes, length) = self.text_argument(line)?;
        let (array, rank, code) = match values {
            [] => ("null".to_owned(), 0, 0),
            [Argument::Borrow(array)] => {
                let (address, ty) = self.place(array)?;
                let (element, rank) = self.array(ty)?;
                (address, rank, self.fits_code(element, name)?)
            }
            _ => return Err(Unsupported::new(format!("`{name}` with these arguments"))),
        };
        let (out, _) = self.place(destination)?;
        Ok(vec![
            format!("ptr {writer}"),
            format!("ptr {bytes}"),
            format!("i64 {length}"),
            format!("ptr {array}"),
            format!("i64 {rank}"),
            format!("i32 {code}"),
            format!("ptr {out}"),
        ])
    }

    /// The pointer to the runtime's open HDF5 file the writer at `place` holds: a `_Writer`'s,
    /// or a `_Writer | None`'s, null for `None`.
    fn writer(&mut self, place: &Place) -> Result<String, Unsupported> {
        let (address, ty) = self.place(place)?;
        let pointer = match ty.kind(self.types.db) {
            TypeKind::Standard(StandardType::Hdf5Writer) => {
                self.emit(&format!("load ptr, ptr {address}"))
            }
            TypeKind::Optional(_) => {
                let pair = self.types.value(ty)?;
                let at = self.emit(&format!(
                    "getelementptr inbounds {pair}, ptr {address}, i32 0, i32 0"
                ));
                let pointer = self.emit(&format!("load ptr, ptr {at}"));
                let at = self.emit(&format!(
                    "getelementptr inbounds {pair}, ptr {address}, i32 0, i32 1"
                ));
                let present = self.emit(&format!("load i1, ptr {at}"));
                self.emit(&format!("select i1 {present}, ptr {pointer}, ptr null"))
            }
            _ => return Err(self.types.unsupported(ty)),
        };
        Ok(pointer)
    }

    /// Frees the runtime's open HDF5 file the `_Writer` at `address` points to.
    pub(crate) fn drop_hdf5_writer(&mut self, address: &str) {
        let writer = self.emit(&format!("load ptr, ptr {address}"));
        self.declare(
            "baryon_rt_hdf5_drop",
            "declare void @baryon_rt_hdf5_drop(ptr) nounwind",
        );
        self.line(&format!("call void @baryon_rt_hdf5_drop(ptr {writer})"));
    }
}
