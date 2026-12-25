//! A FITS `Header`'s values (decision 0044 and its amendment of 2026-12-20): `header[key]` and
//! `header[index]`, `header.get(key, default)`, `header[key] = value`, `header.comments[key]`
//! read and set, and a `Card`'s `card.value`, as `AstroPy`'s `Header` and `Card` read and set
//! them, with [`super::fits_header_methods`] for `set`, `pop` and several cards at once.
//! `key in header` is the class's own `__contains__` (decision 0101).
//!
//! A card holds a string, an integer, a float or a logical value, and a Baryon value has one
//! type, so a read takes its type from the context, as `exposure: float = header["EXPTIME"]`
//! does, and a write from the value. Each is a call of a function of the library's
//! `<std>/fits_header_access.byn`, which reads and writes the cards' text: the checker records
//! the call on the subscript, the attribute or the target, and lowering lowers it as any call is
//! lowered. An `int` key is an index and calls the function whose name ends `_at`. A read raises
//! `KeyError` for a missing card or one of another type, and an index `IndexError` past either end.
//!
//! The header of a write and of `header.comments` is a place whose type is known before the
//! statement is checked: a variable, a field, as in `ccd.meta["EXPTIME"] = 30.0`, an element of a
//! list or a tuple, or a value of a dict (roadmap 1.9.2034 and 1.9.2055, issues #1935 and #1972).

use super::Body;
use super::calls::Arguments;
use crate::embed::{self, Lookup, Own};
use crate::properties::is_property;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Float, Integer, Primitive, Type, TypeKind, Value};

impl<'db> Body<'db> {
    /// Whether `ty` is the library's `fits.Card`.
    pub(super) fn is_card(&self, ty: Type<'db>) -> bool {
        self.library_class_in("fits_card_class", "Card") == Some(ty)
    }

    /// Whether `ty` is the library's `fits.Header`.
    pub(super) fn is_header(&self, ty: Type<'db>) -> bool {
        self.library_class_in("fits", "Header") == Some(ty)
    }

    /// Whether `node` is a place that holds a `Header`, known before the statement that reads it
    /// is checked: a variable, a field, as `ccd.meta`, an element of a list or a tuple, or a
    /// value of a dict; or a property that gives one, as `ccd.header` (roadmap 4.2.19.30), whose
    /// comments can be read and whose change is an error.
    pub(super) fn names_header(&mut self, node: NodeId) -> bool {
        (self.place_type(node).or_else(|| self.property_type(node)))
            .is_some_and(|ty| self.is_header(ty))
    }

    /// The type of the property `node` reads from a place, `None` for any other node: found, as
    /// [`Self::place_type`] is, without checking it.
    fn property_type(&mut self, node: NodeId) -> Option<Type<'db>> {
        if self.tree.kind(node) != SyntaxKind::Attribute {
            return None;
        }
        let base = self.place_type(self.tree.child(node, Role::Value)?)?;
        let name = self.tree.child(node, Role::Attribute)?;
        let TypeKind::Struct(nominal) = base.kind(self.db) else {
            return None;
        };
        let wanted = self.tree.text(name, self.text);
        match embed::lookup(self.db, self.lowerer.package, nominal, wanted) {
            Lookup::Found {
                member: Own::Method { item, .. },
                ..
            } if is_property(self.db, item) => match &self.db.declaration(item).declaration {
                Declaration::Function(signature) => Some(signature.returns),
                _ => None,
            },
            _ => None,
        }
    }

    /// The type of the place `node`, found from the types of its variable, fields and
    /// elements without checking it, so that nothing is reported or recorded; `None` for
    /// anything else, whose type only a check finds.
    pub(super) fn place_type(&mut self, node: NodeId) -> Option<Type<'db>> {
        match self.tree.kind(node) {
            SyntaxKind::Name => {
                if let Some((_, narrowed)) = self.narrowed_local(node) {
                    return Some(narrowed);
                }
                let Some(Definition::Local(binding)) = self.lowerer.definition(node) else {
                    return None;
                };
                self.locals.get(binding).copied()
            }
            SyntaxKind::Attribute => {
                let base = self.place_type(self.tree.child(node, Role::Value)?)?;
                let name = self.tree.child(node, Role::Attribute)?;
                let TypeKind::Struct(nominal) = base.kind(self.db) else {
                    return None;
                };
                let name = self.tree.text(name, self.text);
                match embed::lookup(self.db, self.lowerer.package, nominal, name) {
                    Lookup::Found {
                        member: Own::Field(ty),
                        ..
                    } => Some(ty),
                    _ => None,
                }
            }
            SyntaxKind::Subscript => {
                let base = self.place_type(self.tree.child(node, Role::Value)?)?;
                let index = self.tree.child(node, Role::Index)?;
                if self.tree.kind(index) == SyntaxKind::Slice {
                    return None;
                }
                match base.kind(self.db) {
                    TypeKind::List(element) => Some(*element),
                    TypeKind::Dict { value, .. } => Some(*value),
                    TypeKind::Struct(_) => self.handed_out(base),
                    TypeKind::Tuple(items) => {
                        let Some(Value::Integer(position)) = self.lowerer.evaluate_quietly(index)
                        else {
                            return None;
                        };
                        let count = i64::try_from(items.len()).ok()?;
                        let from_start = if position < 0 {
                            position + count
                        } else {
                            position
                        };
                        items.get(usize::try_from(from_start).ok()?).copied()
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// `header[key]`, the subscript `node` of the `Header` `value` of type `base`, read as the
    /// type `expected` the context needs.
    pub(super) fn header_item(
        &mut self,
        node: NodeId,
        value: NodeId,
        base: Type<'db>,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let Some(key) = self.tree.child(node, Role::Index) else {
            return self.lowerer.unknown();
        };
        let Some(kind) = expected.and_then(|ty| self.card_kind(ty)) else {
            if let Some(function) = expected.and_then(|ty| self.cards_function(ty)) {
                return self.header_cards(node, function, (value, base), key);
            }
            self.expression(key, None);
            return self.untyped_header_value(node);
        };
        let function = format!("_get_{kind}{}", self.key_suffix(key));
        let arguments = Arguments {
            positional: vec![key],
            keywords: Vec::new(),
        };
        let ty = self.header_call(node, &function, (value, base), &arguments);
        self.forget_early(&[key]);
        self.read_value(node, ty)
    }

    /// The error for `node`, a read of a header's value where the context gives no type.
    pub(super) fn untyped_header_value(&mut self, node: NodeId) -> Type<'db> {
        self.lowerer.error(
            node,
            "the type of a header value comes from where it goes",
            "type not known",
            Some(
                "give it a type, such as `exposure: float = header[\"EXPTIME\"]`; a card \
                 holds a `str`, an `int`, a `float` or a `bool` (decision 0044)",
            ),
        )
    }

    /// The value a header read, a call of type `ty` at `node`, gives once its error is passed
    /// on.
    pub(super) fn read_value(&mut self, node: NodeId, ty: Type<'db>) -> Type<'db> {
        self.fallible_at(node, ty, "reading a header value can fail with");
        match ty.kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => ty,
        }
    }

    /// `"_at"` when the key `key` is an `int`, an index, and `""` for a keyword. The key is
    /// checked here, once, ahead of the call that takes it, which reads the type found here
    /// (roadmap 1.9.1169); the caller forgets it after the call.
    fn key_suffix(&mut self, key: NodeId) -> &'static str {
        let found = self.check_early(key, None);
        match found.kind(self.db) {
            TypeKind::Primitive(Primitive::Integer(Integer::I64)) => "_at",
            _ => "",
        }
    }

    /// The header whose `comments` the attribute `node` reads, `header.comments`, or
    /// `None` for any other node.
    pub(super) fn comments_of(&mut self, node: NodeId) -> Option<NodeId> {
        let header = self.tree.child(node, Role::Value)?;
        let attribute = self.tree.child(node, Role::Attribute)?;
        let comments = self.tree.kind(node) == SyntaxKind::Attribute
            && self.tree.text(attribute, self.text) == "comments"
            && self.names_header(header);
        comments.then_some(header)
    }

    /// A subscript `node` that reads a file's contents through the standard library: a header's
    /// comment, [`Self::header_comment`], or a `NetCDF` variable, [`Self::netcdf_item`];
    /// `None` for any other subscript. One call keeps the subscript rule's list of hooks short.
    pub(super) fn file_item(
        &mut self,
        node: NodeId,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        self.header_comment(node)
            .or_else(|| self.netcdf_item(node, expected))
    }

    /// `header.comments[key]`, the subscript `node`, when it reads a header's comments:
    /// the comment, a `str`. `None` for any other subscript.
    fn header_comment(&mut self, node: NodeId) -> Option<Type<'db>> {
        let value = self.tree.child(node, Role::Value)?;
        let header = self.comments_of(value)?;
        let key = self.tree.child(node, Role::Index)?;
        let base = self.expression(header, None);
        let function = format!("_comment{}", self.key_suffix(key));
        let arguments = Arguments {
            positional: vec![key],
            keywords: Vec::new(),
        };
        let ty = self.header_call(node, &function, (header, base), &arguments);
        self.forget_early(&[key]);
        Some(self.read_value(node, ty))
    }

    /// `card.value`, the attribute `node` of the `Card` `card` of type `base`, read as the type
    /// `expected` the context needs.
    pub(super) fn card_value(
        &mut self,
        node: NodeId,
        card: NodeId,
        base: Type<'db>,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let Some(kind) = expected.and_then(|ty| self.card_kind(ty)) else {
            return self.lowerer.error(
                node,
                "the type of a card's value comes from where it goes",
                "type not known",
                Some(
                    "give it a type, such as `exposure: float = card.value`; a card holds a \
                     `str`, an `int`, a `float` or a `bool` (decision 0044)",
                ),
            );
        };
        let arguments = Arguments {
            positional: Vec::new(),
            keywords: Vec::new(),
        };
        let ty = self.header_call(node, &format!("_card_{kind}"), (card, base), &arguments);
        self.read_value(node, ty)
    }

    /// `header.get(key, default)`, the call `node` on the `Header` `value` of type `base`: the
    /// value of the type of `default`, or `default` when there is no card `key`.
    pub(super) fn header_get(
        &mut self,
        node: NodeId,
        value: NodeId,
        base: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let [key, default] = arguments.positional[..] else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`Header.get` takes a keyword and a default",
                "wrong arguments",
                Some("for example `header.get(\"FILTER\", \"none\")`; the default gives the type"),
            );
        };
        if !arguments.keywords.is_empty() {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`Header.get` takes its arguments by position",
                "wrong arguments",
                Some("for example `header.get(\"FILTER\", \"none\")`"),
            );
        }
        // The default's type picks the function. Both arguments are checked once, in the order
        // the call computes them, ahead of the call that reads their types (roadmap 1.9.1169).
        self.check_early(key, None);
        let found = self.check_early(default, None);
        let Some(kind) = self.card_kind(found) else {
            self.forget_early(&[key, default]);
            return self.not_a_card_value(default, found);
        };
        let given = Arguments {
            positional: vec![key, default],
            keywords: Vec::new(),
        };
        let ty = self.header_call(node, &format!("_get_{kind}_or"), (value, base), &given);
        self.forget_early(&[key, default]);
        ty
    }

    /// `header[key] = value` or `header[key] = (value, comment)`, the assignment of `value` to
    /// the subscript `target`, when it is one of a place that holds a `Header`; returns
    /// whether it did.
    pub(super) fn header_store(&mut self, target: NodeId, value: NodeId) -> bool {
        let Some(header) = self.tree.child(target, Role::Value) else {
            return false;
        };
        if self.tree.kind(target) != SyntaxKind::Subscript {
            return false;
        }
        let comments = self.comments_of(header);
        if comments.is_none() && !self.names_header(header) {
            return false;
        }
        if self.property_value_changed(comments.unwrap_or(header)) {
            self.expression(value, None);
            return true;
        }
        if let Some(header) = comments {
            return self.comment_store(target, header, value);
        }
        let Some(key) = self.tree.child(target, Role::Index) else {
            return false;
        };
        self.change(header);
        self.written_through(target);
        let base = self.expression(header, None);
        let items: Vec<NodeId> = self.tree.children_with(value, Role::Item).collect();
        let (written, comment) = match (self.tree.kind(value), &items[..]) {
            (SyntaxKind::Tuple, &[written, comment]) => (written, Some(comment)),
            _ => (value, None),
        };
        // Checked once, ahead of the call that takes it, which reads the type found here: a
        // second check would see a value the first one moved (roadmap 1.9.1166).
        let found = self.check_early(written, None);
        let Some(kind) = self.card_kind(found) else {
            self.forget_early(&[written]);
            self.expression(key, None);
            if let Some(comment) = comment {
                self.expression(comment, None);
            }
            self.not_a_card_value(written, found);
            return true;
        };
        let suffix = self.key_suffix(key);
        let (function, positional) = match comment {
            Some(comment) => (
                format!("_set_{kind}_commented{suffix}"),
                vec![key, written, comment],
            ),
            None => (format!("_set_{kind}{suffix}"), vec![key, written]),
        };
        let arguments = Arguments {
            positional,
            keywords: Vec::new(),
        };
        let ty = self.header_call(target, &function, (header, base), &arguments);
        self.fallible_at(target, ty, "setting a header value can fail with");
        self.forget_early(&[written, key]);
        true
    }

    /// `header.comments[key] = comment`, the assignment of `value` to the subscript `target` of
    /// the comments of the header `header`; returns `true`, as it always handles it.
    fn comment_store(&mut self, target: NodeId, header: NodeId, value: NodeId) -> bool {
        let Some(key) = self.tree.child(target, Role::Index) else {
            return false;
        };
        self.change(header);
        self.written_through(target);
        let base = self.expression(header, None);
        let function = format!("_set_comment{}", self.key_suffix(key));
        let arguments = Arguments {
            positional: vec![key, value],
            keywords: Vec::new(),
        };
        let ty = self.header_call(target, &function, (header, base), &arguments);
        self.fallible_at(target, ty, "setting a header comment can fail with");
        self.forget_early(&[key]);
        true
    }

    /// The name the library's functions give a card of type `ty`: `str`, `int`, `float` or
    /// `bool`, or `None` for a type no card holds.
    pub(super) fn card_kind(&self, ty: Type<'db>) -> Option<&'static str> {
        match ty.kind(self.db) {
            TypeKind::Str => Some("str"),
            TypeKind::Primitive(Primitive::Integer(Integer::I64)) => Some("int"),
            TypeKind::Primitive(Primitive::Float(Float::F64)) => Some("float"),
            TypeKind::Primitive(Primitive::Bool) => Some("bool"),
            _ => None,
        }
    }

    /// The call `node` of the library function `function` of `<std>/fits.byn`, with the
    /// `Header` `header` of type `base` as its receiver, then `arguments`.
    pub(super) fn header_call(
        &mut self,
        node: NodeId,
        function: &str,
        receiver: (NodeId, Type<'db>),
        arguments: &Arguments,
    ) -> Type<'db> {
        self.library_method(
            node,
            ("fits_header_access", "Header", function),
            receiver,
            arguments,
        )
    }
}
