//! The text of a missing key for its panic, as Python's `repr` writes it: `'Ar'`, `3`,
//! `(1, 2)`, `True` or `Phase.GAS`. It is built only on the failing path.

use crate::builder::Builder;
use mir::{Operand, Piece, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{FormatSpec, Type, TypeKind};

impl<'db> Builder<'db> {
    /// A new `str` holding the key at `key`, of type `ty`, as Python's `repr` writes it, for the
    /// panic of a missing key, or of a value missing from a list: `'Ar'`, `3`, `(1, 2)`,
    /// `True` or `Phase.GAS`.
    pub(crate) fn key_text(&mut self, key: &Place, ty: Type<'db>, node: NodeId) -> Operand<'db> {
        let mut pieces = Vec::new();
        self.key_pieces(key, ty, &mut pieces, node);
        let text_type = Type::new(self.db, TypeKind::Str);
        let text = self.temporary(text_type, node);
        self.assign(Place::from(text), Rvalue::Format(pieces), node);
        Operand::Move(Place::from(text))
    }

    /// Appends the pieces that write the key part at `key`, of type `ty`, to `pieces`.
    fn key_pieces(&mut self, key: &Place, ty: Type<'db>, pieces: &mut Vec<Piece>, node: NodeId) {
        let text = |text: &str| Piece::Text(text.to_owned());
        match ty.kind(self.db) {
            TypeKind::Str => {
                pieces.push(text("'"));
                pieces.push(Piece::Value(key.clone(), FormatSpec::default()));
                pieces.push(text("'"));
            }
            TypeKind::Tuple(items) => {
                pieces.push(text("("));
                for (field, &item) in (0u32..).zip(items) {
                    if field > 0 {
                        pieces.push(text(", "));
                    }
                    let part = key.clone().project(Projection::Field(field));
                    self.key_pieces(&part, item, pieces, node);
                }
                pieces.push(text(if items.len() == 1 { ",)" } else { ")" }));
            }
            TypeKind::Enum(nominal) => {
                let text_type = Type::new(self.db, TypeKind::Str);
                let name = self.temporary(text_type, node);
                let class = format!("{}.", ty.display(self.db));
                self.member_name(&Place::from(name), key, nominal, &class, node);
                pieces.push(Piece::Value(Place::from(name), FormatSpec::default()));
            }
            _ => pieces.push(Piece::Value(key.clone(), FormatSpec::default())),
        }
    }
}
