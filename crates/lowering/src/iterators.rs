//! `for` loops over Python's iterator built-ins: `enumerate`, `zip` and `reversed`, alone or
//! inside each other, as in `for i, (x, y) in enumerate(zip(xs, reversed(ys)))`. The `loops`
//! module sends a `for` statement here, and the `comprehensions` module each clause of a
//! comprehension, when the iterator is a call of one of them.
//!
//! Each call becomes a [`Walk`]: what to read on each pass. There is no iterator object at run
//! time. The loop keeps one counter from zero, runs as many passes as its shortest sequence has
//! elements, and each pass reads every sequence at the counter: `zip` stops at the shortest
//! sequence, as in Python. `reversed` reads at `length - 1 - counter` instead, so it costs
//! nothing beyond the subtraction and never copies its sequence. `enumerate`'s count is
//! `start + counter`.
//!
//! The sequences are what a plain `for` loops over (the `collections` module): rank-1 arrays,
//! lists, tuples whose items have one type, `str`s and structs with a length and an index, plus
//! `range`. Each is computed once, before the loop, in the order written, and borrowed for the
//! loop. An element that is not copied, such as a `str` in a list, is borrowed in place as in a
//! plain loop, so the same rule holds: its variable may be used only inside the loops that bind
//! it.
//! A `str` is read forward one character at a time, so `reversed` of a `str` reads the turned
//! text `text[::-1]`, built once before the loop.
//! The walk of `range` is built in the `range_walks` module.

use crate::builder::Builder;
use crate::class_loops::ClassWalk;
use crate::collections::Elements;
use crate::frame_group_loops::GroupWalk;
use crate::frame_rows::Rows;
use crate::loops::Pass;
use crate::range_walks::Stride;
use database::Definition;
use mir::{
    Argument, BinaryOperator, Builtin, Check, Constant, ConstantValue, Local, Operand, Place,
    Projection, Rvalue, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// The panic of `zip(…, strict=True)` over sequences that do not have one length.
const UNEQUAL: &str = "the arguments of `zip` with `strict=True` have different lengths";

/// What one sequence of a loop reads on each pass.
pub(crate) enum Walk<'db> {
    /// The elements of an array, a list, a tuple or a `str`, borrowed at `collection`.
    Elements {
        /// The borrowed collection.
        collection: Place,
        /// How its elements are reached.
        elements: Elements,
        /// The type of one element.
        element: Type<'db>,
        /// The local holding the number of elements.
        length: Local,
        /// Whether the walk runs from the last element to the first.
        reversed: bool,
    },
    /// The elements of a struct with a length and an index (the `class_loops` module), walked
    /// from the last to the first when the flag is set.
    Class(ClassWalk<'db>, bool),
    /// The numbers of `range(first, …, step)`, `length` of them, of type `ty`.
    Range {
        /// The first number.
        first: Local,
        /// The step between numbers.
        step: Stride,
        /// The local holding how many numbers the range has.
        length: Local,
        /// Whether the walk runs from the last number to the first.
        reversed: bool,
        /// The integer type of the numbers.
        ty: Type<'db>,
    },
    /// `enumerate`'s count, `start + counter`, which never ends on its own.
    Count {
        /// The local holding the count of the first pass.
        start: Local,
    },
    /// `enumerate` or `zip`: one tuple whose items are the parts' values.
    Group(Vec<Walk<'db>>),
    /// The rows of `df.itertuples()`, walked from the last to the first when the flag is set.
    Rows(Rows<'db>, bool),
    /// The groups of `df.groupby(...)`, each a key and a new frame of the group's rows.
    Groups(GroupWalk<'db>),
}

impl<'db> Builder<'db> {
    /// Whether `iterator` is a call of `enumerate`, `zip` or `reversed`, which
    /// [`Self::iterator_loop`] lowers.
    pub(crate) fn is_iterator_call(&self, iterator: NodeId) -> bool {
        matches!(
            self.builtin_called(iterator),
            Some("enumerate" | "zip" | "reversed")
        ) || self.itertuples_frame(iterator).is_some()
            || self.grouping_frame(iterator).is_some()
    }

    /// `for target in iterator: body` where `iterator` calls `enumerate`, `zip` or `reversed`
    /// (the module documentation). `statement` is the `for` statement or the comprehension
    /// clause, and `pass` runs its body.
    ///
    /// Cost: one pass per element of the shortest sequence, each a few integer operations per
    /// sequence beyond reading its element.
    pub(crate) fn iterator_loop(
        &mut self,
        statement: NodeId,
        target: NodeId,
        iterator: NodeId,
        pass: Pass<'_, 'db>,
    ) {
        let Some(walk) = self.walk(iterator, false) else {
            return;
        };
        // A row of `df.itertuples()` is a new value on each pass, which the checker lets the
        // variable own, change, move and assign (roadmap 1.9.1072), so it moves in; any other
        // element that is not copied is borrowed in place.
        let owned = matches!(walk, Walk::Rows(..));
        let bind = &mut |builder: &mut Self, place, ty| {
            if owned {
                builder.assign_part(target, place, ty);
            } else {
                builder.bind_element(target, place, ty);
            }
        };
        self.walk_loop((statement, target, iterator), &walk, bind, pass);
    }

    /// A loop for `statement` over what `walk`, built from `iterator`, reads: each pass runs
    /// `bind` with the place of the element and its type, then `pass`. `target` is the node an
    /// error in reading an element points at.
    pub(crate) fn walk_loop(
        &mut self,
        (statement, target, iterator): (NodeId, NodeId, NodeId),
        walk: &Walk<'db>,
        bind: &mut dyn FnMut(&mut Self, Place, Type<'db>),
        pass: Pass<'_, 'db>,
    ) {
        let ty = self.walk_type(walk);
        let mut lengths = Vec::new();
        Self::walk_lengths(walk, &mut lengths);
        let Some(limit) = self.shortest(&lengths, iterator) else {
            return;
        };
        let bind = &mut |builder: &mut Self, counter| {
            let place = builder.walk_element(walk, counter, target);
            bind(builder, place, ty);
        };
        self.counted_loop(statement, (iterator, limit), bind, pass);
    }

    /// The name of the built-in that `node` calls, or `None` when it calls none.
    pub(crate) fn builtin_called(&self, node: NodeId) -> Option<&'static str> {
        if self.tree.kind(node) != SyntaxKind::Call {
            return None;
        }
        match self.definition(self.tree.child(node, Role::Function)?)? {
            Definition::Builtin(name) => Some(name),
            _ => None,
        }
    }

    /// The positional arguments of the call `node`, in order, and its keyword arguments, each
    /// name with its value.
    pub(crate) fn call_arguments(&self, node: NodeId) -> (Vec<NodeId>, Vec<(&'db str, NodeId)>) {
        let (mut positional, mut keywords) = (Vec::new(), Vec::new());
        let items = self
            .tree
            .child(node, Role::Arguments)
            .into_iter()
            .flat_map(|list| self.tree.children_with(list, Role::Item));
        for item in items {
            if self.tree.kind(item) != SyntaxKind::Keyword {
                positional.push(item);
            } else if let (Some(name), Some(value)) = (
                self.tree.child(item, Role::Name),
                self.tree.child(item, Role::Value),
            ) {
                keywords.push((self.text_of(name), value));
            }
        }
        (positional, keywords)
    }

    /// The walk of the sequence `node`, read backward when `reversed`, after computing and
    /// borrowing what it reads. `None` after an error.
    pub(crate) fn walk(&mut self, node: NodeId, reversed: bool) -> Option<Walk<'db>> {
        if let Some(rows) = self.rows(node) {
            return Some(Walk::Rows(rows, reversed));
        }
        if self.grouping_frame(node).is_some() {
            return self.group_walk(node).map(Walk::Groups);
        }
        let builtin = self.builtin_called(node);
        let (positional, keywords) = self.call_arguments(node);
        match builtin {
            Some("enumerate") => {
                let (&sequence, rest) = positional.split_first()?;
                let walk = self.walk(sequence, false)?;
                let int = self.int_type();
                let start = self.temporary(int, node);
                let given = rest
                    .first()
                    .copied()
                    .or_else(|| keywords.first().map(|&(_, value)| value));
                match given {
                    Some(value) => self.write(Place::from(start), int, value),
                    None => self.assign(
                        Place::from(start),
                        Rvalue::Use(Operand::Constant(Constant::integer(int, 0))),
                        node,
                    ),
                }
                Some(Walk::Group(vec![Walk::Count { start }, walk]))
            }
            Some("zip") if !positional.is_empty() => {
                let parts = positional
                    .into_iter()
                    .map(|sequence| self.walk(sequence, false))
                    .collect::<Option<Vec<_>>>()?;
                if keywords
                    .iter()
                    .any(|&(_, value)| self.text_of(value) == "True")
                {
                    self.equal_lengths(&parts, node);
                }
                Some(Walk::Group(parts))
            }
            Some("reversed") => self.walk(*positional.first()?, !reversed),
            Some("range") => self.range_walk(node, reversed),
            Some("zip" | "prange" | "simd") => {
                self.unsupported(
                    node,
                    "this iterator inside `enumerate`, `zip` or `reversed`",
                );
                None
            }
            _ if matches!(
                self.ty(node).kind(self.db),
                TypeKind::Struct(_) | TypeKind::Parameter { .. }
            ) =>
            {
                match self.class_walk(node, node) {
                    Some(walk) => Some(Walk::Class(self.kept_walk(walk), reversed)),
                    None => self.elements_walk(node, reversed),
                }
            }
            _ => self.elements_walk(node, reversed),
        }
    }

    /// `left operator right` of two locals of type `ty`, into a new temporary.
    pub(crate) fn binary_locals(
        &mut self,
        operator: BinaryOperator,
        (left, right): (Local, Local),
        ty: Type<'db>,
        node: NodeId,
    ) -> Local {
        let result = self.temporary(ty, node);
        self.assign(
            Place::from(result),
            Rvalue::Binary(
                operator,
                Operand::Copy(Place::from(left)),
                Operand::Copy(Place::from(right)),
            ),
            node,
        );
        result
    }

    /// The walk of the collection `node`, computed once and borrowed, as a plain `for` loop
    /// over it is. `None` after an error.
    fn elements_walk(&mut self, node: NodeId, reversed: bool) -> Option<Walk<'db>> {
        let ty = self.ty(node);
        let gaps = self.optional_array_element(node);
        let element = match ty.kind(self.db) {
            _ if self.is_text_array(node) => Type::new(self.db, TypeKind::Str),
            _ if gaps.is_some() => self.ty_or(gaps),
            TypeKind::Array { element, rank: 1 } | TypeKind::List(element) => *element,
            TypeKind::Fixed { element, shape } if shape.rank() == 1 => *element,
            TypeKind::Tuple(items) if !items.is_empty() => items[0],
            TypeKind::Str => ty,
            _ => {
                self.unsupported(node, "`for` loops over values of this type");
                return None;
            }
        };
        let mut collection = self.borrow(node);
        // The characters of a `str` are found one after another, so its last cannot be read
        // first: the loop reads a turned copy forward instead.
        let turned = reversed && matches!(ty.kind(self.db), TypeKind::Str);
        if turned {
            collection = self.turned_text(&collection, node);
        }
        let (length, elements) = self.loop_elements(&collection, ty, node);
        let count = self.temporary(self.int_type(), node);
        self.assign(Place::from(count), Rvalue::Use(length), node);
        Some(Walk::Elements {
            collection,
            elements,
            element,
            length: count,
            reversed: reversed && !turned,
        })
    }

    /// The type of the value `walk` gives on each pass: a tuple for `enumerate` and `zip`.
    fn walk_type(&self, walk: &Walk<'db>) -> Type<'db> {
        match walk {
            Walk::Elements { element, .. } => *element,
            Walk::Class(walk, _) => walk.element,
            Walk::Range { ty, .. } => *ty,
            Walk::Count { .. } => self.int_type(),
            Walk::Rows(rows, _) => rows.row,
            Walk::Groups(groups) => groups.element,
            Walk::Group(parts) => {
                let items = parts.iter().map(|part| self.walk_type(part)).collect();
                Type::new(self.db, TypeKind::Tuple(items))
            }
        }
    }

    /// Adds to `lengths` the local holding the length of each sequence in `walk` that ends.
    fn walk_lengths(walk: &Walk<'db>, lengths: &mut Vec<Local>) {
        match walk {
            Walk::Elements { length, .. } | Walk::Range { length, .. } => lengths.push(*length),
            Walk::Class(walk, _) => lengths.push(walk.length),
            Walk::Count { .. } => {}
            Walk::Rows(rows, _) => lengths.push(rows.length),
            Walk::Groups(groups) => lengths.push(groups.length),
            Walk::Group(parts) => {
                for part in parts {
                    Self::walk_lengths(part, lengths);
                }
            }
        }
    }

    /// A new local holding the smallest of `lengths`; `None` for none.
    fn shortest(&mut self, lengths: &[Local], node: NodeId) -> Option<Local> {
        let (&first, rest) = lengths.split_first()?;
        let limit = self.temporary(self.int_type(), node);
        self.assign(
            Place::from(limit),
            Rvalue::Use(Operand::Copy(Place::from(first))),
            node,
        );
        for &length in rest {
            self.lower_limit(limit, length, node);
        }
        Some(limit)
    }

    /// Panics unless the sequences `parts` read, the arguments of `zip(…, strict=True)` at
    /// `node`, have one length. Cost: a comparison for each before the loop, and nothing in it.
    fn equal_lengths(&mut self, parts: &[Walk<'db>], node: NodeId) {
        let mut first = None;
        for part in parts {
            let mut lengths = Vec::new();
            Self::walk_lengths(part, &mut lengths);
            let Some(length) = self.shortest(&lengths, node) else {
                continue;
            };
            let Some(first) = first else {
                first = Some(length);
                continue;
            };
            let equal = self.temporary(self.boolean_type(), node);
            self.assign(
                Place::from(equal),
                Rvalue::Binary(
                    BinaryOperator::Equal,
                    Operand::Copy(Place::from(first)),
                    Operand::Copy(Place::from(length)),
                ),
                node,
            );
            let message = Constant {
                ty: Type::new(self.db, TypeKind::Str),
                value: ConstantValue::Str(UNEQUAL.to_owned()),
            };
            self.then(node, |target| TerminatorKind::Assert {
                condition: Operand::Copy(Place::from(equal)),
                check: Check::Assertion {
                    message: Some(Operand::Constant(message)),
                },
                target,
            });
        }
    }

    /// Lowers the `i64` at `limit` to the one at `length` when that is smaller.
    fn lower_limit(&mut self, limit: Local, length: Local, node: NodeId) {
        let shorter = self.temporary(self.boolean_type(), node);
        self.assign(
            Place::from(shorter),
            Rvalue::Binary(
                BinaryOperator::Less,
                Operand::Copy(Place::from(length)),
                Operand::Copy(Place::from(limit)),
            ),
            node,
        );
        let (lower, join) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(shorter)), (lower, join), node);
        self.start(lower);
        self.assign(
            Place::from(limit),
            Rvalue::Use(Operand::Copy(Place::from(length))),
            node,
        );
        self.jump(&mut Some(join), node);
        self.start(join);
    }

    /// The position `walk` reads on the pass at `counter`: the counter itself, or
    /// `length - 1 - counter` when it runs backward.
    fn position(
        &mut self,
        counter: Local,
        (length, reversed): (Local, bool),
        node: NodeId,
    ) -> Local {
        if !reversed {
            return counter;
        }
        let int = self.int_type();
        let last = self.temporary(int, node);
        self.assign(
            Place::from(last),
            Rvalue::Binary(
                BinaryOperator::Subtract,
                Operand::Copy(Place::from(length)),
                Operand::Constant(Constant::integer(int, 1)),
            ),
            node,
        );
        self.binary_locals(BinaryOperator::Subtract, (last, counter), int, node)
    }

    /// The place holding the value of `walk` on the pass at `counter`, for the loop target
    /// `target`. An array's or list's element is read in place; every other value is written
    /// to a temporary first, and a value that is not copied is copied bit for bit into one that
    /// is never dropped, so the loop variable borrows it as a plain loop's does.
    fn walk_element(&mut self, walk: &Walk<'db>, counter: Local, target: NodeId) -> Place {
        match walk {
            Walk::Elements {
                collection,
                elements,
                element,
                length,
                reversed,
            } => {
                let at = self.position(counter, (*length, *reversed), target);
                match elements {
                    Elements::Indexed => collection.clone().project(Projection::Index(vec![at])),
                    Elements::TextArray => self.text_array_element(collection, at, target),
                    Elements::Optional => {
                        self.optional_loop_element(collection, at, *element, target)
                    }
                    Elements::Tuple(count) => {
                        let item = self.temporary(*element, target);
                        self.tuple_item(target, (collection, *count), at, &mut |builder, place| {
                            builder.assign(
                                Place::from(item),
                                Rvalue::Use(Operand::Copy(place)),
                                target,
                            );
                        });
                        Place::from(item)
                    }
                    Elements::Text(cursor) => {
                        let character = self.temporary(*element, target);
                        self.text_call(
                            Place::from(character),
                            Builtin::CharacterStr,
                            vec![
                                Argument::Borrow(collection.clone()),
                                Argument::InOut(Place::from(*cursor)),
                            ],
                            target,
                        );
                        self.characters.insert(character);
                        Place::from(character)
                    }
                }
            }
            Walk::Class(walk, reversed) => {
                let at = self.position(counter, (walk.length, *reversed), target);
                self.walked_element(walk, at)
            }
            Walk::Range {
                first,
                step,
                length,
                reversed,
                ty,
            } => {
                let at = self.position(counter, (*length, *reversed), target);
                self.range_element(at, *first, *step, *ty, target)
            }
            Walk::Count { start } => {
                // The caller chose `start`, so the sum can overflow and is checked as a `+` in
                // the program is (decision 0030, roadmap 1.9.1375).
                let int = self.int_type();
                let count = Place::from(self.temporary(int, target));
                let terms = (
                    Operand::Copy(Place::from(*start)),
                    Operand::Copy(Place::from(counter)),
                );
                self.arithmetic(count.clone(), BinaryOperator::Add, terms, int, target);
                count
            }
            Walk::Rows(rows, reversed) => {
                let at = self.position(counter, (rows.length, *reversed), target);
                self.row_at(rows, at, target)
            }
            Walk::Groups(groups) => self.group_at(groups, counter, target),
            Walk::Group(parts) => {
                let places: Vec<Place> = parts
                    .iter()
                    .map(|part| self.walk_element(part, counter, target))
                    .collect();
                let ty = self.walk_type(walk);
                let tuple = self.temporary(ty, target);
                if places
                    .iter()
                    .any(|part| self.characters.contains(&part.local))
                {
                    self.characters.insert(tuple);
                }
                let operands = places.into_iter().map(Operand::Copy).collect();
                self.assign(Place::from(tuple), Rvalue::Aggregate(ty, operands), target);
                Place::from(tuple)
            }
        }
    }
}
