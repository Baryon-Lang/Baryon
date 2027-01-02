//! The `fits` module's calls (decision 0044): `fits.getdata(filename, ext, *, checksum)`,
//! `fits.getheader(filename, ext)` and `fits.writeto(filename, data, header, overwrite, *,
//! checksum)`, with `AstroPy`'s names and argument order. `checksum` is a `bool` given by
//! keyword, as `AstroPy` takes it, for an image only (roadmap 4.2.5.5).
//!
//! Each can fail with `OSError`. `getdata` gives an `Array[T, rank]` whose element type and
//! rank come from the context, as `Array.load`'s do, else `Array[f64, 2]`; the runtime checks
//! the image against them. A FITS image holds integers or floats, so `T` is one of those.
//! `getval` gives one value of a header, typed by the context (roadmap 4.2.5.8).
//! `getheader` gives the library's `Header`, whose values the `fits_header` module reads.
//! `getdata` with `header=True` gives both, which the `fits_pair` module checks.
//! Where the context needs a `DataFrame`, `getdata` reads a binary table instead, and `writeto`
//! of a frame writes one, which the `fits_table` module checks (decision 0079, roadmap 4.2.5.2).

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, SyntaxKind};
use types::{Call, Callee, Float, Integer, Key, Primitive, Type, TypeKind};

/// `AstroPy`'s keywords of `getdata`, `getheader` and `writeto` that do not apply yet: scaling
/// options, memory maps, and the checksums of `getheader`.
const NOT_TAKEN: [&str; 9] = [
    "lower",
    "upper",
    "view",
    "memmap",
    "do_not_scale_image_data",
    "uint",
    "output_verify",
    "checksum",
    "extname",
];

impl<'db> Body<'db> {
    /// `fits.member(arguments)`. `expected` is the type the context needs, which gives the
    /// element type and the rank of `getdata`'s array.
    pub(super) fn fits_call(
        &mut self,
        node: NodeId,
        member: &str,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        match member {
            "getdata" => match self.keyword_value(arguments, "header") {
                Some(written) => self.fits_pair(node, written, arguments, expected),
                None => self.fits_getdata(node, arguments, expected),
            },
            "getheader" => self.fits_getheader(node, arguments),
            "getval" => self.fits_getval(node, arguments, expected),
            "writeto" => self.fits_writeto(node, arguments),
            "PrimaryHDU" | "ImageHDU" => self.fits_image_hdu(node, member, arguments),
            "append" => self.fits_append(node, arguments),
            "update" => self.fits_update(node, arguments),
            "BinTableHDU" | "table_to_hdu" => self.fits_table_hdu(node, member, arguments),
            "TableHDU" => {
                self.untyped(arguments);
                self.lowerer.error(
                    node,
                    "`fits.TableHDU` is made of columns",
                    "not made this way",
                    Some(
                        "write `fits.TableHDU.from_columns(columns)`, of a list of `fits.Column`s \
                         or of `hdu.columns`",
                    ),
                )
            }
            _ => {
                self.untyped(arguments);
                let message = format!("the `fits` module has no function `{member}` yet");
                self.lowerer.error(
                    node,
                    &message,
                    "not built yet",
                    Some(
                        "`fits.open`, `getdata`, `getheader`, `getval`, `setval`, `writeto`, \
                         `append` and `update` read and write files; the rest is roadmap 4.2.5's",
                    ),
                )
            }
        }
    }

    /// `fits.getdata(filename, ext=0, *, checksum=False)`. The recorded arguments are the
    /// path, the HDU's number or name and `checksum`, each `None` when left out.
    pub(super) fn fits_getdata(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let names = ["filename", "ext", "checksum"];
        let Some(given) = self.fits_arguments(node, arguments, &names, 1, "fits.getdata") else {
            return self.lowerer.unknown();
        };
        self.fits_path_and_ext(&given);
        self.fits_data(node, &given, expected)
    }

    /// The image or the table that the HDU `given`, a path, an HDU number and `checksum` already
    /// typed, holds, read at `node` as the type `expected` the context needs.
    pub(super) fn fits_data(
        &mut self,
        node: NodeId,
        given: &[Option<NodeId>],
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        if let Some(frame) =
            expected.filter(|ty| matches!(ty.kind(self.db), TypeKind::DataFrame { .. }))
        {
            if let Some(checksum) = given[2] {
                return self.fits_table_checksum(checksum, "fits.getdata");
            }
            return self.fits_table(node, &given[..2], frame);
        }
        let array = match self.fits_image(node, "fits.getdata", expected) {
            Ok(array) => array,
            Err(unknown) => return unknown,
        };
        self.record_fits(node, "fits.getdata", given.to_vec());
        self.raises_fits_errors(node, array, &["OSError"], given[1])
    }

    /// The array type that `name`, the call or the subscript `node`, reads an image into: the
    /// type `expected` the context needs, or an `Array[f64, 2]` where it needs no array.
    ///
    /// # Errors
    ///
    /// The type to go on with, once an array of something no image holds is reported.
    pub(super) fn fits_image(
        &mut self,
        node: NodeId,
        name: &str,
        expected: Option<Type<'db>>,
    ) -> Result<Type<'db>, Type<'db>> {
        match expected.map(|ty| (ty, ty.kind(self.db))) {
            Some((ty, TypeKind::Array { element, .. })) if self.is_fits_element(*element) => Ok(ty),
            Some((ty, TypeKind::Array { .. })) => {
                let message = format!(
                    "`{name}` cannot read a FITS image into an `{}`",
                    self.show(ty)
                );
                Err(self.lowerer.error(
                    node,
                    &message,
                    "not a type a FITS image holds",
                    Some("a FITS image holds integers or floats, such as `Array[f32, 2]`"),
                ))
            }
            _ => {
                let element = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
                Ok(Type::new(self.db, TypeKind::Array { element, rank: 2 }))
            }
        }
    }

    /// `fits.getheader(filename, ext=0)`.
    fn fits_getheader(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let names = ["filename", "ext"];
        let Some(given) = self.fits_arguments(node, arguments, &names, 1, "fits.getheader") else {
            return self.lowerer.unknown();
        };
        self.fits_path_and_ext(&given);
        let Some(header) = self.library_class_in("fits", "Header") else {
            return self.lowerer.error(
                node,
                "`fits.Header` is missing from the standard library",
                "cannot be typed",
                Some("the compiler adds the library's files to every package (decision 0038)"),
            );
        };
        let ext = given[1];
        self.record_fits(node, "fits.getheader", given);
        self.raises_fits_errors(node, header, &["OSError"], ext)
    }

    /// `fits.getval(filename, keyword, ext=0)`: a value of a header, typed by the context
    /// `expected` as `header[keyword]` is, through the library's `_getval_float` and its kin.
    fn fits_getval(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let names = ["filename", "keyword", "ext"];
        let Some(given) = self.fits_arguments(node, arguments, &names, 2, "fits.getval") else {
            return self.lowerer.unknown();
        };
        let Some(path) = given[0] else {
            return self.lowerer.unknown();
        };
        let Some(kind) = expected.and_then(|ty| self.card_kind(ty)) else {
            self.untyped(arguments);
            return self.untyped_header_value(node);
        };
        let str = Type::new(self.db, TypeKind::Str);
        let found = self.expression(path, Some(str));
        self.expect(path, str, found, "a path is");
        let rest = Arguments {
            positional: given[1..].iter().copied().flatten().collect(),
            keywords: Vec::new(),
        };
        let ext = Arguments {
            positional: given[2].into_iter().collect(),
            keywords: Vec::new(),
        };
        let (types, _) = self.given(&ext);
        let by_name = types
            .first()
            .is_some_and(|(_, ext)| matches!(ext.ty.kind(self.db), TypeKind::Str));
        let function = format!("_getval_{kind}{}", if by_name { "_named" } else { "" });
        self.header_call(node, &function, (path, str), &rest)
    }

    /// `fits.writeto(filename, data, header=None, overwrite=False, *, checksum=False)`. The
    /// recorded arguments are the path, the array, `overwrite`, the header and `checksum`, in
    /// that order, each `None` when left out; a `header=None` written out is left out. A frame
    /// as `data` writes a binary table instead, which the `fits_table` module checks (roadmap
    /// 4.2.5.2).
    fn fits_writeto(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let names = ["filename", "data", "header", "overwrite", "checksum"];
        let Some(given) = self.fits_arguments(node, arguments, &names, 2, "fits.writeto") else {
            return self.lowerer.unknown();
        };
        let [path, data, header, overwrite, checksum] = given[..] else {
            return self.lowerer.unknown();
        };
        let header = header.filter(|&header| self.tree.kind(header) != SyntaxKind::None);
        let mut found = None;
        let written = [path, data, header, overwrite, checksum];
        for position in self.source_order(&written) {
            match (position, written[position]) {
                (0, Some(path)) => {
                    let str = Type::new(self.db, TypeKind::Str);
                    let found = self.expression(path, Some(str));
                    self.expect(path, str, found, "a path is");
                }
                (1, Some(data)) => found = Some((data, self.expression(data, None))),
                (2, Some(header)) => {
                    let found = self.expression(header, None);
                    if let Some(expected) = self.library_class_in("fits", "Header") {
                        self.expect(header, expected, found, "a header is");
                    }
                }
                (3, Some(overwrite)) => self.fits_flag(overwrite, "`overwrite` is"),
                (4, Some(checksum)) => self.fits_flag(checksum, "`checksum` is"),
                _ => {}
            }
        }
        if let Some((data, found)) = found {
            match found.kind(self.db) {
                TypeKind::Array { element, .. } if self.is_fits_element(*element) => {}
                TypeKind::DataFrame { .. } if checksum.is_some() => {
                    return self.fits_table_checksum(checksum.unwrap_or(data), "fits.writeto");
                }
                TypeKind::DataFrame { .. } => {
                    return self.fits_write_table(
                        node,
                        [path, Some(data), overwrite],
                        header,
                        found,
                    );
                }
                TypeKind::Unknown => return self.lowerer.unknown(),
                _ => {
                    let message = format!(
                        "`fits.writeto` writes an `Array` of integers or floats, found `{}`",
                        self.show(found)
                    );
                    return self.lowerer.error(
                        data,
                        &message,
                        "cannot be written as a FITS image",
                        Some("a FITS image holds integers or floats, such as `Array[f32, 2]`"),
                    );
                }
            }
        }
        self.record_fits(
            node,
            "fits.writeto",
            vec![path, data, overwrite, header, checksum],
        );
        let nothing = Type::new(self.db, TypeKind::None);
        self.raises_library_error(node, nothing, "OSError")
    }

    /// Types `flag`, an argument that must be a `bool`, `what` naming it for an error.
    pub(super) fn fits_flag(&mut self, flag: NodeId, what: &str) {
        let bool = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let found = self.expression(flag, Some(bool));
        self.expect(flag, bool, found, what);
    }

    /// The error for `checksum`, the argument `checksum` of `callee`, given for a binary table,
    /// whose checksums are not built yet.
    fn fits_table_checksum(&mut self, checksum: NodeId, callee: &str) -> Type<'db> {
        let message = format!("`{callee}` does not take `checksum` for a table yet");
        self.lowerer.error(
            checksum,
            &message,
            "not built yet",
            Some("`checksum` applies to images; a table's checksums come later"),
        )
    }

    /// `value`, which the call `node` of a `fits` function reads, in a `Raises` of `errors`, and of
    /// `KeyError` where `ext`, already typed, is the name of an HDU, which a file may not have
    /// (roadmap 4.2.5.28).
    pub(super) fn raises_fits_errors(
        &mut self,
        node: NodeId,
        value: Type<'db>,
        errors: &[&str],
        ext: Option<NodeId>,
    ) -> Type<'db> {
        let named = ext.and_then(|ext| self.typed.expression(ext));
        let mut errors = errors.to_vec();
        if named.is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Str)) {
            errors.push("KeyError");
        }
        self.raises_library_errors(node, value, &errors)
    }

    /// Types the path, the HDU's number or name and `checksum` of `getdata` or `getheader`, in the
    /// order they are written.
    pub(super) fn fits_path_and_ext(&mut self, given: &[Option<NodeId>]) {
        for position in self.source_order(given) {
            match (position, given[position]) {
                (0, Some(path)) => {
                    let str = Type::new(self.db, TypeKind::Str);
                    let found = self.expression(path, Some(str));
                    self.expect(path, str, found, "a path is");
                }
                (1, Some(ext)) => {
                    let int = TypeKind::Primitive(Primitive::Integer(Integer::I64));
                    let int = Type::new(self.db, int);
                    let found = self.expression(ext, Some(int));
                    if !matches!(found.kind(self.db), TypeKind::Str) {
                        self.expect(ext, int, found, "an HDU number is");
                    }
                }
                (2, Some(checksum)) => self.fits_flag(checksum, "`checksum` is"),
                _ => {}
            }
        }
    }

    /// The arguments of `callee`, named `names` as `AstroPy` names them, each by position or by
    /// keyword, the first `required` of them needed: each given argument in `names`'s order,
    /// `None` for one left out. `None`, with the error reported, when one is missing, given
    /// twice or unknown.
    pub(super) fn fits_arguments(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        names: &[&str],
        required: usize,
        callee: &str,
    ) -> Option<Vec<Option<NodeId>>> {
        let mut slots: Vec<Option<NodeId>> = vec![None; names.len()];
        // `checksum` or `ver`, last where it is taken, is given by keyword only, as `AstroPy`
        // takes it, or, for `ver` and for the `name` of `table_to_hdu`, as the arguments before it
        // that are not built yet require.
        let last = matches!(names.last(), Some(&("checksum" | "ver")));
        let keyword_only = usize::from(last || callee == "fits.table_to_hdu");
        let mut wrong = arguments.positional.len() > names.len() - keyword_only;
        for (slot, &argument) in slots.iter_mut().zip(&arguments.positional) {
            *slot = Some(argument);
        }
        let mut not_taken = None;
        for &(name, value) in &arguments.keywords {
            let mut written = self.tree.text(name, self.text);
            // `extname="SCI"` is the HDU that the name `"SCI"` in the place of `ext` gives.
            if written == "extname" && callee.starts_with("fits.get") {
                if !self.fits_name_given(value) {
                    self.untyped(arguments);
                    return None;
                }
                written = "ext";
            }
            if let Some(index) = names.iter().position(|&known| known == written) {
                wrong |= slots[index].replace(value).is_some();
            } else {
                if NOT_TAKEN.contains(&written) {
                    not_taken = Some((name, written.to_owned()));
                }
                wrong = true;
            }
        }
        wrong |= slots[..required].iter().any(Option::is_none);
        if !wrong {
            return Some(slots);
        }
        self.untyped(arguments);
        if let Some((name, written)) = not_taken {
            let message = format!("`{callee}` does not take `{written}` yet");
            self.lowerer.error(
                name,
                &message,
                "not built yet",
                Some(
                    "decision 0044 builds images and headers; memory maps, scaling options and \
                     `getheader`'s checksums come later",
                ),
            );
        } else {
            let quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
            let message = format!("`{callee}` takes {}", quoted.join(", "));
            let hint = if callee == "fits.writeto" {
                "for example `fits.writeto(\"image.fits\", image, header, overwrite=True)`"
                    .to_owned()
            } else if callee == "fits.append" {
                "for example `fits.append(\"image.fits\", image, header)`".to_owned()
            } else if callee.ends_with("HDU") {
                format!("for example `{callee}(data)`")
            } else {
                format!("for example `{callee}(\"image.fits\")`")
            };
            self.lowerer
                .error(node, &message, "wrong arguments", Some(&hint));
        }
        None
    }

    /// Whether `value`, given as `extname=`, is a text, or has an error of its own; reports
    /// anything else.
    fn fits_name_given(&mut self, value: NodeId) -> bool {
        let alone = Arguments {
            positional: vec![value],
            keywords: Vec::new(),
        };
        let (types, _) = self.given(&alone);
        let Some(found) = types.first().map(|(_, given)| given.ty) else {
            return true;
        };
        if matches!(found.kind(self.db), TypeKind::Str | TypeKind::Unknown) {
            return true;
        }
        let message = format!("expected `str`, found `{}`", self.show(found));
        self.lowerer.error(
            value,
            &message,
            "an HDU's name is `str`",
            Some("give a number as `ext=`"),
        );
        false
    }

    /// Whether a FITS image can hold elements of type `ty`: an integer or a float.
    pub(super) fn is_fits_element(&self, ty: Type<'db>) -> bool {
        matches!(
            ty.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_))
        )
    }

    /// Records the call `node` of the built-in `name` with `arguments`, `None` for one left
    /// out.
    pub(super) fn record_fits(&mut self, node: NodeId, name: &str, arguments: Vec<Option<NodeId>>) {
        let call = Call {
            callee: Callee::Builtin(name.to_owned()),
            type_arguments: Vec::new(),
            arguments: arguments
                .into_iter()
                .map(|argument| argument.map(Key))
                .collect(),
        };
        self.typed.calls.insert(Key(node), call);
    }
}
