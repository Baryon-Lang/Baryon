//! `fits.getheader`, `fits.getdata`, `fits.writeto` and the check of
//! `fits.getdata(checksum=True)` of FITS files (decision 0044), each a call of the runtime that
//! raises as the other array file calls do.
//!
//! | Method | Runtime call |
//! | --- | --- |
//! | [`FitsHeader`](mir::ArrayFile::FitsHeader) | `baryon_rt_fits_cards(path, length, ext, out, error)` |
//! | [`FitsData`](mir::ArrayFile::FitsData) | `baryon_rt_fits_read(path, length, ext, decoded, element, rank, out, error)` |
//! | [`FitsWrite`](mir::ArrayFile::FitsWrite) | `baryon_rt_fits_write(path, length, array, rank, element, cards, card_count, header, overwrite, checksum, error)` |
//! | [`FitsVerify`](mir::ArrayFile::FitsVerify) | `baryon_rt_fits_verify(path, length, checking, error)` |

use crate::Unsupported;
use crate::function::Function;
use mir::{Argument, ArrayFile, Place};
use types::{Primitive, Type, TypeKind};

impl<'db> Function<'_, '_, 'db> {
    /// The runtime function a FITS call of `method` calls, and its parameters before the
    /// error's address, for `arguments` and the result's place `destination`.
    pub(super) fn fits_parameters(
        &mut self,
        method: ArrayFile,
        arguments: &[Argument<'db>],
        destination: &Place,
    ) -> Result<(&'static str, Vec<String>), Unsupported> {
        let name = method.name();
        let call = match (method, arguments) {
            (ArrayFile::FitsHeader, [path, Argument::Owned(ext)]) => {
                let (bytes, length) = self.text_argument(path)?;
                let (ext, _) = self.value(ext)?;
                let (out, _) = self.place(destination)?;
                let parameters = vec![
                    format!("ptr {bytes}"),
                    format!("i64 {length}"),
                    format!("i64 {ext}"),
                    format!("ptr {out}"),
                ];
                ("baryon_rt_fits_cards", parameters)
            }
            (ArrayFile::FitsData, [path, Argument::Owned(ext), Argument::Borrow(decoded)]) => {
                let (bytes, length) = self.text_argument(path)?;
                let (ext, _) = self.value(ext)?;
                let (decoded, _) = self.place(decoded)?;
                let (out, ty) = self.place(destination)?;
                let (element, rank) = self.array(ty)?;
                let code = self.fits_code(element, name)?;
                let parameters = vec![
                    format!("ptr {bytes}"),
                    format!("i64 {length}"),
                    format!("i64 {ext}"),
                    format!("ptr {decoded}"),
                    format!("i32 {code}"),
                    format!("i64 {rank}"),
                    format!("ptr {out}"),
                ];
                ("baryon_rt_fits_read", parameters)
            }
            (
                ArrayFile::FitsWrite,
                [
                    path,
                    Argument::Borrow(array),
                    Argument::Owned(overwrite),
                    Argument::Owned(checksum),
                    cards @ ..,
                ],
            ) => {
                let (address, ty) = self.place(array)?;
                let (element, rank) = self.array(ty)?;
                let code = self.fits_code(element, name)?;
                let (bytes, length) = self.text_argument(path)?;
                let (overwrite, _) = self.value(overwrite)?;
                let (checksum, _) = self.value(checksum)?;
                let (data, count, header) = match cards {
                    [] => ("null".to_owned(), "0".to_owned(), "false"),
                    [Argument::Borrow(cards)] => {
                        let (list, _) = self.place(cards)?;
                        let data = self.emit(&format!("load ptr, ptr {list}"));
                        (data, self.list_length(&list), "true")
                    }
                    _ => return Err(Unsupported::new(format!("`{name}` with these cards"))),
                };
                let parameters = vec![
                    format!("ptr {bytes}"),
                    format!("i64 {length}"),
                    format!("ptr {address}"),
                    format!("i64 {rank}"),
                    format!("i32 {code}"),
                    format!("ptr {data}"),
                    format!("i64 {count}"),
                    format!("i1 zeroext {header}"),
                    format!("i1 zeroext {overwrite}"),
                    format!("i1 zeroext {checksum}"),
                ];
                ("baryon_rt_fits_write", parameters)
            }
            (ArrayFile::FitsVerify, [path, Argument::Owned(checking)]) => {
                let (bytes, length) = self.text_argument(path)?;
                let (checking, _) = self.value(checking)?;
                let parameters = vec![
                    format!("ptr {bytes}"),
                    format!("i64 {length}"),
                    format!("i1 zeroext {checking}"),
                ];
                ("baryon_rt_fits_verify", parameters)
            }
            _ => return Err(Unsupported::new(format!("`{name}` with these arguments"))),
        };
        Ok(call)
    }

    /// The runtime's `ELEMENT_*` number for a FITS image or a `NetCDF` variable of `element`s:
    /// a number type other than a complex one, which the checker allows. `name` is the call,
    /// for the report of another type.
    pub(in crate::array_files) fn fits_code(
        &self,
        element: Type<'db>,
        name: &str,
    ) -> Result<u32, Unsupported> {
        match (element.kind(self.types.db), self.element_code(element)) {
            (TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_)), Some(code)) => {
                Ok(code)
            }
            _ => Err(Unsupported::new(format!(
                "`{name}` of elements of type `{}`",
                element.display(self.types.db)
            ))),
        }
    }
}
