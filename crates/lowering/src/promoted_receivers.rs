//! The receiver of a method found through embedded fields (decision 0031): `ion.energy()`
//! passes `ion.particle` as `self` when `energy` belongs to the embedded `Particle`, and so does
//! reading its property `ion.mass_number` (roadmap 1.7.37).

use crate::builder::Builder;
use mir::{Argument, Place, Projection};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Mode, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The receiver of the method call `node` when the checker found the method through
    /// embedded fields (decision 0031): the receiver `argument`'s place, stepped into each
    /// embedded field, so `ion.energy()` passes `ion.particle` as `self`, as does the property
    /// read `ion.mass_number`, whose call is the attribute `node` itself. `None` for any other
    /// call, and for a callable field, which reading the field already finds. The checker
    /// rejects a promoted method that takes `self` as `Owned`.
    pub(crate) fn promoted_receiver(
        &mut self,
        argument: NodeId,
        mode: Mode,
        node: NodeId,
    ) -> Option<Argument<'db>> {
        // A property read, `ion.mass_number`, is recorded as a call on the attribute itself
        // (decision 0083), and its path is recorded there (roadmap 1.7.37, card 202).
        let function = if self.tree.kind(node) == SyntaxKind::Attribute {
            node
        } else {
            self.tree.child(node, Role::Function)?
        };
        // A struct field called through `__call__`, `o.acc(8)`, is its own receiver: reading
        // `o.acc` already steps into the embedded field, and stepping again would pass a field
        // of `acc` as `self` (roadmap 1.9.890, Neon's issue #1348).
        if argument == function {
            return None;
        }
        let path = self.typed.promotion(function).to_vec();
        if path.is_empty() {
            return None;
        }
        let project = |base: Place| {
            path.iter().fold(base, |place, &field| {
                place.project(Projection::Field(field))
            })
        };
        Some(match mode {
            Mode::Borrow => Argument::Borrow(project(self.borrow(argument))),
            Mode::InOut => Argument::InOut(project(self.changed_place(argument)?)),
            Mode::Owned => {
                self.unsupported(argument, "moving an embedded field out of its struct");
                return None;
            }
        })
    }

    /// The method `name` of the struct `member`, one of a union's, with the embedded fields its
    /// receiver lies in, outermost first, and the type arguments to call it at: the struct's own
    /// method, or the one the nearest embedded struct has (decision 0031). The checker has
    /// refused a name that two embedded structs of one depth have.
    pub(crate) fn promoted_method(
        &self,
        member: Type<'db>,
        name: &str,
    ) -> Option<(Vec<u32>, Item<'db>, Vec<Type<'db>>)> {
        let mut depth = vec![(Vec::new(), member)];
        while !depth.is_empty() {
            for (path, ty) in &depth {
                if let Some((method, type_arguments)) = self.own_method(*ty, name) {
                    return Some((path.clone(), method, type_arguments));
                }
            }
            depth = depth
                .iter()
                .flat_map(|(path, ty)| {
                    self.embedded(*ty).into_iter().map(|(field, inner)| {
                        (path.iter().copied().chain([field]).collect(), inner)
                    })
                })
                .collect();
        }
        None
    }

    /// The embedded fields of the struct `ty`: each one's position and its type.
    fn embedded(&self, ty: Type<'db>) -> Vec<(u32, Type<'db>)> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return Vec::new();
        };
        let class = Item::new(self.db, self.package, nominal.file, nominal.name);
        let Declaration::Struct { fields, .. } = &self.db.declaration(class).declaration else {
            return Vec::new();
        };
        (0..)
            .zip(fields)
            .zip(self.field_types(class, ty))
            .filter(|((_, field), _)| field.embedded)
            .map(|((position, _), ty)| (position, ty))
            .collect()
    }
}
