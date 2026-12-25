//! `for` loops over collections: a rank-1 `Array` or `Fixed` array, a list, a tuple whose items
//! have one type, and the characters of a `str`. The `loops` module calls these for a `for`
//! statement and the `comprehensions` module for each clause of a comprehension.
//!
//! A loop over values that are not copied, such as `list[str]`, borrows each element, as the
//! reference's values and references chapter says: the loop variable is the element, read in
//! place, never a copy and never dropped. Lowering makes each read of the variable a read of the
//! element's place, which is exact while every use of the variable is inside a loop that binds
//! it; a variable also used outside one is reported as not lowered yet.
//!
//! A loop over a `str` is one of these too: it counts the characters once with
//! [`Builtin::LengthStr`], then each pass takes the next with [`Builtin::CharacterStr`], a
//! one-character `str` that borrows the string's own bytes, so the loop is linear in the length.
//! The loop variable owns that `str`, unlike an element of the other collections: the checker
//! lets a loop over a string literal change, move or assign it (roadmap 1.9.1062), and dropping
//! a `str` that borrows its bytes frees nothing (decision 0022).

use crate::builder::Builder;
use crate::frames::erase;
use crate::loops::Pass;
use database::Definition;
use diagnostics::Diagnostic;
use mir::{
    Argument, BinaryOperator, BlockId, Builtin, Constant, Local, LocalKind, Operand, Piece, Place,
    Projection, Rvalue, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{FormatSpec, Mode, Type, TypeKind};

/// How a collection loop reaches its elements.
pub(crate) enum Elements {
    /// At an index, in an array or a list.
    Indexed,
    /// Through a switch on the counter, in a tuple of this many items.
    Tuple(usize),
    /// One character at a time from this byte cursor, in a `str`.
    Text(Local),
    /// At an index, in a text array, whose element is a `str` borrowed from its bytes
    /// ([`Builder::text_array_element`]).
    TextArray,
    /// At an index, in an array with missing values, whose element is read into a temporary
    /// as a `T | None` ([`Builder::optional_loop_element`]).
    Optional,
}

impl<'db> Builder<'db> {
    /// `for target in collection: body`, over a rank-1 `Array` or `Fixed` array, a list, a tuple
    /// whose items have one type, or a `str`. The collection is computed once and borrowed for
    /// the loop, as the reference's values and references chapter says, so the body cannot
    /// change it. Each pass binds `target` to the next element, which it may unpack:
    /// `for x, y in points`. An element of a copy type is copied; one that is not copied is
    /// borrowed (the module documentation).
    ///
    /// An array's or list's element is read at the counter without a bounds check, since the
    /// counter stays below the length, which cannot change while the loop borrows the
    /// collection. A tuple's items have no index to read at, so each pass switches on the
    /// counter to the block that copies its item; LLVM unrolls the short loop. A `str`'s
    /// characters are read from a byte cursor, which each pass moves on.
    pub(crate) fn collection_loop(
        &mut self,
        statement: NodeId,
        target: NodeId,
        iterator: NodeId,
        pass: Pass<'_, 'db>,
    ) {
        if self.is_iterator_call(iterator) {
            return self.iterator_loop(statement, target, iterator, pass);
        }
        let ty = self.ty(iterator);
        if matches!(
            ty.kind(self.db),
            TypeKind::Standard(types::StandardType::File)
        ) {
            return self.file_loop(statement, target, iterator, pass);
        }
        let gaps = self.optional_array_element(iterator);
        let element = match ty.kind(self.db) {
            _ if self.is_text_array(iterator) => Type::new(self.db, TypeKind::Str),
            _ if gaps.is_some() => self.ty_or(gaps),
            TypeKind::Array { element, rank: 1 } | TypeKind::List(element) => *element,
            TypeKind::Fixed { element, shape } if shape.rank() == 1 => *element,
            TypeKind::Tuple(items) if !items.is_empty() => items[0],
            TypeKind::Str => ty,
            _ => {
                return self.unsupported(iterator, "`for` loops over values of this type");
            }
        };
        let collection = self.borrow(iterator);
        let (length, items) = self.loop_elements(&collection, ty, iterator);
        let limit = self.temporary(self.int_type(), iterator);
        self.assign(Place::from(limit), Rvalue::Use(length), iterator);
        // A character of a literal lives as long as the program, so it moves as it is.
        let text = matches!(items, Elements::Text(_)) && !self.is_literal(iterator);
        let bind = &mut |builder: &mut Self, counter| {
            builder.bind_pass(target, (&collection, &items), counter, element);
            if text && let Some(variable) = builder.target_variable(target) {
                builder.characters.insert(variable);
            }
        };
        self.counted_loop(statement, (iterator, limit), bind, pass);
    }

    /// How the loop over `collection`, of type `ty`, reaches its elements, and how many there
    /// are, as an `i64` operand: the length of an array or list, the count of a tuple's items,
    /// or the count of a `str`'s characters, whose cursor starts at the first byte.
    pub(crate) fn loop_elements(
        &mut self,
        collection: &Place,
        ty: Type<'db>,
        node: NodeId,
    ) -> (Operand<'db>, Elements) {
        let int = self.int_type();
        if self.is_text_array(node) {
            let length = self.text_array_length(collection, node);
            return (length, Elements::TextArray);
        }
        if let Some(element) = self.optional_array_element(node) {
            let length = self.optional_array_length(collection, element, node);
            return (length, Elements::Optional);
        }
        match ty.kind(self.db) {
            TypeKind::Tuple(items) => {
                let count = i128::try_from(items.len()).unwrap_or(i128::MAX);
                let count = Operand::Constant(Constant::integer(int, count));
                (count, Elements::Tuple(items.len()))
            }
            TypeKind::Str => {
                // The loop runs once per character and reads each from a byte cursor, which
                // each pass moves on.
                let characters = self.temporary(int, node);
                let text = vec![Argument::Borrow(collection.clone())];
                self.text_call(Place::from(characters), Builtin::LengthStr, text, node);
                let cursor = self.temporary(int, node);
                let start = Rvalue::Use(Operand::Constant(Constant::integer(int, 0)));
                self.assign(Place::from(cursor), start, node);
                (
                    Operand::Copy(Place::from(characters)),
                    Elements::Text(cursor),
                )
            }
            _ => (self.length(collection, ty, 0, node), Elements::Indexed),
        }
    }

    /// A loop of `limit` passes, the `i64` local `limit` computed before it, for `statement`
    /// over `iterator`: a hidden counter runs from zero, and each pass runs `bind` with the
    /// counter to bind the loop target, then `pass`.
    pub(crate) fn counted_loop(
        &mut self,
        statement: NodeId,
        (iterator, limit): (NodeId, Local),
        bind: &mut dyn FnMut(&mut Self, Local),
        pass: Pass<'_, 'db>,
    ) {
        let zero = Operand::Constant(Constant::integer(self.int_type(), 0));
        self.counted_loop_from(statement, (iterator, zero, limit), bind, pass);
    }

    /// [`counted_loop`](Self::counted_loop) with a counter that runs from `first`, an `i64`.
    pub(crate) fn counted_loop_from(
        &mut self,
        statement: NodeId,
        (iterator, first, limit): (NodeId, Operand<'db>, Local),
        bind: &mut dyn FnMut(&mut Self, Local),
        pass: Pass<'_, 'db>,
    ) {
        let int = self.int_type();
        let counter = self.temporary(int, iterator);
        self.assign(Place::from(counter), Rvalue::Use(first), iterator);

        let header = self.new_block();
        self.terminate(TerminatorKind::Goto(header), statement);
        self.start(header);
        let (body, next, end) = (self.new_block(), self.new_block(), self.new_block());
        self.loop_test((BinaryOperator::Less, counter, limit, body, end), iterator);
        self.start(body);
        let (aliases, characters) = (self.aliases.clone(), self.characters.clone());
        bind(self, counter);
        pass(self, next, end);
        (self.aliases, self.characters) = (aliases, characters);
        self.start(next);
        self.assign(
            Place::from(counter),
            Rvalue::Binary(
                BinaryOperator::Add,
                Operand::Copy(Place::from(counter)),
                Operand::Constant(Constant::integer(int, 1)),
            ),
            iterator,
        );
        self.terminate(TerminatorKind::Goto(header), statement);
        self.start(end);
    }

    /// Binds the loop target `target` to the element of `collection` for the pass at `counter`:
    /// the character at the cursor of a `str`, the element at the counter of an array or list,
    /// or the item at the counter of a tuple, whose items have type `element`. An element that
    /// is not copied is borrowed (the module documentation).
    fn bind_pass(
        &mut self,
        target: NodeId,
        (collection, items): (&Place, &Elements),
        counter: Local,
        element: Type<'db>,
    ) {
        let borrowed = !self.is_copy(element);
        match items {
            &Elements::Text(cursor) => {
                let character = self.temporary(element, target);
                self.text_call(
                    Place::from(character),
                    Builtin::CharacterStr,
                    vec![
                        Argument::Borrow(collection.clone()),
                        Argument::InOut(Place::from(cursor)),
                    ],
                    target,
                );
                // Each character is a new `str`, so the variable owns it, as the checker
                // lets it (roadmap 1.9.1062): it may be changed, moved or assigned, and is
                // dropped when assigned again or when it goes out of scope.
                // A character points into the text it was read from, which a loop over a value
                // computed for the loop, `a + b`, frees when the loop ends. The checker keeps a
                // variable that borrows it inside the loop, but an element or a field, `xs[0]`,
                // outlives it, so it gets a copy of its own (roadmap 1.9.1103, Neon's issue
                // #1519). Before, `print(xs[0])` after the loop read freed memory. An `InOut`
                // parameter outlives the loop in its caller the same way, so it gets a copy too
                // (roadmap 1.9.1171, Neon's issue #1600).
                let character = if self.tree.kind(target) == SyntaxKind::Name
                    && !self.names_in_out_parameter(target)
                {
                    character
                } else {
                    let copy = self.temporary(element, target);
                    let piece = Piece::Value(Place::from(character), FormatSpec::default());
                    self.assign(Place::from(copy), Rvalue::Format(vec![piece]), target);
                    copy
                };
                match self.target(target) {
                    Some((place, ty)) if ty == element => {
                        self.replace(place, Operand::Move(Place::from(character)), target);
                    }
                    _ => self.assign_part(target, Place::from(character), element),
                }
            }
            Elements::Indexed => {
                let place = collection.clone().project(Projection::Index(vec![counter]));
                self.bind_element(target, place, element);
            }
            Elements::TextArray => {
                let place = self.text_array_element(collection, counter, target);
                self.bind_element(target, place, element);
            }
            Elements::Optional => {
                let place = self.optional_loop_element(collection, counter, element, target);
                self.bind_element(target, place, element);
            }
            &Elements::Tuple(count) if borrowed => {
                // The item is copied bit for bit into a temporary that is never dropped, so the
                // switch's arms meet at one place the variable can borrow.
                let item = self.temporary(element, target);
                self.tuple_item(
                    target,
                    (collection, count),
                    counter,
                    &mut |builder, place| {
                        builder.assign(
                            Place::from(item),
                            Rvalue::Use(Operand::Copy(place)),
                            target,
                        );
                    },
                );
                self.bind_element(target, Place::from(item), element);
            }
            &Elements::Tuple(count) => {
                self.tuple_item(
                    target,
                    (collection, count),
                    counter,
                    &mut |builder, place| {
                        builder.assign_part(target, place, element);
                    },
                );
            }
        }
    }

    /// Whether the name `target` is an `InOut` parameter, whose value the caller reads after
    /// the call, so it must not keep pointing into text the function frees.
    fn names_in_out_parameter(&self, target: NodeId) -> bool {
        self.target_variable(target).is_some_and(|local| {
            matches!(
                self.body.locals[local.index()].kind,
                LocalKind::Parameter {
                    mode: Mode::InOut,
                    ..
                }
            )
        })
    }

    /// Runs `write` on item number `counter` of the tuple at `tuple`, which has `count` items,
    /// for the loop target `target`: a switch on the counter goes to one block per item, each
    /// writes its item, and each joins the rest of the loop body.
    pub(crate) fn tuple_item(
        &mut self,
        target: NodeId,
        (tuple, count): (&Place, usize),
        counter: Local,
        write: &mut dyn FnMut(&mut Self, Place),
    ) {
        let blocks: Vec<BlockId> = (0..count).map(|_| self.new_block()).collect();
        let otherwise = self.new_block();
        self.terminate(
            TerminatorKind::Switch {
                value: Operand::Copy(Place::from(counter)),
                cases: (0..).zip(blocks.iter().copied()).collect(),
                otherwise,
            },
            target,
        );
        self.start(otherwise);
        // The counter stays below the count, so no other value reaches the switch.
        self.terminate(TerminatorKind::Unreachable, target);
        let mut join = None;
        for (field, block) in (0u32..).zip(blocks) {
            self.start(block);
            let place = tuple.clone().project(Projection::Field(field));
            write(self, place);
            self.jump(&mut join, target);
        }
        self.join(join);
    }

    /// Binds the loop target `target` to the element at `place`, of type `ty`: copies an element
    /// of a copy type into it, and makes each name that would hold a value that is not copied
    /// borrow its part of the element in place, until the loop ends. A target that unpacks
    /// does this for each part, so `for name, mass in species` borrows `name` and copies `mass`.
    pub(crate) fn bind_element(&mut self, target: NodeId, place: Place, ty: Type<'db>) {
        if self.is_copy(ty) {
            return self.assign_part(target, place, ty);
        }
        match (self.tree.kind(target), ty.kind(self.db)) {
            (SyntaxKind::Name, _) => {
                let wanted = self
                    .target_variable(target)
                    .map_or(ty, |variable| self.local_type(variable));
                self.alias(target, place, ty, wanted);
            }
            (SyntaxKind::Tuple | SyntaxKind::List, TypeKind::Tuple(items)) => {
                let parts: Vec<NodeId> = self.tree.children_with(target, Role::Item).collect();
                for ((field, part), &item) in (0u32..).zip(parts).zip(items) {
                    let at = place.clone().project(Projection::Field(field));
                    self.bind_element(part, at, item);
                }
            }
            (SyntaxKind::Tuple | SyntaxKind::List, _) if self.counted_element(ty).is_some() => {
                let element = self.counted_element(ty).unwrap_or(ty);
                let parts: Vec<NodeId> = self.tree.children_with(target, Role::Item).collect();
                self.check_unpacked_length(target, &place, ty, parts.len());
                for (position, part) in (0u64..).zip(parts) {
                    let at = self.element_at(&place, position, part);
                    self.bind_element(part, at, element);
                }
            }
            _ => self.unsupported(target, "this loop target"),
        }
    }

    /// Makes the name `name` borrow the value at `place`, of type `held`, in place: each read of
    /// it reads that place. A name whose variable has a wider type `wanted`, such as `who:
    /// Cat | Dog` given a `Cat` element or capture, borrows a wrapper instead: a temporary of
    /// the wider type that holds the value, as a read-only argument does (roadmap 1.9.367). The
    /// wrapper is never dropped, since the value's owner frees it. Only a value that converts
    /// to `wanted` is wrapped; a name aliased as a type its place does not have would read the
    /// wrong layout, so lowering reports it as a bug instead.
    pub(crate) fn alias(&mut self, name: NodeId, place: Place, held: Type<'db>, wanted: Type<'db>) {
        let Some(&Definition::Local(binding)) = self.definition(name) else {
            return;
        };
        let (place, ty) = if erase(self.db, held) == erase(self.db, wanted) {
            (place, held)
        } else if self.without_none(wanted) == Some(held) || self.without_none(held) == Some(wanted)
        {
            // A union read as the same union with `None`, or, narrowed past `None` after
            // `case None:`, without it, is the same value (roadmap 1.9.305): `None` is the last
            // member, so the others keep their tags and sizes.
            (place, wanted)
        } else if self.converts(held, wanted) {
            let wrapper = self.temporary(wanted, name);
            let value = self.coerce(Operand::Copy(place), held, wanted);
            self.assign(Place::from(wrapper), value, name);
            (Place::from(wrapper), wanted)
        } else {
            let diagnostic = Diagnostic::error(format!(
                "a borrowed value of type `{}` would be read as `{}`, which is a bug in baryon",
                held.display(self.db),
                wanted.display(self.db)
            ))
            .with_primary(self.tree.span(name), "borrowed in place here");
            return self.report(vec![diagnostic]);
        };
        self.aliases.insert(binding, (place, ty));
    }
}
