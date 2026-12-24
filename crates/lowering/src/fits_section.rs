//! `hdu.section[1000:1100, ::4]` (roadmap 4.2.19.13): `<std>/fits_section.byn`'s `section_held`
//! gives a FITS file in memory of the pixels picked, and [`ArrayFile::FitsData`] reads it, as it
//! reads the `data` of an HDU the program made.

use crate::builder::Builder;
use mir::{Argument, ArrayFile, Builtin, Callee, Constant, Operand, Place, Projection};
use syntax::NodeId;
use types::{Type, TypeKind};

impl Builder<'_> {
    /// The pixels that `items`, the positions of the subscript `node`, pick of the `Section`
    /// `section`, into `place`. The first call raises what the subscript does; the second, which
    /// reads memory the first laid out, the `OSError` of pixels the array's type cannot hold.
    pub(crate) fn fits_section(
        &mut self,
        place: Place,
        section: NodeId,
        items: &[Option<NodeId>],
        node: NodeId,
    ) {
        let Some(held) = self.library_item("fits_section", "section_held") else {
            return self.unsupported(node, "a section of a FITS image without the library");
        };
        let &TypeKind::Array { rank, .. } = self.ty(node).kind(self.db) else {
            return self.unsupported(node, "a section of a FITS image into no array");
        };
        let int = self.int_type();
        let section = self.borrow(section);
        let words = self
            .subscript_words(items)
            .into_iter()
            .filter_map(|word| match word {
                Argument::Owned(word) => Some(word),
                _ => None,
            })
            .collect();
        let words = Place::from(self.table_list(int, words, node));
        let rank = Operand::Constant(Constant::integer(int, i128::from(rank)));
        let Some(cut) = self.library_class("fits_section", "Cut") else {
            return self.unsupported(node, "a section of a FITS image without the library");
        };
        let image = self.temporary(cut, node);
        self.drop_later(image);
        let image = Place::from(image);
        let callee = Callee::Function {
            item: held,
            type_arguments: Vec::new(),
        };
        let given = vec![
            Argument::Borrow(section),
            Argument::Owned(rank),
            Argument::Borrow(words),
        ];
        self.raising_callee(callee, given, image.clone(), node);
        // An empty path says that the image, or its header, is in memory.
        let text = Type::new(self.db, TypeKind::Str);
        let empty = self.table_text_constant("");
        let path = Place::from(self.held(text, empty, node));
        let given = vec![
            Argument::Borrow(path),
            Argument::Owned(Operand::Copy(image.clone().project(Projection::Field(1)))),
            Argument::Borrow(image.project(Projection::Field(0))),
        ];
        let errors: Vec<_> = self.typed.errors(node).iter().take(1).copied().collect();
        let read = Callee::Builtin(Builtin::ArrayFile(ArrayFile::FitsData));
        self.call_raising(read, given, place, &errors, node);
    }
}
