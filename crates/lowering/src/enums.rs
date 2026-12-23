//! The name and the value of an enum member, `phase.name` and `phase.value`, which Python calls
//! attributes and Baryon computes: an enum value is only its member's position, so each is chosen
//! by a switch on it (roadmap 1.7.52). A missing key's panic writes `Phase.GAS` the same way.

use crate::builder::Builder;
use crate::enum_values::constant;
use mir::{BlockId, Constant, ConstantValue, Operand, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Nominal, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `node` is `member.name` or `member.value` on an enum value, the attributes the
    /// checker allows there. It names no place, since each is computed.
    pub(crate) fn is_member_read(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Attribute
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| matches!(self.ty(value).kind(self.db), TypeKind::Enum(_)))
    }

    /// `member.name` into `place`, the name the enum value's member has in its class, a `str`; or
    /// `member.value`, what is written after it.
    pub(crate) fn member_read(&mut self, place: &Place, node: NodeId) {
        let Some(value) = self.tree.child(node, Role::Value) else {
            return;
        };
        let ty = self.ty(value);
        let TypeKind::Enum(nominal) = ty.kind(self.db) else {
            return;
        };
        let operand = self.operand(value);
        let member = self.temporary(ty, value);
        self.assign(Place::from(member), Rvalue::Use(operand), value);
        let member = Place::from(member);
        let read = self.tree.child(node, Role::Attribute);
        if read.is_some_and(|attribute| self.text_of(attribute) == "value") {
            return self.member_value(place, &member, nominal, node);
        }
        self.member_name(place, &member, nominal, "", node);
    }

    /// Writes `prefix` and the name of the member at `member`, a value of the enum `nominal`,
    /// into the `str` at `place`.
    pub(crate) fn member_name(
        &mut self,
        place: &Place,
        member: &Place,
        nominal: &Nominal<'db>,
        prefix: &str,
        node: NodeId,
    ) {
        let text_type = Type::new(self.db, TypeKind::Str);
        let item = Item::new(self.db, self.package, nominal.file, nominal.name);
        let Declaration::Enum { variants, .. } = &self.db.declaration(item).declaration else {
            return;
        };
        let names = variants.iter().map(|variant| Constant {
            ty: text_type,
            value: ConstantValue::Str(format!("{prefix}{variant}")),
        });
        self.chosen_constant(place, member, names.collect(), node);
    }

    /// Writes the value of the member at `member`, a value of the enum `nominal`, into `place`.
    fn member_value(
        &mut self,
        place: &Place,
        member: &Place,
        nominal: &Nominal<'db>,
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let item = Item::new(self.db, self.package, nominal.file, nominal.name);
        let Declaration::Enum { values, .. } = &self.db.declaration(item).declaration else {
            return;
        };
        let constants = values.iter().flatten().map(|value| Constant {
            ty,
            value: constant(value),
        });
        self.chosen_constant(place, member, constants.collect(), node);
    }

    /// Writes the one of `constants`, in the members' order, that stands for the member at
    /// `member` into `place`: a switch to one block per member, each storing its constant.
    fn chosen_constant(
        &mut self,
        place: &Place,
        member: &Place,
        constants: Vec<Constant<'db>>,
        node: NodeId,
    ) {
        let blocks: Vec<BlockId> = constants.iter().map(|_| self.new_block()).collect();
        let (otherwise, join) = (self.new_block(), self.new_block());
        self.terminate(
            TerminatorKind::Switch {
                value: Operand::Copy(member.clone()),
                cases: (0..).zip(blocks.iter().copied()).collect(),
                otherwise,
            },
            node,
        );
        self.start(otherwise);
        self.terminate(TerminatorKind::Unreachable, node);
        for (constant, block) in constants.into_iter().zip(blocks) {
            self.start(block);
            self.assign(
                place.clone(),
                Rvalue::Use(Operand::Constant(constant)),
                node,
            );
            self.terminate(TerminatorKind::Goto(join), node);
        }
        self.start(join);
    }
}
