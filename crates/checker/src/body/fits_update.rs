//! Changing a FITS file or an HDU (roadmap 4.2.19.5): `fits.append(filename, data, header, *,
//! checksum)`, `fits.update(filename, data, header, ext)` and `hdu.data = image`, with `AstroPy`'s
//! names and argument order.
//!
//! `data` is what `fits.ImageHDU` or `fits.BinTableHDU` takes, an `Array` of integers or floats of
//! any rank or a `DataFrame`; an HDU's `data` can be set to an `Array` alone. `fits.update` reads
//! its arguments as `AstroPy` does: what follows `data` is the header when it is a `fits.Header`,
//! and else already says which HDU to replace, by its number, its name, its name and version in a
//! tuple, or its name with the version after it. Unlike `AstroPy`, which then tries to replace the
//! primary HDU and fails, one of these must be given.

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// `fits.append(filename, data, header=None, *, checksum=False)`. The recorded arguments are
    /// those four, each `None` when left out.
    pub(super) fn fits_append(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let names = ["filename", "data", "header", "checksum"];
        let callee = "fits.append";
        let Some(mut given) = self.fits_arguments(node, arguments, &names, 2, callee) else {
            return self.lowerer.unknown();
        };
        given[2] = given[2].filter(|&header| self.tree.kind(header) != SyntaxKind::None);
        let mut found = None;
        for position in self.source_order(&given) {
            match (position, given[position]) {
                (0, Some(path)) => self.fits_path(path),
                (1, Some(data)) => found = Some((data, self.expression(data, None))),
                (2, Some(header)) => {
                    let ty = self.expression(header, None);
                    self.fits_header(header, ty);
                }
                (3, Some(checksum)) => self.fits_flag(checksum, "`checksum` is"),
                _ => {}
            }
        }
        let Some(table) = found.and_then(|data| self.fits_new_data(node, data, callee)) else {
            return self.lowerer.unknown();
        };
        self.record_fits(node, callee, given);
        let nothing = Type::new(self.db, TypeKind::None);
        self.fits_change_errors(node, nothing, table, &["OSError", "VerifyError"])
    }

    /// `fits.update(filename, data, header=None, ext, ver)`. The recorded arguments are those
    /// five, each `None` when left out; `ext` is always there.
    pub(super) fn fits_update(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let callee = "fits.update";
        let names = ["filename", "data", "header", "ext", "ver"];
        let mut given: [Option<NodeId>; 5] = [None; 5];
        let mut wrong = arguments.positional.len() > 5;
        for &(name, value) in &arguments.keywords {
            let written = self.tree.text(name, self.text);
            match names[..4].iter().position(|&known| known == written) {
                Some(index) => wrong |= given[index].replace(value).is_some(),
                None => wrong = true,
            }
        }
        let mut next = 0;
        let mut types: [Option<Type<'db>>; 5] = [None; 5];
        let keywords = arguments.keywords.iter().map(|&(_, value)| value);
        let written: Vec<Option<NodeId>> = arguments
            .positional
            .iter()
            .copied()
            .chain(keywords)
            .map(Some)
            .collect();
        for position in self.source_order(&written) {
            let Some(argument) = written[position] else {
                continue;
            };
            let ty = if self.tree.kind(argument) == SyntaxKind::None {
                None
            } else {
                Some(self.expression(argument, None))
            };
            if position < arguments.positional.len() {
                // The third is a header or, as `AstroPy` reads it, already the HDU.
                if next == 2 && ty.is_some_and(|ty| !self.is_header(ty)) {
                    next = 3;
                }
                let Some(slot) = given.get_mut(next) else {
                    wrong = true;
                    continue;
                };
                wrong |= slot.replace(argument).is_some();
                types[next] = ty;
                next += 1;
            } else if let Some(slot) = given.iter().position(|&slot| slot == Some(argument)) {
                types[slot] = ty;
            }
        }
        if types[2].is_none() {
            given[2] = None;
        }
        let found = given[1].zip(types[1]);
        if wrong || given[0].is_none() || found.is_none() || types[3].is_none() {
            return self.lowerer.error(
                node,
                "`fits.update` takes `filename`, `data`, `header` and `ext`, the HDU to replace",
                "wrong arguments",
                Some("for example `fits.update(\"image.fits\", image, header, \"SCI\")`"),
            );
        }
        let str = Type::new(self.db, TypeKind::Str);
        if let (Some(path), Some(ty)) = (given[0], types[0]) {
            self.expect(path, str, ty, "a path is");
        }
        if let (Some(header), Some(ty)) = (given[2], types[2]) {
            self.fits_header(header, ty);
        }
        let Some(by_name) = self.fits_which(given, types) else {
            return self.lowerer.unknown();
        };
        let Some(table) = found.and_then(|data| self.fits_new_data(node, data, callee)) else {
            return self.lowerer.unknown();
        };
        self.record_fits(node, callee, given.to_vec());
        let missing = if by_name { "KeyError" } else { "IndexError" };
        let nothing = Type::new(self.db, TypeKind::None);
        self.fits_change_errors(node, nothing, table, &["OSError", missing, "VerifyError"])
    }

    /// Checks the HDU that `fits.update` is given, its fourth argument and the version after it:
    /// whether it is named rather than numbered. `None` after a report.
    fn fits_which(
        &mut self,
        given: [Option<NodeId>; 5],
        types: [Option<Type<'db>>; 5],
    ) -> Option<bool> {
        let (ext, ty) = (given[3]?, types[3]?);
        let int = TypeKind::Primitive(Primitive::Integer(Integer::I64));
        let named = match ty.kind(self.db) {
            TypeKind::Str => true,
            TypeKind::Tuple(parts) => match parts[..] {
                [name, version] => {
                    name.kind(self.db) == &TypeKind::Str && version.kind(self.db) == &int
                }
                _ => false,
            },
            _ => false,
        };
        if !named && ty.kind(self.db) != &int {
            if !matches!(ty.kind(self.db), TypeKind::Unknown) {
                let message = format!(
                    "an HDU is told by an `int`, a `str` or a name and version, found `{}`",
                    self.show(ty)
                );
                let hint = "for example `1`, `\"SCI\"` or `(\"SCI\", 2)`";
                self.lowerer
                    .error(ext, &message, "names no HDU", Some(hint));
            }
            return None;
        }
        if let (Some(version), Some(found)) = (given[4], types[4]) {
            if ty.kind(self.db) != &TypeKind::Str {
                let hint = "write `\"SCI\", 2`, a name and then its version";
                self.lowerer.error(
                    version,
                    "a version follows an HDU's name",
                    "no name before it",
                    Some(hint),
                );
                return None;
            }
            self.expect(
                version,
                Type::new(self.db, int),
                found,
                "an HDU's version is",
            );
        }
        Some(named)
    }

    /// `hdu.data = value`, the attribute `target` of an `HDU`, whose recorded call takes the HDU
    /// and the array; whether `target` is one.
    pub(super) fn hdu_data_store(&mut self, target: NodeId, value: NodeId) -> bool {
        if self.tree.kind(target) != SyntaxKind::Attribute {
            return false;
        }
        let (Some(hdu), Some(name)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Attribute),
        ) else {
            return false;
        };
        if self.tree.text(name, self.text) != "data"
            || !self.place_type(hdu).is_some_and(|ty| self.is_hdu(ty))
        {
            return false;
        }
        self.change(hdu);
        self.written_through(target);
        self.expression(hdu, None);
        let found = self.expression(value, None);
        if matches!(found.kind(self.db), TypeKind::DataFrame { .. }) {
            self.lowerer.error(
                value,
                "an HDU's `data` cannot be set to a `DataFrame` yet",
                "not built yet",
                Some(
                    "put a new HDU in its place, `hdul[1] = fits.BinTableHDU(stars, \
                     hdul[1].header)`",
                ),
            );
            return true;
        }
        if self.is_fits_image(value, found, "an HDU's `data`") {
            self.record_fits(target, "fits.set_data", vec![Some(hdu), Some(value)]);
            let nothing = Type::new(self.db, TypeKind::None);
            let ty = self.raises_library_error(target, nothing, "ValueError");
            self.fallible_at(target, ty, "setting an HDU's `data` can fail with");
        }
        true
    }

    /// Checks `data`, an expression and its type, as what `callee`, the call `node`, writes as an
    /// HDU: whether it is a table. `None` after a report.
    fn fits_new_data(
        &mut self,
        node: NodeId,
        (data, found): (NodeId, Type<'db>),
        callee: &str,
    ) -> Option<bool> {
        if matches!(found.kind(self.db), TypeKind::DataFrame { .. }) {
            return self
                .fits_columns_written(node, callee, found)
                .then_some(true);
        }
        self.is_fits_image(data, found, &format!("`{callee}`"))
            .then_some(false)
    }

    /// Whether `data`, of the type `found`, is an array that a FITS image holds, which `callee`
    /// takes; reports what is not.
    pub(super) fn is_fits_image(&mut self, data: NodeId, found: Type<'db>, callee: &str) -> bool {
        match found.kind(self.db) {
            TypeKind::Array { element, .. } if self.is_fits_element(*element) => true,
            TypeKind::Unknown => false,
            _ => {
                let message = format!(
                    "{callee} takes an `Array` of integers or floats, found `{}`",
                    self.show(found)
                );
                self.lowerer.error(
                    data,
                    &message,
                    "cannot be a FITS image",
                    Some("a FITS image holds integers or floats, such as `Array[f32, 2]`"),
                );
                false
            }
        }
    }

    /// Types `path`, a file's name.
    fn fits_path(&mut self, path: NodeId) {
        let str = Type::new(self.db, TypeKind::Str);
        let found = self.expression(path, Some(str));
        self.expect(path, str, found, "a path is");
    }

    /// Checks that `header`, of the type `found`, is a `fits.Header`.
    fn fits_header(&mut self, header: NodeId, found: Type<'db>) {
        if let Some(expected) = self.library_class_in("fits", "Header") {
            self.expect(header, expected, found, "a header is");
        }
    }

    /// `value` in a `Raises` of the errors `names`, and of `ValueError`, for text that is not
    /// ASCII, when the call `node` writes a `table`.
    pub(super) fn fits_change_errors(
        &mut self,
        node: NodeId,
        value: Type<'db>,
        table: bool,
        names: &[&str],
    ) -> Type<'db> {
        let mut errors = Vec::with_capacity(names.len() + 1);
        for &name in names.iter().chain(table.then_some(&"ValueError")) {
            let class = if name == "VerifyError" {
                self.library_class_in("fits_card_class", name)
            } else {
                self.library_class(name)
            };
            let Some(class) = class else {
                return self.raises_library_error(node, value, name);
            };
            errors.push(class);
        }
        Type::new(self.db, TypeKind::Fallible { value, errors })
    }
}
