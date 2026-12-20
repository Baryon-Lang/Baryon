//! Unpacking assignment: `a, b = value`, where `value` is a tuple or a rank-1 `Fixed` array,
//! and nested unpacking, `a, (b, c) = value`, where a part is itself such a value.
//!
//! The value is computed once, into a temporary, before any target is assigned, then each target
//! takes its part from left to right, as Python does. So `u, out = out, u` swaps two arrays: the
//! tuple display moves both into the temporary, and each moves out into its new owner, so nothing
//! is copied (see tuple assignment in the reference's values and references chapter).

use crate::builder::Builder;
use mir::{Constant, Local, Place, Projection, Rvalue};
use syntax::{NodeId, Role};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// `a, b, … = value`, with the tuple of targets `targets`.
    pub(crate) fn unpack(&mut self, targets: NodeId, value: NodeId) {
        let ty = self.ty(value);
        if self.parts(ty).is_none() {
            return self.unsupported(value, "unpacking a value that is not a tuple or a `Fixed`");
        }
        let whole = self.temporary(ty, value);
        self.write(Place::from(whole), ty, value);
        // A target that can raise, as `xs[i()]` whose index call declares errors, is lowered
        // after `whole` is marked, so its error drops the parts not yet moved out (issue #927).
        // Any other unpacking marks it after, the order fusion expects.
        if self.raises_while_built(targets) {
            self.drop_later(whole);
            self.unpack_place(targets, &Place::from(whole), ty);
        } else {
            self.unpack_place(targets, &Place::from(whole), ty);
            self.drop_later(whole);
        }
    }

    /// Assigns each part of the value at `source`, of type `ty`, to its target in the tuple of
    /// targets `targets`, from left to right. A target that is itself a tuple unpacks its part
    /// in turn, so `a, (b, c) = e` takes `b` and `c` from the second part of `e`.
    fn unpack_place(&mut self, targets: NodeId, source: &Place, ty: Type<'db>) {
        let names: Vec<NodeId> = self.tree.children_with(targets, Role::Item).collect();
        let Some(parts) = self.parts(ty) else {
            return self.unsupported(
                targets,
                "unpacking a value that is not a tuple or a `Fixed`",
            );
        };
        if parts.len() != names.len() {
            // The checker reports the count; nothing sensible lowers.
            return self.unsupported(targets, "unpacking into a different number of targets");
        }
        for (target, (projection, from)) in names.into_iter().zip(parts) {
            let part = match projection {
                Part::Field(field) => source.clone().project(Projection::Field(field)),
                Part::Element(position) => {
                    let int = self.int_type();
                    let index = self.temporary(int, target);
                    let constant = Constant::integer(int, i128::from(position));
                    self.assign(
                        Place::from(index),
                        Rvalue::Use(mir::Operand::Constant(constant)),
                        target,
                    );
                    source.clone().project(Projection::Index(vec![index]))
                }
            };
            self.assign_part(target, part, from);
        }
    }

    /// Assigns the part of the unpacked value at `source`, of type `from`, to `target`, which
    /// may itself be a tuple of targets. A `for` loop assigns each element this way too.
    pub(crate) fn assign_part(&mut self, target: NodeId, source: Place, from: Type<'db>) {
        if self.tree.kind(target) == syntax::SyntaxKind::Tuple {
            return self.unpack_place(target, &source, from);
        }
        if self.is_dict_subscript(target) {
            return self.dict_part_store(target, source, from);
        }
        let Some((place, to)) = self.target(target) else {
            return;
        };
        let rvalue = self.part_as(source, from, to, target);
        if !self.needs_drop(to) {
            return self.assign(place, rvalue, target);
        }
        let temporary: Local = self.temporary(to, target);
        self.assign(Place::from(temporary), rvalue, target);
        self.replace(place, mir::Operand::Move(Place::from(temporary)), target);
    }

    /// The rvalue that moves the part at `source`, of type `from`, out as a value of type `to`
    /// for the target `target`: a member stored in a generic's `T | None` with `T` fixed to its
    /// union goes into the union first, as an assignment puts it there (roadmap 1.9.881).
    pub(crate) fn part_as(
        &mut self,
        source: Place,
        from: Type<'db>,
        to: Type<'db>,
        target: NodeId,
    ) -> Rvalue<'db> {
        let operand = self.take(source, from);
        let (operand, from) = self.through_union(operand, from, to, target);
        self.coerce(operand, from, to)
    }

    /// Where each part of a value of type `ty` lives, and its type: the fields of a tuple, or
    /// the elements of a rank-1 `Fixed` array. `None` for any other type.
    fn parts(&self, ty: Type<'db>) -> Option<Vec<(Part, Type<'db>)>> {
        match ty.kind(self.db) {
            TypeKind::Tuple(items) => Some(
                (0u32..)
                    .zip(items.iter())
                    .map(|(field, &item)| (Part::Field(field), item))
                    .collect(),
            ),
            TypeKind::Fixed { element, shape } => match shape.lengths() {
                &[length] => Some(
                    (0..length)
                        .map(|position| (Part::Element(position), *element))
                        .collect(),
                ),
                _ => None,
            },
            _ => None,
        }
    }
}

/// Where one part of an unpacked value lives.
#[derive(Clone, Copy)]
enum Part {
    /// A tuple's field, by position.
    Field(u32),
    /// A rank-1 `Fixed` array's element, by position.
    Element(u64),
}
