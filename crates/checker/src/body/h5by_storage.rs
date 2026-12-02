//! The storage keywords of `create_dataset` in `h5by` (decision 0052, roadmap 3.14.6.2):
//! `chunks=`, `compression=` and `compression_opts=`, which lowering reads as written, so each
//! must be a literal.

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};

impl Body<'_> {
    /// Checks `chunks=`, which lowering reads as written: `True` for h5py's guess, a length,
    /// or a tuple of lengths, each an integer literal.
    pub(super) fn chunks(&mut self, chunks: NodeId) {
        let literal = |node: NodeId| self.tree.kind(node) == SyntaxKind::Integer;
        let fits = match self.tree.kind(chunks) {
            SyntaxKind::True | SyntaxKind::Integer => true,
            SyntaxKind::Tuple => self.tree.children_with(chunks, Role::Item).all(literal),
            _ => false,
        };
        self.expression(chunks, None);
        if !fits {
            self.lowerer.error(
                chunks,
                "`chunks=` is written as `True` or as lengths",
                "not lengths written out",
                Some("for example `chunks=(100, 10)` or `chunks=True` for h5py's guess"),
            );
        }
    }

    /// Checks `compression=` and `compression_opts=`, which lowering reads as written:
    /// `compression="gzip"` with a level from 0 to 9 in `compression_opts=`, 4 when it is left
    /// out as in h5py, or the level alone, `compression=6`. Each is a literal.
    pub(super) fn compression(&mut self, compression: Option<NodeId>, level: Option<NodeId>) {
        for node in [compression, level].into_iter().flatten() {
            self.expression(node, None);
        }
        let gzip = compression.is_some_and(|node| {
            self.tree.kind(node) == SyntaxKind::StringLiteral
                && self.tree.text(node, self.text).trim_matches(['"', '\'']) == "gzip"
        });
        let number = compression.is_some_and(|node| self.level(node));
        if let Some(compression) = compression
            && !gzip
            && !number
        {
            self.lowerer.error(
                compression,
                "an HDF5 dataset is compressed with `\"gzip\"` or a gzip level, so far",
                "not gzip",
                Some("for example `compression=\"gzip\"`; LZF and szip are not offered"),
            );
        }
        let Some(level) = level else {
            return;
        };
        if !gzip {
            self.lowerer.error(
                level,
                "`compression_opts=` gives the level of `compression=\"gzip\"`",
                "no gzip to give it to",
                Some("write `compression=\"gzip\", compression_opts=6`"),
            );
        } else if !self.level(level) {
            self.lowerer.error(
                level,
                "a gzip level is an integer literal from 0 to 9",
                "not a level",
                Some("for example `compression_opts=6`; 9 compresses most and slowest"),
            );
        }
    }

    /// Whether `node` is an integer literal from 0 to 9, a gzip level.
    fn level(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Integer
            && self
                .tree
                .text(node, self.text)
                .parse::<u8>()
                .is_ok_and(|level| level <= 9)
    }
}
