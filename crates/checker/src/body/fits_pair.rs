//! `fits.getdata(filename, ext, header=True)`, an image and the header of the same HDU as a tuple,
//! as `AstroPy` gives them (roadmap 4.2.5.10).

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// The call `node` of `fits.getdata` whose argument `header` is `written`: the pair of the image
    /// and its header for `True`, the image alone for `False`. It is written out, as `keepdims`
    /// is, since it decides the type of the result. `expected` is the type the context needs: the
    /// first part of a tuple is the image's.
    pub(super) fn fits_pair(
        &mut self,
        node: NodeId,
        written: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let rest = Arguments {
            positional: arguments.positional.clone(),
            keywords: arguments
                .keywords
                .iter()
                .copied()
                .filter(|&(_, value)| value != written)
                .collect(),
        };
        match self.tree.kind(written) {
            SyntaxKind::False => return self.fits_getdata(node, &rest, expected),
            SyntaxKind::True => {}
            _ => {
                self.untyped(arguments);
                return self.lowerer.error(
                    written,
                    "`header` of `fits.getdata` must be written `True` or `False`",
                    "not `True` or `False`",
                    Some("it decides the type of the result, which the compiler must know"),
                );
            }
        }
        let names = ["filename", "ext", "checksum"];
        let Some(given) = self.fits_arguments(node, &rest, &names, 1, "fits.getdata") else {
            return self.lowerer.unknown();
        };
        self.fits_path_and_ext(&given);
        let first = expected.and_then(|ty| match ty.kind(self.db) {
            TypeKind::Tuple(parts) => parts.first().copied(),
            _ => None,
        });
        if first.is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::DataFrame { .. })) {
            return self.lowerer.error(
                node,
                "`fits.getdata` with `header=True` does not read a table yet",
                "not built yet",
                Some("read the two apart: `fits.getdata(path, 1)`, then `fits.getheader(path, 1)`"),
            );
        }
        let image = match self.fits_image(node, "fits.getdata", first) {
            Ok(image) => image,
            Err(unknown) => return unknown,
        };
        let Some(header) = self.library_class_in("fits", "Header") else {
            return self.lowerer.unknown();
        };
        let ext = given[1];
        self.record_fits(node, "fits.getdata_header", given);
        let pair = Type::new(self.db, TypeKind::Tuple(vec![image, header]));
        self.raises_fits_errors(node, pair, &["OSError"], ext)
    }
}
