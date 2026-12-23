//! `{value!r}` and `{value=}` in an f-string, and in the message of an `assert` (roadmap
//! 1.7.45).
//!
//! `!r` writes a value as Python's `repr` does. For the types the checker allows it on, that
//! is how `print` writes the value, but for a `str`, which gets quotes and escapes. `{value=}`
//! writes the source up to and with the `=`, then the value as `!r` does, or as its format
//! specification says when it has one.

use crate::builder::Builder;
use mir::{Piece, Place, Rvalue};
use syntax::{Flags, NodeId, Role};
use types::{FormatSpec, Type, TypeKind};

impl Builder<'_> {
    /// Appends the pieces of `value`, inside the interpolation `item` with the specification
    /// `spec`, to `pieces`, as the interpolation's `=` and conversion say.
    pub(crate) fn converted_pieces(
        &mut self,
        pieces: &mut Vec<Piece>,
        item: NodeId,
        value: NodeId,
        spec: FormatSpec,
    ) {
        let flags = self.tree.node(item).flags();
        let named = flags.contains(Flags::DEBUG);
        if named {
            pieces.push(Piece::Text(self.named_source(item, value)));
        }
        let plain =
            flags.contains(Flags::CONVERT_STR) || self.tree.child(item, Role::Format).is_some();
        if flags.contains(Flags::CONVERT_REPR) || (named && !plain) {
            self.repr_pieces(pieces, value, spec);
        } else {
            self.shown_pieces(pieces, value, spec);
        }
    }

    /// Appends the pieces that write `value` as Python's `repr` does, formatted as text by
    /// `spec`, to `pieces`.
    ///
    /// Cost: one new `str` for a `str`, and for a value with a specification.
    fn repr_pieces(&mut self, pieces: &mut Vec<Piece>, value: NodeId, spec: FormatSpec) {
        let ty = self.ty(value);
        let place = self.borrow(value);
        let Some((mut shown, made)) = self.item_text(place, ty, value) else {
            return;
        };
        if let Some(made) = made {
            self.drop_later(made);
        } else if spec != FormatSpec::default() {
            let text = self.temporary(Type::new(self.db, TypeKind::Str), value);
            let written = vec![Piece::Value(shown, FormatSpec::default())];
            self.assign(Place::from(text), Rvalue::Format(written), value);
            self.drop_later(text);
            shown = Place::from(text);
        }
        pieces.push(Piece::Value(shown, spec));
    }

    /// The source of `{value=}`, the interpolation `item`, from after its `{` to the end of its
    /// `=` and the spaces after it, as Python writes it: `x + 1 = `.
    fn named_source(&self, item: NodeId, value: NodeId) -> String {
        let inside = self.text_of(item).strip_prefix('{').unwrap_or_default();
        let past = self.tree.span(value).end() - self.tree.span(item).start() - 1;
        let rest = inside.get(past as usize..).unwrap_or_default();
        let after = rest.split_once('=').map_or("", |(_, after)| after);
        let after = after.trim_start_matches([' ', '\t', '\n', '\r', '\x0c']);
        inside[..inside.len() - after.len()].to_owned()
    }
}
