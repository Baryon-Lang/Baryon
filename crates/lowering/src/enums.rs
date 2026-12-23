//! The name of an enum member, `phase.name`, which Python calls an attribute and Baryon computes:
//! an enum value is only its member's position, so the name is chosen by a switch on it
//! (roadmap 1.7.52). A missing key's panic writes `Phase.GAS` the same way.

use crate::builder::Builder;
use mir::{BlockId, Constant, ConstantValue, Operand, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Nominal, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `node` is `member.name` on an enum value, the one attribute the checker allows
    /// there. It names no place, since the name is computed.
    pub(crate) fn is_enum_name(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Attribute
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| matches!(self.ty(value).kind(self.db), TypeKind::Enum(_)))
    }

    /// `member.name` into `place`: the name the enum value's member has in its class, a `str`.
    pub(crate) fn enum_name(&mut self, place: &Place, node: NodeId) {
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
        self.member_name(place, &Place::from(member), nominal, "", node);
    }

    /// Writes `prefix` and the name of the member at `member`, a value of the enum `nominal`,
    /// into the `str` at `place`: a switch on the value to one block per member, each storing
    /// a constant.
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
        let blocks: Vec<BlockId> = variants.iter().map(|_| self.new_block()).collect();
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
        for (variant, block) in variants.iter().zip(blocks) {
            self.start(block);
            let constant = Constant {
                ty: text_type,
                value: ConstantValue::Str(format!("{prefix}{variant}")),
            };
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
