//! `hdu.section[1000:1100, ::4]`, a part of a FITS image read without the rest (roadmap
//! 4.2.19.13): the subscript of the library's `fits.Section`, typed by the context as `hdu.data`
//! is.

use super::Body;
use syntax::{NodeId, Role};
use types::{Call, Callee, Key, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `value[index]`, the subscript `node` of a `value` of type `base` that the `fits`
    /// module reads: a header's value, or a part of an image. `None` for any other `base`.
    pub(super) fn fits_item(
        &mut self,
        node: NodeId,
        (value, base): (NodeId, Type<'db>),
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        if self.is_header(base) {
            return Some(self.header_item(node, value, base, expected));
        }
        (self.library_class_in("fits_section", "Section") == Some(base))
            .then(|| self.section_item(node, value, expected))
    }

    /// `section[1000:1100, ::4]`, the subscript `node` of the `Section` `value`: the pixels it
    /// picks, as an array of the type `expected` the context needs. The library checks the array's
    /// rank against the axes the subscript keeps when the program runs.
    fn section_item(
        &mut self,
        node: NodeId,
        value: NodeId,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let Some(index) = self.tree.child(node, Role::Index) else {
            return self.lowerer.unknown();
        };
        let help = "for example `hdu.section[1000:1100, ::4]` or `hdu.section[0, ...]`";
        let Some(items) = self.subscript_items(index, ("a section of an image", true), help) else {
            return self.lowerer.unknown();
        };
        let array = match self.fits_image(node, "section", expected) {
            Ok(array) => array,
            Err(unknown) => return unknown,
        };
        let call = Call {
            callee: Callee::Builtin("fits.section".to_owned()),
            type_arguments: Vec::new(),
            arguments: std::iter::once(value)
                .chain(items)
                .map(|node| Some(Key(node)))
                .collect(),
        };
        self.typed.calls.insert(Key(node), call);
        let ty = self.raises_library_errors(node, array, &["OSError", "IndexError"]);
        self.fallible_at(node, ty, "reading a section can fail with");
        match ty.kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => ty,
        }
    }
}
