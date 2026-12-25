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
//!
//! `fits.writeto(filename, frame, overwrite=False)` writes a frame as a binary table (roadmap
//! 4.2.5.2), every column of the types the reader reads. It can fail with `OSError`, when the
//! file exists and `overwrite` is false or cannot be written, and with `ValueError`, when a text
//! is not ASCII, as the FITS standard requires.

use super::Body;
use super::frame_csv::{PLAIN_READ, PLAIN_WRITTEN};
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
            if !self.is_plain_element(column.element) {
                let message = format!(
                    "`fits.getdata` cannot read the column `{}` of type `{}` from a table",
                    column.name,
                    self.show(column.element)
                );
                return self.lowerer.error(
                    node,
                    &message,
                    "not built yet",
                    Some(self.plain_columns_hint(column.element, PLAIN_READ)),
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

    /// The call `node` of `fits.writeto` whose `data` is the frame of type `frame`, its path,
    /// the frame and `overwrite` already typed and given in that order: nothing, in a `Raises` of
    /// `OSError` and `ValueError`, after checking that no header is given and every column is of
    /// a type the writer has, the same as the reader's.
    pub(super) fn fits_write_table(
        &mut self,
        node: NodeId,
        given: [Option<NodeId>; 3],
        header: Option<NodeId>,
        frame: Type<'db>,
    ) -> Type<'db> {
        if let Some(header) = header {
            return self.lowerer.error(
                header,
                "`fits.writeto` of a table does not take a `header` yet",
                "not built yet",
                Some("the table's header is made from the frame's columns"),
            );
        }
        if !self.fits_columns_written(node, "fits.writeto", frame) {
            return self.lowerer.unknown();
        }
        let call = Call {
            callee: Callee::Builtin("fits.write_table".to_owned()),
            type_arguments: Vec::new(),
            arguments: given.iter().map(|argument| argument.map(Key)).collect(),
        };
        self.typed.calls.insert(Key(node), call);
        let nothing = Type::new(self.db, TypeKind::None);
        self.raises_library_errors(node, nothing, &["OSError", "ValueError"])
    }
    /// Whether a FITS table can hold every column of the frame type `frame`, which `callee`, the
    /// call `node`, writes; reports the first one it cannot.
    pub(super) fn fits_columns_written(
        &mut self,
        node: NodeId,
        callee: &str,
        frame: Type<'db>,
    ) -> bool {
        let TypeKind::DataFrame { columns, .. } = frame.kind(self.db) else {
            return false;
        };
        for column in columns {
            if !self.is_plain_element(column.element) {
                let message = format!(
                    "`{callee}` cannot write the column `{}` of type `{}` to a table",
                    column.name,
                    self.show(column.element)
                );
                self.lowerer.error(
                    node,
                    &message,
                    "not built yet",
                    Some(self.plain_columns_hint(column.element, PLAIN_WRITTEN)),
                );
                return false;
            }
        }
        true
    }
}
