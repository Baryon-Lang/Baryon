//! The methods of a FITS `Header` whose value's type the program or its context gives (roadmap
//! 4.2.19.10): `header.get(key, default)`, `header.set(keyword, value, ...)` and
//! `header.pop(key)`, and `header[key]` read as several cards, a `Header` or a `list[str]`.
//!
//! As for `header[key]` ([`super::fits_header`]), each is a call of the library's function for
//! the type: `header.set("EXPTIME", 30.0)` calls `_put_float` of `<std>/fits_header_place.byn`,
//! and `exposure: float = header.pop("EXPTIME")` calls `_pop_float`.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::{Type, TypeKind};

/// The library file that holds the functions `set` and `pop` call.
const PLACE: &str = "fits_header_place";

impl<'db> Body<'db> {
    /// `header.callee(arguments)`, the call `node` on the `Header` `value` of type `base`, for the
    /// methods the checker types itself; `None` for any other, which the class declares.
    pub(super) fn header_method(
        &mut self,
        node: NodeId,
        (value, base): (NodeId, Type<'db>),
        callee: &str,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        match callee {
            "get" => Some(self.header_get(node, value, base, arguments)),
            "set" => Some(self.header_set(node, (value, base), arguments)),
            "pop" => Some(self.header_pop(node, (value, base), arguments, expected)),
            _ => None,
        }
    }

    /// `header.set(keyword, value, comment, before, after)`: the function for the value's type,
    /// or `_put` when no value is given, which keeps the card's own.
    fn header_set(
        &mut self,
        node: NodeId,
        receiver: (NodeId, Type<'db>),
        arguments: &Arguments,
    ) -> Type<'db> {
        let value = arguments.positional.get(1).copied().or_else(|| {
            arguments
                .keywords
                .iter()
                .find(|&&(name, _)| self.tree.text(name, self.text) == "value")
                .map(|&(_, value)| value)
        });
        let Some(value) = value else {
            return self.place_call(node, "_put", receiver, arguments);
        };
        // The value's type picks the function: checked once, ahead of the call that takes it
        // (roadmap 1.9.1169).
        let found = self.check_early(value, None);
        let Some(kind) = self.card_kind(found) else {
            self.forget_early(&[value]);
            return self.not_a_card_value(value, found);
        };
        let ty = self.place_call(node, &format!("_put_{kind}"), receiver, arguments);
        self.forget_early(&[value]);
        ty
    }

    /// `header.pop(key)`, typed by the type `expected` the context needs, or `header.pop(key,
    /// default)`, typed by its default.
    fn header_pop(
        &mut self,
        node: NodeId,
        receiver: (NodeId, Type<'db>),
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        if let [_, default] = arguments.positional[..] {
            let found = self.check_early(default, None);
            let Some(kind) = self.card_kind(found) else {
                self.forget_early(&[default]);
                return self.not_a_card_value(default, found);
            };
            let ty = self.place_call(node, &format!("_pop_{kind}_or"), receiver, arguments);
            self.forget_early(&[default]);
            return ty;
        }
        let Some(kind) = expected.and_then(|ty| self.card_kind(ty)) else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "the type of a header value comes from where it goes",
                "type not known",
                Some(
                    "give it a type, such as `exposure: float = header.pop(\"EXPTIME\")`; to only \
                     take the card out, write `del header[\"EXPTIME\"]`",
                ),
            );
        };
        self.place_call(node, &format!("_pop_{kind}"), receiver, arguments)
    }

    /// The error for `value`, of the type `found`, which no card can hold.
    pub(super) fn not_a_card_value(&mut self, value: NodeId, found: Type<'db>) -> Type<'db> {
        let message = format!(
            "a header value is a `str`, an `int`, a `float` or a `bool`, found `{}`",
            self.show(found)
        );
        self.lowerer
            .error(value, &message, "not a card's type", None)
    }

    /// The function that reads several cards as a `ty`: the cards a wildcard fits as a `Header`,
    /// and a commentary keyword's as a `list[str]`; `None` for a type neither gives.
    pub(super) fn cards_function(&self, ty: Type<'db>) -> Option<&'static str> {
        if self.is_header(ty) {
            return Some("_matching");
        }
        match ty.kind(self.db) {
            TypeKind::List(element) if matches!(element.kind(self.db), TypeKind::Str) => {
                Some("_commentary")
            }
            _ => None,
        }
    }

    /// `header[key]`, the subscript `node` of the header `receiver`, read by `function`, one
    /// [`Self::cards_function`] gives.
    pub(super) fn header_cards(
        &mut self,
        node: NodeId,
        function: &str,
        receiver: (NodeId, Type<'db>),
        key: NodeId,
    ) -> Type<'db> {
        let arguments = Arguments {
            positional: vec![key],
            keywords: Vec::new(),
        };
        let ty = self.place_call(node, function, receiver, &arguments);
        self.read_value(node, ty)
    }

    /// The call `node` of `function` of the library's `fits_header_place.byn` with the header
    /// `receiver` first, then `arguments`; an error names the method the program calls.
    fn place_call(
        &mut self,
        node: NodeId,
        function: &str,
        receiver: (NodeId, Type<'db>),
        arguments: &Arguments,
    ) -> Type<'db> {
        let shown = if function.starts_with("_put") {
            "Header.set"
        } else if function.starts_with("_pop") {
            "Header.pop"
        } else {
            "Header"
        };
        self.library_method(node, (PLACE, shown, function), receiver, arguments)
    }
}
