//! The numbers of a CSV file that `DataFrame.read_csv` is told are written with
//! `thousands=` between their digits or `decimal=` for their point (roadmap 1.14.42).
//!
//! The library's `csv_plain_numbers`, in `<std>/frame_csv_marks.byn`, writes one column's cells
//! as the readers of `<std>/frame_csv.byn` expect them, and the column's reader is then given
//! those in place of the file's. Without either keyword the reader gets the file's own bytes and
//! no call is made, so a plain file is read by the same code as before.

use crate::builder::Builder;
use mir::{Argument, Constant, Local, Operand, Place, Projection};
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The bytes and the bounds that the reader of a column of `element`s takes, and where the
    /// column stands in them: those of the whole file, `cells` and `at`, or, for a column of
    /// numbers whose marks `thousands=` or `decimal=` of the call `node` gives, the plain
    /// numbers the library's `csv_plain_numbers` writes, a file of one column (roadmap 1.14.42).
    /// `None` after reporting that the library is missing.
    pub(crate) fn csv_numbers(
        &mut self,
        cells: Local,
        at: (Place, Place),
        (label, element): (Place, Type<'db>),
        node: NodeId,
    ) -> Option<[Place; 4]> {
        let parts =
            |cells: Local| [0, 1].map(|part| Place::from(cells).project(Projection::Field(part)));
        let [data, bounds] = parts(cells);
        let marked = |name| self.keyword_of(node, name).is_some();
        // A whole number has no decimal mark, so `decimal=` changes nothing in its column.
        let rewritten = match element.kind(self.db) {
            TypeKind::Primitive(Primitive::Float(_)) => marked("thousands") || marked("decimal"),
            TypeKind::Primitive(Primitive::Integer(_)) => marked("thousands"),
            _ => false,
        };
        if !rewritten {
            return Some([data, bounds, at.0, at.1]);
        }
        let thousands = self.csv_character(node, "thousands", "");
        let decimal = self.csv_character(node, "decimal", ".");
        let kind = self.csv_text(&element.display(self.db).to_string(), node);
        let given = [data, bounds, at.0, at.1, thousands, decimal, label, kind];
        let given = given.into_iter().map(Argument::Borrow).collect();
        let found = vec![self.bitmap_type(), self.csv_bounds_type()];
        let plain = self.temporary(Type::new(self.db, TypeKind::Tuple(found)), node);
        if !self.csv_call("csv_plain_numbers", given, Place::from(plain), node) {
            return None;
        }
        self.drop_later(plain);
        let [data, bounds] = parts(plain);
        let int = self.int_type();
        let [first, one] = [0, 1].map(|value| {
            let value = Operand::Constant(Constant::integer(int, value));
            Place::from(self.held(int, value, node))
        });
        Some([data, bounds, first, one])
    }
}
