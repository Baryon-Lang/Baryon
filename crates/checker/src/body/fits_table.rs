//! `fits.getdata(filename, ext)` where the context needs a `DataFrame` (decision 0079, roadmap
//! 4.2.5.1): a FITS binary table read into a frame.
//!
//! A binary table carries its own columns, but a compiled program must know a frame's columns
//! before it runs, so, as with `DataFrame.read_parquet`, the frame's type comes from the
//! context: `stars: DataFrame[Star] = fits.getdata("hip.fits", 1)`. Each field is read from
//! the table's column of its name, and the field's type says what that column may hold. The
//! call can fail with `OSError`, when the file cannot be read or is not FITS, and with
//! `ValueError`, when the HDU is not a binary table, lacks a column, or holds something a
//! column's type does not read.

use super::Body;
use syntax::NodeId;
use types::{Call, Callee, Key, Type, TypeKind};

impl<'db> Body<'db> {
    /// The call `node` of `fits.getdata` whose context needs the frame type `frame`, its path
    /// and HDU number `given` already typed: the frame, in a `Raises` of `OSError` and
    /// `ValueError`, after checking that every column of `frame` is one the reader has, a
    /// number that is not complex, a `bool` or a `str`, or one of them or `None`.
    pub(super) fn fits_table(
        &mut self,
        node: NodeId,
        given: &[Option<NodeId>],
        frame: Type<'db>,
    ) -> Type<'db> {
        let TypeKind::DataFrame { columns, .. } = frame.kind(self.db) else {
            return self.lowerer.unknown();
        };
        for column in columns {
            if !self.is_csv_element(column.element) {
                let message = format!(
                    "`fits.getdata` cannot read the column `{}` of type `{}` from a table",
                    column.name,
                    self.show(column.element)
                );
                return self.lowerer.error(
                    node,
                    &message,
                    "not built yet",
                    Some(
                        "a column of floats, of whole numbers, of `bool` or of `str` is read, \
                         and one of those that may be `None`",
                    ),
                );
            }
        }
        let call = Call {
            callee: Callee::Builtin("fits.table".to_owned()),
            type_arguments: Vec::new(),
            arguments: given.iter().map(|argument| argument.map(Key)).collect(),
        };
        self.typed.calls.insert(Key(node), call);
        self.raises_library_errors(node, frame, &["OSError", "ValueError"])
    }
}
