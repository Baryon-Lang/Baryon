//! A tuple, a list, a dict, a struct or a `T | None` that holds an array with missing values, a
//! frame or a quantity, as text (decision 0045, roadmap 3.24.4, 3.24.5 and 3.35.4): what
//! `print((bids, 1))`, `f"{[bids, asks]}"`, `print({"bids": bids})`, `print((df, 1))` and
//! `print([3.0 * u.km])` write.
//!
//! The backend writes a tuple or a list in one step when it knows every value in it. An
//! array with missing values is stored as its values and a validity bitmap, which the
//! backend would write as a tuple of two arrays, so its text comes from the standard
//! library's `optional_shown`. A frame is stored as a tuple of its columns, and its text is
//! the table the library's `frame_text` makes. A quantity is stored as its number, and only its
//! type knows the unit that follows it, `3.0 km`. This module therefore writes such a holder
//! piece by piece, as Python writes one: the brackets, a comma and a space between two
//! items, and each item's text. An item with no such value in it is written by the backend as
//! it stands, as Python's `repr` writes it, so a `str` is in quotes.
//!
//! A tuple's items and a struct's fields are known when compiling, so each is one `Format`. A
//! list is a loop that gathers the text of each item into a `list[str]`, which the library's
//! `listed` joins (`<std>/frame_holders.byn`); a dict is the same loop over its entries, each
//! written `key: value`, joined by `braced`. A `T | None` is a test: the text `None`, or the text
//! of the value inside. Cost: one text for each array, frame or quantity, and for a list or a
//! dict one more for each item.
//!
//! A struct that holds itself, as a tree does, is left to the backend's own loop, and so is a
//! struct in a generic function, whose type only an instance knows. The backend writes the units
//! of their fields from the types the checker gives it (`ClassNames::written`, issue #3435).

use crate::builder::Builder;
use crate::frame_text::Written;
use crate::frames::erase;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Constant, Local, Operand, Piece, Place, Projection,
};
use mir::{Rvalue, StatementKind, TerminatorKind};
use syntax::NodeId;
use types::{FormatSpec, Item, Nominal, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `ty` is an array with missing values, a frame or a quantity, or a tuple, a list,
    /// a dict, a struct or a `T | None` that holds one at any depth: the values whose text this
    /// module makes. A quantity whose unit is the plain number one is not among them, nor is a
    /// struct whose class says how it is written (decision 0108), which the backend asks:
    /// `inside` another value by its `__repr__`, and otherwise by its `__str__` too.
    fn shown_apart(&self, ty: Type<'db>, inside: bool) -> bool {
        match ty.kind(self.db) {
            TypeKind::OptionalArray(_) | TypeKind::DataFrame { .. } => true,
            TypeKind::Quantity { unit, .. } => !unit.to_string().is_empty(),
            &TypeKind::Optional(value) => self.shown_apart(value, inside),
            TypeKind::Struct(nominal)
                if self.declared_method(nominal, "__repr__").is_some()
                    || !inside && self.declared_method(nominal, "__str__").is_some()
                    || self.reaches(ty, ty, &mut Vec::new()) =>
            {
                false
            }
            _ => self
                .held_types(ty)
                .into_iter()
                .any(|held| self.shown_apart(held, true)),
        }
    }

    /// Whether a value of type `ty` can hold one of the struct type `wanted`, which is how a
    /// struct that holds itself is found. `seen` collects the structs already searched.
    fn reaches(&self, ty: Type<'db>, wanted: Type<'db>, seen: &mut Vec<Type<'db>>) -> bool {
        self.held_types(ty).into_iter().any(|held| {
            if held == wanted {
                return true;
            }
            if matches!(held.kind(self.db), TypeKind::Struct(_)) {
                if seen.contains(&held) {
                    return false;
                }
                seen.push(held);
            }
            self.reaches(held, wanted, seen)
        })
    }

    /// The types of the values that a tuple, a list, a dict, a struct or a `T | None` of type
    /// `ty` holds; none for any other type.
    fn held_types(&self, ty: Type<'db>) -> Vec<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Tuple(items) => items.clone(),
            &TypeKind::List(item) | &TypeKind::Optional(item) => vec![item],
            &TypeKind::Dict { key, value } => vec![key, value],
            TypeKind::Struct(nominal) => {
                let class = Item::new(self.db, self.package, nominal.file, nominal.name);
                match self.fields((nominal.file, nominal.name)) {
                    Some(_) => self.field_types_with_units(class, ty),
                    None => Vec::new(),
                }
            }
            _ => Vec::new(),
        }
    }

    /// The text of the tuple, list, dict, struct or `T | None` of type `ty` borrowed at `place`,
    /// when it holds an array with missing values, a frame or a quantity: a new `str`, dropped
    /// with the statement's temporaries. `inside` says to write it as it stands inside another
    /// value, as `f"{x!r}"` does. `None` for any other value, and after a report.
    pub(crate) fn holder_text(
        &mut self,
        place: &Place,
        ty: Type<'db>,
        (inside, node): (bool, NodeId),
    ) -> Option<Place> {
        let holder = matches!(
            ty.kind(self.db),
            TypeKind::Tuple(_)
                | TypeKind::List(_)
                | TypeKind::Dict { .. }
                | TypeKind::Struct(_)
                | TypeKind::Optional(_)
        );
        if !holder || !self.shown_apart(ty, inside) {
            return None;
        }
        let text = self.held_text(place, ty, node)?;
        self.drop_later(text);
        Some(Place::from(text))
    }

    /// The text of the value of type `ty` stored at `place`, for which
    /// [`Builder::shown_apart`] holds: a new `str` the caller owns, and drops or moves. It is not
    /// left to the statement's end, since a list makes one in every turn of its loop. `None`
    /// after a report.
    fn held_text(&mut self, place: &Place, ty: Type<'db>, node: NodeId) -> Option<Local> {
        match ty.kind(self.db) {
            &TypeKind::OptionalArray(element) => self.optional_array_text(place, element, node),
            TypeKind::Quantity { unit, .. } => {
                let pieces = vec![
                    Piece::Value(place.clone(), FormatSpec::default()),
                    Piece::Text(format!(" {unit}")),
                ];
                Some(self.joined_pieces(pieces, Vec::new(), node))
            }
            TypeKind::Tuple(items) => {
                let names = vec![String::new(); items.len()];
                // Python writes a tuple of one item with a comma after it.
                let end = if items.len() == 1 { ",)" } else { ")" };
                self.fields_text(place, ("(", end), &names, items, node)
            }
            TypeKind::Struct(nominal) => {
                let class = (nominal.file, nominal.name);
                let names: Vec<String> = self
                    .fields(class)?
                    .iter()
                    .map(|field| format!("{}=", field.name))
                    .collect();
                let types = self.held_types(ty);
                // The class's name without its type arguments, as a dataclass prints itself.
                let bare = Nominal {
                    arguments: Vec::new(),
                    ..nominal.clone()
                };
                let bare = Type::new(self.db, TypeKind::Struct(bare));
                let start = format!("{}(", bare.display(self.db));
                self.fields_text(place, (&start, ")"), &names, &types, node)
            }
            &TypeKind::List(item) => self.list_text(place, (ty, item), node),
            &TypeKind::Dict { key, value } => self.dict_text(place, (key, value), node),
            &TypeKind::Optional(inner) => self.optional_text(place, inner, node),
            TypeKind::DataFrame { columns, .. } => {
                let storage = erase(self.db, ty);
                let (table, made) =
                    self.table_text(columns, storage, (place, Written::Short), node)?;
                for local in made.into_iter().rev() {
                    self.push(StatementKind::Drop(Place::from(local)), node);
                }
                Some(table)
            }
            _ => {
                self.unsupported(node, "showing this value");
                None
            }
        }
    }

    /// The text of the tuple or struct stored at `place`, whose fields have the types `types`:
    /// `around.0`, then each field after its name in `names`, `x=` or nothing, with a comma and
    /// a space between two, then `around.1`. A new `str` the caller owns. `None` after a report.
    fn fields_text(
        &mut self,
        place: &Place,
        around: (&str, &str),
        names: &[String],
        types: &[Type<'db>],
        node: NodeId,
    ) -> Option<Local> {
        let mut pieces = vec![Piece::Text(around.0.to_owned())];
        let mut made = Vec::new();
        for (position, (name, &ty)) in (0_u32..).zip(names.iter().zip(types)) {
            let separator = if position == 0 { "" } else { ", " };
            pieces.push(Piece::Text(format!("{separator}{name}")));
            let stored = place.clone().project(Projection::Field(position));
            pieces.push(self.item_piece(stored, ty, &mut made, node)?);
        }
        pieces.push(Piece::Text(around.1.to_owned()));
        Some(self.joined_pieces(pieces, made, node))
    }

    /// A new `str` of `pieces`, which the caller owns; the texts `made` for them are dropped.
    fn joined_pieces(&mut self, pieces: Vec<Piece>, made: Vec<Local>, node: NodeId) -> Local {
        let text = self.temporary(Type::new(self.db, TypeKind::Str), node);
        self.assign(Place::from(text), Rvalue::Format(pieces), node);
        for local in made.into_iter().rev() {
            self.push(StatementKind::Drop(Place::from(local)), node);
        }
        text
    }

    /// The text of the list of type `list.0` stored at `place`, whose items, of type
    /// `list.1`, each are or hold an array with missing values: the text of each item,
    /// gathered in a `list[str]` and joined by the library's `listed`. A new `str` the
    /// caller owns. `None` after a report.
    fn list_text(
        &mut self,
        place: &Place,
        (ty, item): (Type<'db>, Type<'db>),
        node: NodeId,
    ) -> Option<Local> {
        let text = Type::new(self.db, TypeKind::Str);
        let list = Type::new(self.db, TypeKind::List(text));
        let texts = self.temporary(list, node);
        self.assign(
            Place::from(texts),
            Rvalue::Aggregate(list, Vec::new()),
            node,
        );
        let length = self.length(place, ty, 0, node);
        let mut complete = true;
        self.loop_nest(&[length], &mut Vec::new(), node, &mut |builder, indices| {
            let stored = place.clone().project(Projection::Index(indices.to_vec()));
            let Some(shown) = builder.held_text(&stored, item, node) else {
                complete = false;
                return;
            };
            builder.gathered(texts, shown, node);
        });
        let arguments = vec![Place::from(texts)];
        let result = self.frame_call("listed", Vec::new(), arguments, text, node);
        self.push(StatementKind::Drop(Place::from(texts)), node);
        result.filter(|_| complete)
    }

    /// The text of the `T | None` stored at `place`, whose `T` is `inner` and is or holds an
    /// array with missing values, a frame or a quantity: `None`, or the text of the value inside. A
    /// new `str` the caller owns. `None` after a report.
    fn optional_text(&mut self, place: &Place, inner: Type<'db>, node: NodeId) -> Option<Local> {
        let text = Type::new(self.db, TypeKind::Str);
        let result = self.temporary(text, node);
        let present = self.temporary(self.boolean_type(), node);
        self.assign(Place::from(present), Rvalue::IsPresent(place.clone()), node);
        let (there, gone, end) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(present)), (there, gone), node);
        self.start(there);
        let value = place.clone().project(Projection::Value);
        let shown = self.held_text(&value, inner, node)?;
        let moved = Rvalue::Use(Operand::Move(Place::from(shown)));
        self.assign(Place::from(result), moved, node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(gone);
        let missing = Rvalue::Format(vec![Piece::Text("None".to_owned())]);
        self.assign(Place::from(result), missing, node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(end);
        Some(result)
    }

    /// The text of the dict stored at `place`, whose values, of type `types.1`, each are or
    /// hold an array with missing values, a frame or a quantity: `key: value` for each entry in
    /// insertion order, gathered in a `list[str]` and joined by the library's `braced`. The
    /// entries are stepped through as a `for` loop over the dict steps through them. A new
    /// `str` the caller owns. `None` after a report.
    fn dict_text(
        &mut self,
        place: &Place,
        (key, value): (Type<'db>, Type<'db>),
        node: NodeId,
    ) -> Option<Local> {
        let text = Type::new(self.db, TypeKind::Str);
        let list = Type::new(self.db, TypeKind::List(text));
        let int = self.int_type();
        let texts = self.temporary(list, node);
        let empty = Rvalue::Aggregate(list, Vec::new());
        self.assign(Place::from(texts), empty, node);
        let position = self.temporary(int, node);
        let zero = Operand::Constant(Constant::integer(int, 0));
        self.next_entry(place, position, zero, node);
        let (header, body, end) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(header);
        let more = self.at_least_zero(position, node);
        self.branch(more, (body, end), node);
        self.start(body);
        let entry = place.clone().project(Projection::Index(vec![position]));
        let mut pieces = Vec::new();
        let mut made = Vec::new();
        for (field, ty) in [(0, key), (1, value)] {
            let stored = entry.clone().project(Projection::Field(field));
            pieces.push(self.item_piece(stored, ty, &mut made, node)?);
        }
        pieces.insert(1, Piece::Text(": ".to_owned()));
        let shown = self.joined_pieces(pieces, made, node);
        self.gathered(texts, shown, node);
        let from = self.temporary(int, node);
        let one = Operand::Constant(Constant::integer(int, 1));
        let after = Rvalue::Binary(
            BinaryOperator::Add,
            Operand::Copy(Place::from(position)),
            one,
        );
        self.assign(Place::from(from), after, node);
        self.next_entry(place, position, Operand::Copy(Place::from(from)), node);
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(end);
        let arguments = vec![Place::from(texts)];
        let result = self.frame_call("braced", Vec::new(), arguments, text, node);
        self.push(StatementKind::Drop(Place::from(texts)), node);
        result
    }

    /// Adds the text `shown`, which moves, to the end of the `list[str]` `texts`.
    fn gathered(&mut self, texts: Local, shown: Local, node: NodeId) {
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Append),
            arguments: vec![
                Argument::InOut(Place::from(texts)),
                Argument::Owned(Operand::Move(Place::from(shown))),
            ],
            destination: Place::from(nothing),
            target: next,
            error: None,
        });
    }

    /// The piece that writes the item of type `ty` stored at `place` inside a tuple, a struct or
    /// a dict: the text this module makes when [`Builder::shown_apart`] holds, which is added to
    /// `made` for the caller to drop, and otherwise the item itself, which the backend writes as
    /// Python's `repr` does. `None` after a report.
    fn item_piece(
        &mut self,
        place: Place,
        ty: Type<'db>,
        made: &mut Vec<Local>,
        node: NodeId,
    ) -> Option<Piece> {
        if !self.shown_apart(ty, true) {
            return Some(Piece::Repr(place));
        }
        let text = self.held_text(&place, ty, node)?;
        made.push(text);
        Some(Piece::Value(Place::from(text), FormatSpec::default()))
    }
}
