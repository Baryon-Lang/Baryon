//! `hdu.write(data)` of a `fits.StreamingHDU` (roadmap 4.2.5.15), the next piece of an image that
//! a program writes to a FITS file bit by bit, with `AstroPy`'s name.
//!
//! `data` is an `Array` of integers or floats of any rank, which no signature of a library can say,
//! so the compiler makes an image HDU of it, as for `hdu.data = image`, and the library,
//! `<std>/fits_stream.byn`, adds its numbers to the file.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `value.write(data)`, the call `node` of the method `method`, when `value`, of
    /// the type `base`, is a `StreamingHDU`: a `bool`, or the errors of writing. `None` for any
    /// other receiver or method.
    pub(super) fn stream_method(
        &mut self,
        node: NodeId,
        (value, base): (NodeId, Type<'db>),
        method: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if method != "write" || self.library_class_in("fits_stream", "StreamingHDU") != Some(base) {
            return None;
        }
        let callee = "hdu.write";
        let Some(given) = self.fits_arguments(node, arguments, &["data"], 1, callee) else {
            return Some(self.lowerer.unknown());
        };
        let &[Some(data)] = given.as_slice() else {
            return Some(self.lowerer.unknown());
        };
        let found = self.expression(data, None);
        if !self.is_fits_image(data, found, "`hdu.write`") {
            return Some(self.lowerer.unknown());
        }
        self.change(value);
        self.record_fits(node, "fits.stream", vec![Some(value), Some(data)]);
        let whole = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        Some(self.fits_change_errors(node, whole, true, &["OSError"]))
    }
}
