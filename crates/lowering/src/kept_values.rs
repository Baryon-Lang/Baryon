//! The value a `@cached_property` keeps (decision 0125): `stats.gini` calls the method at
//! the first read only, and every read names the kept value where it is.
//!
//! The struct has a slot for each, after its own fields: a `list[list[T]]` of one inner list,
//! empty until the first read. A read tests the inner list, calls the method and offers its value
//! when the list is empty, and then names the list's one element. Several threads may offer a
//! value; the slot keeps the first, and each of the others drops its own.
//!
//! A struct that changes empties its slots, so a kept value is never out of date. Once a body is
//! built, [`Builder::empty_changed_slots`] finds each write to a part of such a struct, an
//! assignment, a call's result or an `InOut` argument, and empties the slots right after it. The
//! checker counts a kept value as its whole struct, so no borrow of one is alive there.

use crate::builder::Builder;
use mir::{
    Argument, BasicBlock, BlockId, Builtin, Callee, Constant, LocalKind, Operand, Place,
    Projection, Rvalue, Statement, StatementKind, Terminator, TerminatorKind,
};
use source::Span;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `node` reads a `@cached_property`.
    pub(crate) fn is_kept_read(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Attribute && self.slot_read(node).is_some()
    }

    /// The method the attribute `node` calls and the position of its slot among the fields of
    /// the struct that defines it, when it is a `@cached_property`.
    fn slot_read(&self, node: NodeId) -> Option<(Item<'db>, u32)> {
        let types::Callee::Method(item) = self.typed.call(node)?.callee else {
            return None;
        };
        let (_, class) =
            crate::definition(self.db.parse(item.file(self.db)).tree(), item.name(self.db))?;
        let file = item.file(self.db);
        let tree = self.db.parse(file).tree();
        let class = tree.child(class?, Role::Name)?;
        let name = format!(
            "{}()",
            tree.text(item.name(self.db), file.source(self.db).text())
        );
        let position = self
            .fields((file, class))?
            .iter()
            .position(|field| field.kept && field.name == name)?;
        Some((item, u32::try_from(position).ok()?))
    }

    /// The place of the kept value the attribute `node` reads, after code that computes and
    /// keeps it when no read has yet.
    pub(crate) fn kept_value(&mut self, node: NodeId) -> Option<Place> {
        let (_, slot) = self.slot_read(node)?;
        let receiver = self.tree.child(node, Role::Value)?;
        let mut holder = self.borrow(receiver);
        for &step in self.typed.promotion(node) {
            holder = holder.project(Projection::Field(step));
        }
        let ty = self.ty(node);
        let list = Type::new(self.db, TypeKind::List(ty));
        let int = self.int_type();
        let zero = self.temporary(int, node);
        let first = Rvalue::Use(Operand::Constant(Constant::integer(int, 0)));
        self.assign(Place::from(zero), first, node);
        let inner = holder
            .clone()
            .project(Projection::Field(slot))
            .project(Projection::Index(vec![zero]));
        let filled = self.temporary(self.boolean_type(), node);
        let argument = vec![Argument::Borrow(inner.clone())];
        self.call_builtin(Builtin::KeptFilled, argument, Place::from(filled), node);
        let (compute, done) = (self.new_block(), self.new_block());
        self.terminate(
            TerminatorKind::Branch {
                condition: Operand::Copy(Place::from(filled)),
                then: done,
                otherwise: compute,
            },
            node,
        );
        self.start(compute);
        self.enter();
        // The call reads the struct from the place found here, so it is computed once.
        let whole = crate::evaluation_order::Evaluated::Place(self.receiver_place(&holder, node));
        let earlier = self.evaluated.insert(receiver, whole);
        let value = self.temporary(ty, node);
        self.call(Place::from(value), node);
        match earlier {
            Some(earlier) => self.evaluated.insert(receiver, earlier),
            None => self.evaluated.remove(&receiver),
        };
        let offered = self.temporary(list, node);
        let operand = self.take(Place::from(value), ty);
        self.assign(
            Place::from(offered),
            Rvalue::Aggregate(list, vec![operand]),
            node,
        );
        let refused = self.temporary(list, node);
        let arguments = vec![
            Argument::Borrow(inner.clone()),
            Argument::Owned(Operand::Move(Place::from(offered))),
        ];
        self.call_builtin(Builtin::KeptFill, arguments, Place::from(refused), node);
        self.push(StatementKind::Drop(Place::from(refused)), node);
        self.leave(node);
        self.terminate(TerminatorKind::Goto(done), node);
        self.start(done);
        Some(inner.project(Projection::Index(vec![zero])))
    }

    /// The place the receiver of the property read `node` names: `holder` without the embedded
    /// fields the property was found through, which the call steps through itself.
    fn receiver_place(&self, holder: &Place, node: NodeId) -> Place {
        let mut place = holder.clone();
        let steps = self.typed.promotion(node).len();
        place.projections.truncate(place.projections.len() - steps);
        place
    }

    /// An empty slot for each `@cached_property` of the struct `ty`, to build one with.
    pub(crate) fn empty_slots(&mut self, ty: Type<'db>, node: NodeId) -> Vec<Operand<'db>> {
        let slots: Vec<Type<'db>> = self.slots(ty).into_iter().map(|(_, slot)| slot).collect();
        slots
            .into_iter()
            .filter_map(|slot| {
                let &TypeKind::List(inner) = slot.kind(self.db) else {
                    return None;
                };
                let [empty, held] = [inner, slot].map(|ty| self.temporary(ty, node));
                self.assign(
                    Place::from(empty),
                    Rvalue::Aggregate(inner, Vec::new()),
                    node,
                );
                let one = vec![Operand::Move(Place::from(empty))];
                self.assign(Place::from(held), Rvalue::Aggregate(slot, one), node);
                Some(Operand::Move(Place::from(held)))
            })
            .collect()
    }

    /// The position and the type of each slot of the struct `ty`; none for any other type.
    fn slots(&self, ty: Type<'db>) -> Vec<(u32, Type<'db>)> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return Vec::new();
        };
        let item = Item::new(self.db, self.package, nominal.file, nominal.name);
        let Declaration::Struct { fields, .. } = &self.db.declaration(item).declaration else {
            return Vec::new();
        };
        if !fields.iter().any(|field| field.kept) {
            return Vec::new();
        }
        let types = self.field_types(item, ty);
        (0_u32..)
            .zip(fields.iter().zip(types))
            .filter(|(_, (field, _))| field.kept)
            .map(|(position, (_, ty))| (position, ty))
            .collect()
    }

    /// The slots that a write to `place` makes out of date: those of each struct it goes into
    /// a field of. A slot itself and a whole struct written at once leave none.
    fn changed_slots(&self, place: &Place) -> Vec<(Place, Type<'db>)> {
        let mut found = Vec::new();
        let mut ty = self.local_type(place.local);
        let mut reached = Place::from(place.local);
        for projection in &place.projections {
            let next = match (projection, ty.kind(self.db)) {
                (&Projection::Field(field), TypeKind::Struct(nominal)) => {
                    let slots = self.slots(ty);
                    if !slots.iter().any(|&(position, _)| position == field) {
                        found.extend(slots.into_iter().map(|(position, slot)| {
                            (reached.clone().project(Projection::Field(position)), slot)
                        }));
                    }
                    let item = Item::new(self.db, self.package, nominal.file, nominal.name);
                    self.field_types(item, ty).get(field as usize).copied()
                }
                (&Projection::Field(field), TypeKind::Tuple(items)) => {
                    items.get(field as usize).copied()
                }
                (
                    Projection::Index(_),
                    TypeKind::List(element)
                    | TypeKind::Array { element, .. }
                    | TypeKind::Fixed { element, .. },
                ) => Some(*element),
                // An entry of a dict is its key and its value.
                (Projection::Index(_), &TypeKind::Dict { key, value }) => {
                    Some(Type::new(self.db, TypeKind::Tuple(vec![key, value])))
                }
                // A view has the elements of what it shows, and the next step is to one of them.
                (Projection::Slice(_) | Projection::Transpose(_) | Projection::Reshape(_), _) => {
                    Some(ty)
                }
                (Projection::Value, TypeKind::Optional(value)) => Some(*value),
                (&Projection::Error(error), TypeKind::Fallible { errors, .. }) => {
                    errors.get(error as usize).copied()
                }
                (&Projection::Member(member), TypeKind::Union(members)) => {
                    members.get(member as usize).copied()
                }
                // Part of a number, or a column of a frame: no struct is below them.
                _ => None,
            };
            let Some(next) = next else { break };
            ty = next;
            reached = reached.project(projection.clone());
        }
        found
    }

    /// Empties the slots of each struct the body changes a part of, right after the change.
    pub(crate) fn empty_changed_slots(&mut self) {
        let mut index = 0;
        while index < self.body.blocks.len() {
            let block = BlockId::new(index);
            index += 1;
            let mut written = self.body.blocks[block.index()]
                .statements
                .iter()
                .enumerate();
            let first = written.find_map(|(position, statement)| {
                let (StatementKind::Assign(place, _) | StatementKind::Accumulate { place, .. }) =
                    &statement.kind
                else {
                    return None;
                };
                let slots = self.changed_slots(place);
                (!slots.is_empty()).then_some((position, slots, statement.span))
            });
            if let Some((position, slots, span)) = first {
                // The rest of the block goes after the emptying, and is looked at in its turn.
                let rest = self.body.blocks[block.index()]
                    .statements
                    .split_off(position + 1);
                let terminator = self.body.blocks[block.index()].terminator.clone();
                self.body.blocks.push(BasicBlock {
                    statements: rest,
                    terminator,
                });
                let after = BlockId::new(self.body.blocks.len() - 1);
                self.empty_in(block, slots, after, span);
                continue;
            }
            let Terminator { kind, span } = self.body.blocks[block.index()].terminator.clone();
            let TerminatorKind::Call {
                callee,
                arguments,
                destination,
                target,
                error,
            } = kind
            else {
                continue;
            };
            let mut changed = Vec::new();
            for argument in &arguments {
                if let Argument::InOut(place) = argument {
                    changed.extend(self.changed_slots(place));
                }
            }
            // A call that raises may have changed its `InOut` arguments before.
            let error = error.map(|mut edge| {
                if !changed.is_empty() {
                    edge.target = self.emptied_before(changed.clone(), edge.target, span);
                }
                edge
            });
            changed.extend(self.changed_slots(&destination));
            if changed.is_empty() {
                continue;
            }
            let target = self.emptied_before(changed, target, span);
            self.body.blocks[block.index()].terminator.kind = TerminatorKind::Call {
                callee,
                arguments,
                destination,
                target,
                error,
            };
        }
    }

    /// A new block that empties `slots` and goes to `target`.
    fn emptied_before(
        &mut self,
        slots: Vec<(Place, Type<'db>)>,
        target: BlockId,
        span: Span,
    ) -> BlockId {
        let block = self.body.push_block(Terminator {
            kind: TerminatorKind::Unreachable,
            span,
        });
        self.empty_in(block, slots, target, span);
        block
    }

    /// Ends `block` with the emptying of `slots`, and goes to `target`.
    fn empty_in(
        &mut self,
        mut block: BlockId,
        slots: Vec<(Place, Type<'db>)>,
        target: BlockId,
        span: Span,
    ) {
        let int = self.int_type();
        for (slot, ty) in slots {
            let &TypeKind::List(inner) = ty.kind(self.db) else {
                continue;
            };
            let zero = self.body.push_local(int, LocalKind::Temporary, span);
            let removed = self.body.push_local(inner, LocalKind::Temporary, span);
            let first = Rvalue::Use(Operand::Constant(Constant::integer(int, 0)));
            let statement = StatementKind::Assign(Place::from(zero), first);
            self.body.blocks[block.index()].statements.push(Statement {
                kind: statement,
                span,
            });
            let next = self.body.push_block(Terminator {
                kind: TerminatorKind::Unreachable,
                span,
            });
            self.body.blocks[block.index()].terminator = Terminator {
                kind: TerminatorKind::Call {
                    callee: Callee::Builtin(Builtin::KeptEmpty),
                    arguments: vec![Argument::Borrow(
                        slot.project(Projection::Index(vec![zero])),
                    )],
                    destination: Place::from(removed),
                    target: next,
                    error: None,
                },
                span,
            };
            self.body.blocks[next.index()].statements.push(Statement {
                kind: StatementKind::Drop(Place::from(removed)),
                span,
            });
            block = next;
        }
        self.body.blocks[block.index()].terminator = Terminator {
            kind: TerminatorKind::Goto(target),
            span,
        };
    }
}
