//! The HDUs a program makes (roadmap 4.2.19.4): `fits.PrimaryHDU(data, header)`,
//! `fits.ImageHDU(data, header, name, ver=ver)` and `fits.BinTableHDU(frame, header, name,
//! ver=ver)`, with `AstroPy`'s names and argument order. Each gives the library's `fits.HDU`,
//! which `fits.HDUList` collects and `writeto` writes.
//!
//! An image's `data` is an `Array` of integers or floats of any rank, or `None` for an HDU that is
//! a header alone. A table's is a `DataFrame` of the columns `fits.writeto` of a frame takes, and
//! making it fails as that call does, with `ValueError` for text that is not ASCII. `ver` is given
//! by keyword: `AstroPy` has other arguments before it.

use super::Body;
use super::calls::Arguments;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// `fits.member(data=None, header=None, name=None, *, ver=None)`, `member` being
    /// `PrimaryHDU`, which takes no name or version, or `ImageHDU`. The recorded arguments are
    /// those four, each `None` when left out or written `None`.
    pub(super) fn fits_image_hdu(
        &mut self,
        node: NodeId,
        member: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let names: &[&str] = if member == "PrimaryHDU" {
            &["data", "header"]
        } else {
            &["data", "header", "name", "ver"]
        };
        let callee = format!("fits.{member}");
        let Some(given) = self.fits_arguments(node, arguments, names, 0, &callee) else {
            return self.lowerer.unknown();
        };
        let (given, data) = self.fits_hdu_arguments(given);
        if let Some((data, found)) = data {
            match found.kind(self.db) {
                TypeKind::Array { element, .. } if self.is_fits_element(*element) => {}
                TypeKind::Unknown => return self.lowerer.unknown(),
                kind => {
                    let hint = if matches!(kind, TypeKind::DataFrame { .. }) {
                        "a table is a `fits.BinTableHDU(frame)`"
                    } else {
                        "a FITS image holds integers or floats, such as `Array[f32, 2]`"
                    };
                    let message = format!(
                        "`{callee}` takes an `Array` of integers or floats, found `{}`",
                        self.show(found)
                    );
                    return self.lowerer.error(
                        data,
                        &message,
                        "cannot be a FITS image",
                        Some(hint),
                    );
                }
            }
        }
        let Some(hdu) = self.library_class_in("fits_open", "HDU") else {
            return self.lowerer.unknown();
        };
        self.record_fits(node, &callee, given);
        hdu
    }

    /// `fits.BinTableHDU(data, header=None, name=None, *, ver=None)` of a frame, or, when `member`
    /// is `table_to_hdu`, `fits.table_to_hdu(table, *, name=None)`: the same HDU (roadmap
    /// 4.2.19.13).
    pub(super) fn fits_table_hdu(
        &mut self,
        node: NodeId,
        member: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let callee = "fits.BinTableHDU";
        let given = if member == "table_to_hdu" {
            self.fits_arguments(node, arguments, &["table", "name"], 1, "fits.table_to_hdu")
                .map(|given| vec![given[0], None, given[1], None])
        } else {
            let names = ["data", "header", "name", "ver"];
            self.fits_arguments(node, arguments, &names, 1, callee)
        };
        let Some(given) = given else {
            return self.lowerer.unknown();
        };
        let (given, data) = self.fits_hdu_arguments(given);
        let Some((data, found)) = data else {
            return self.lowerer.error(
                node,
                "`fits.BinTableHDU` needs a frame: a table without columns is not built yet",
                "no `data`",
                Some("for example `fits.BinTableHDU(stars, name=\"STARS\")`"),
            );
        };
        match found.kind(self.db) {
            TypeKind::DataFrame { .. } => {}
            TypeKind::Unknown => return self.lowerer.unknown(),
            _ => {
                let message = format!(
                    "`fits.BinTableHDU` takes a `DataFrame`, found `{}`",
                    self.show(found)
                );
                return self.lowerer.error(
                    data,
                    &message,
                    "cannot be a FITS table",
                    Some("an array is a `fits.ImageHDU(image)`"),
                );
            }
        }
        let Some(hdu) = self.library_class_in("fits_open", "HDU") else {
            return self.lowerer.unknown();
        };
        if !self.fits_columns_written(node, callee, found) {
            return self.lowerer.unknown();
        }
        self.record_fits(node, callee, given);
        self.raises_library_error(node, hdu, "ValueError")
    }

    /// `fits.BinTableHDU.from_columns(columns, header=None, name=None, *, ver=None)`, `AstroPy`'s
    /// class method (roadmap 4.2.19.7): a call of `from_columns` in
    /// `<std>/fits_columns_table.byn`. `fits.TableHDU.from_columns`, of an ASCII table, is one of
    /// `ascii_from_columns` in `<std>/fits_ascii_write.byn` (roadmap 4.2.5.12). `None` when
    /// `function` names something else.
    pub(super) fn fits_from_columns(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let method = self.tree.child(function, Role::Attribute)?;
        if self.tree.text(method, self.text) != "from_columns" {
            return None;
        }
        let class = self.tree.child(function, Role::Value)?;
        let named = self.tree.child(class, Role::Attribute).unwrap_or(class);
        match self.lowerer.definition(named) {
            Some(Definition::Standard {
                module: "fits",
                member: Some(member),
            }) if member == "BinTableHDU" => {
                let (file, name) = self.library_function("fits_columns_table", "from_columns")?;
                let callee = "fits.BinTableHDU.from_columns";
                Some(self.call_item(node, callee, file, name, arguments))
            }
            Some(Definition::Standard {
                module: "fits",
                member: Some(member),
            }) if member == "TableHDU" => {
                let (file, name) =
                    self.library_function("fits_ascii_write", "ascii_from_columns")?;
                let callee = "fits.TableHDU.from_columns";
                Some(self.call_item(node, callee, file, name, arguments))
            }
            _ => None,
        }
    }

    /// Types the arguments `given` of an HDU, its data, header, name and version, in the order
    /// they are written: the four, `None` for one left out or written `None`, and the data with
    /// its type.
    fn fits_hdu_arguments(
        &mut self,
        mut given: Vec<Option<NodeId>>,
    ) -> (Vec<Option<NodeId>>, Option<(NodeId, Type<'db>)>) {
        given.resize(4, None);
        for argument in &mut given {
            *argument = argument.filter(|&argument| self.tree.kind(argument) != SyntaxKind::None);
        }
        let mut data = None;
        for position in self.source_order(&given) {
            match (position, given[position]) {
                (0, Some(argument)) => data = Some((argument, self.expression(argument, None))),
                (1, Some(header)) => {
                    let found = self.expression(header, None);
                    if let Some(expected) = self.library_class_in("fits", "Header") {
                        self.expect(header, expected, found, "a header is");
                    }
                }
                (2, Some(name)) => {
                    let str = Type::new(self.db, TypeKind::Str);
                    let found = self.expression(name, Some(str));
                    self.expect(name, str, found, "an extension's name is");
                }
                (3, Some(version)) => {
                    let int = TypeKind::Primitive(Primitive::Integer(Integer::I64));
                    let int = Type::new(self.db, int);
                    let found = self.expression(version, Some(int));
                    self.expect(version, int, found, "an extension's version is");
                }
                _ => {}
            }
        }
        (given, data)
    }
}
