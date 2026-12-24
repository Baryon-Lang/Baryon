//! `fits.getdata(path, ext, header=True)`, an image and the header of the same HDU (roadmap
//! 4.2.5.10).

use crate::builder::Builder;
use mir::{Argument, Operand, Place, Rvalue};
use syntax::NodeId;
use types::{Type, TypeKind};

impl Builder<'_> {
    /// `fits.getdata(path, ext, header=True, checksum=checksum)` into `place`, a tuple: the image,
    /// then the header of the HDU it was read from, which is `AstroPy`'s choice when `ext` is left
    /// out. The path and `ext` are evaluated once. An image whose header cannot be read is
    /// dropped on the way out.
    ///
    /// Cost at run time: what `fits.getdata` and `fits.getheader` cost, and no copy of either.
    pub(crate) fn fits_getdata_header(
        &mut self,
        place: Place,
        path: NodeId,
        given: (Option<NodeId>, Option<NodeId>),
        node: NodeId,
    ) {
        let ty = match self.ty(node).kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => self.ty(node),
        };
        let TypeKind::Tuple(parts) = ty.kind(self.db) else {
            return self.unsupported(node, "`fits.getdata` with `header=True` of this type");
        };
        let &[image, header]: &[Type<'_>] = parts.as_slice() else {
            return self.unsupported(node, "`fits.getdata` with `header=True` of this type");
        };
        let data = self.temporary(image, node);
        let Some((path, ext)) = self.fits_getdata(Place::from(data), path, given, node) else {
            return;
        };
        // The image is a temporary of a scope of its own while the header may fail, and the tuple's
        // after it. The path and the decoded pixels stay the statement's, to be dropped at its end.
        self.enter();
        self.drop_later(data);
        let cards = Place::from(self.temporary(header, node));
        let given = vec![Argument::Borrow(path), Argument::Owned(Operand::Copy(ext))];
        self.fits_getheader(cards.clone(), given, header, node);
        self.forget();
        let built = vec![Operand::Move(Place::from(data)), Operand::Move(cards)];
        self.assign(place, Rvalue::Aggregate(ty, built), node);
    }
}
