//! Random groups (roadmap 4.2.5.14): `fits.GroupData(input, bitpix, pardata, parnames)`, with
//! `AstroPy`'s names and argument order, and the `data` of a `GroupData` and of a `Group`.
//!
//! `input` is an `Array` of any rank above 1 of integers or floats, whose first axis counts the
//! groups, which no signature of a library can say, so the compiler makes an image HDU of it and
//! the library, `<std>/fits_groups.byn`, the rest. `groups.data` reads that image back as the
//! type its line needs, as `hdu.data` does, and `hdu.data` where a `GroupData` is needed calls
//! the library's `groups_read`.

use super::Body;
use super::calls::Arguments;
use database::File;
use syntax::{NodeId, SyntaxKind};
use types::{Float, Integer, Primitive, Type, TypeKind};

/// The library file that holds `GroupData` and `Group`.
const FILE: &str = "fits_groups";

impl<'db> Body<'db> {
    /// Whether the class `name` of `file` is the library's `fits.GroupData`, called from another
    /// file: its own builds the struct.
    pub(super) fn is_group_data_class(&self, file: File, name: NodeId) -> bool {
        if file == self.lowerer.file {
            return false;
        }
        self.library_class_in(FILE, "GroupData").is_some_and(
            |class| matches!(class.kind(self.db), TypeKind::Struct(own) if (own.file, own.name) == (file, name)),
        )
    }

    /// Whether `ty` is an `HDU`, a `GroupData` or a `Group`, whose `data` is read on each use.
    pub(super) fn has_data(&self, ty: Type<'db>) -> bool {
        self.is_hdu(ty) || self.holds_groups(ty, true)
    }

    /// Whether `ty` is a `fits.GroupData`, or, with `one`, a `fits.Group` too: what has images
    /// that `data` reads.
    fn holds_groups(&self, ty: Type<'db>, one: bool) -> bool {
        self.library_class_in(FILE, "GroupData") == Some(ty)
            || (one && self.library_class_in(FILE, "Group") == Some(ty))
    }

    /// `value.data`, the attribute `node`, of the type `base`, when it is one of random groups: the
    /// images of a `GroupData` or a `Group`, or the groups of an `HDU` where the context
    /// `expected` needs a `GroupData`. `None` for any other.
    pub(super) fn groups_data(
        &mut self,
        node: NodeId,
        (value, base): (NodeId, Type<'db>),
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        if self.holds_groups(base, true) {
            return Some(self.hdu_data(node, value, expected));
        }
        if !self.is_hdu(base) || !expected.is_some_and(|ty| self.holds_groups(ty, false)) {
            return None;
        }
        let nothing = Arguments {
            positional: Vec::new(),
            keywords: Vec::new(),
        };
        let ty = self.library_method(node, (FILE, "HDU", "groups_read"), (value, base), &nothing);
        Some(self.data_read(node, ty))
    }

    /// `fits.GroupData(input, bitpix=None, pardata=None, parnames=[])`, the call `node`. The
    /// recorded arguments are those four, each `None` when left out or written `None`.
    pub(super) fn group_data_made(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let callee = "fits.GroupData";
        let names = ["input", "bitpix", "pardata", "parnames"];
        let Some(mut given) = self.fits_arguments(node, arguments, &names, 1, callee) else {
            return self.lowerer.unknown();
        };
        for argument in &mut given {
            *argument = argument.filter(|&argument| self.tree.kind(argument) != SyntaxKind::None);
        }
        let primitive = |primitive| Type::new(self.db, TypeKind::Primitive(primitive));
        let int = primitive(Primitive::Integer(Integer::I64));
        let float = primitive(Primitive::Float(Float::F64));
        let list = |element| Type::new(self.db, TypeKind::List(element));
        let column = Type::new(
            self.db,
            TypeKind::Array {
                element: float,
                rank: 1,
            },
        );
        let columns = list(column);
        let texts = list(Type::new(self.db, TypeKind::Str));
        let wanted = [
            None,
            Some((int, "`bitpix` is")),
            Some((columns, "`pardata`, an array for each parameter, is")),
            Some((texts, "`parnames` is")),
        ];
        let mut image = true;
        for position in self.source_order(&given) {
            let Some(argument) = given[position] else {
                continue;
            };
            if let Some((ty, role)) = wanted[position] {
                let found = self.expression(argument, Some(ty));
                self.expect(argument, ty, found, role);
                continue;
            }
            let found = self.expression(argument, None);
            image = match found.kind(self.db) {
                TypeKind::Array { element, rank } => *rank > 1 && self.is_fits_element(*element),
                TypeKind::Unknown => return self.lowerer.unknown(),
                _ => false,
            };
            if !image {
                let message = format!("`{callee}` cannot hold `{}`", self.show(found));
                let hint = "an array of integers or floats with two axes or more: the first counts \
                            the groups, the rest are those of the image each group holds";
                self.lowerer
                    .error(argument, &message, "not the groups' images", Some(hint));
            }
        }
        let Some(groups) = self.library_class_in(FILE, "GroupData").filter(|_| image) else {
            return self.lowerer.unknown();
        };
        self.record_fits(node, callee, given);
        self.raises_library_error(node, groups, "ValueError")
    }
}
