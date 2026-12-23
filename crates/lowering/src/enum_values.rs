//! An enum member's `value`, `phase.value`, and the member a value belongs to, `Phase(2)`
//! (roadmap 1.7.52).
//!
//! The values are known when the program is compiled, so neither keeps a table: `value` is a
//! switch on the member to a constant, as `name` is, and `Phase(2)` is a switch on the integer,
//! or one comparison a member for another type. A value no member has raises the `ValueError` a
//! function of `<std>/enum.byn` builds.

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, BlockId, Callee, Constant, ConstantValue, Operand, Place, Rvalue,
    TerminatorKind,
};
use syntax::NodeId;
use types::{Declaration, Item, MemberValue, Primitive, Type, TypeKind, Value};

/// The constant `value`.
pub(crate) fn constant(value: &MemberValue) -> ConstantValue {
    match value {
        MemberValue::Number(Value::Integer(value)) => ConstantValue::Integer((*value).into()),
        MemberValue::Number(Value::Float(bits)) => ConstantValue::Float(*bits),
        MemberValue::Bool(value) => ConstantValue::Bool(*value),
        MemberValue::Text(text) => ConstantValue::Str(text.clone()),
    }
}

impl<'db> Builder<'db> {
    /// The call `node`, `Phase(argument)`, into `place`: the member with that value.
    pub(crate) fn member_of_value(&mut self, place: &Place, argument: NodeId, node: NodeId) {
        let member = self.ty(node);
        let TypeKind::Enum(nominal) = member.kind(self.db) else {
            return self.unsupported(node, "this call");
        };
        let item = Item::new(self.db, self.package, nominal.file, nominal.name);
        let Declaration::Enum { values, .. } = &self.db.declaration(item).declaration else {
            return;
        };
        let values: Vec<ConstantValue> = values.iter().flatten().map(constant).collect();
        let Some(ty) = values.first().map(|value| self.value_type(value)) else {
            return self.unsupported(node, "this call");
        };
        let given = self.borrow_as(argument, ty);
        let blocks: Vec<BlockId> = values.iter().map(|_| self.new_block()).collect();
        let (missing, join) = (self.new_block(), self.new_block());
        self.find_value(&given, (&values, ty), (&blocks, missing), node);
        for (position, block) in (0..).zip(blocks) {
            self.start(block);
            let constant = Constant::integer(member, position);
            let found = Rvalue::Use(Operand::Constant(constant));
            self.assign(place.clone(), found, node);
            self.terminate(TerminatorKind::Goto(join), node);
        }
        self.start(missing);
        let class = self.db.parse(nominal.file).tree();
        let class = class.text(nominal.name, nominal.file.source(self.db).text());
        self.no_member(given, ty, class, node);
        self.start(join);
    }

    /// The type of the enum value `value` as a program reads it.
    fn value_type(&self, value: &ConstantValue) -> Type<'db> {
        match value {
            ConstantValue::Str(_) => Type::new(self.db, TypeKind::Str),
            ConstantValue::Bool(_) => self.boolean_type(),
            ConstantValue::Float(_) => self.float_type(),
            _ => self.int_type(),
        }
    }

    /// Goes to the block of the first of `values`, of type `ty`, that the value at `given`
    /// equals, or to `missing` when none does.
    fn find_value(
        &mut self,
        given: &Place,
        (values, ty): (&[ConstantValue], Type<'db>),
        (blocks, missing): (&[BlockId], BlockId),
        node: NodeId,
    ) {
        if ty == self.int_type() {
            let cases = values.iter().zip(blocks).filter_map(|(value, &block)| {
                let &ConstantValue::Integer(value) = value else {
                    return None;
                };
                Some((value, block))
            });
            let switch = TerminatorKind::Switch {
                value: Operand::Copy(given.clone()),
                cases: cases.collect(),
                otherwise: missing,
            };
            return self.terminate(switch, node);
        }
        for (value, &block) in values.iter().zip(blocks) {
            let constant = Operand::Constant(Constant {
                ty,
                value: value.clone(),
            });
            let equal = Place::from(self.temporary(self.boolean_type(), node));
            if matches!(ty.kind(self.db), TypeKind::Str) {
                let text = Place::from(self.temporary(ty, node));
                self.assign(text.clone(), Rvalue::Use(constant), node);
                let both = vec![Argument::Borrow(given.clone()), Argument::Borrow(text)];
                self.text_equal(equal.clone(), both, node);
            } else {
                let given = Operand::Copy(given.clone());
                let test = Rvalue::Binary(BinaryOperator::Equal, given, constant);
                self.assign(equal.clone(), test, node);
            }
            let next = self.new_block();
            self.branch(Operand::Copy(equal), (block, next), node);
            self.start(next);
        }
        self.terminate(TerminatorKind::Goto(missing), node);
    }

    /// Raises the `ValueError` of the call `node` for the value at `given`, of type `ty`, which no
    /// member of the enum called `class` has.
    fn no_member(&mut self, given: Place, ty: Type<'db>, class: &str, node: NodeId) {
        let function = match ty.kind(self.db) {
            TypeKind::Str => "_no_text",
            TypeKind::Primitive(Primitive::Bool) => "_no_bool",
            TypeKind::Primitive(Primitive::Float(_)) => "_no_float",
            _ => "_no_integer",
        };
        let Some(item) = self.library_item("enum", function) else {
            return self.unsupported(node, "an enum lookup without the standard library");
        };
        let text = Type::new(self.db, TypeKind::Str);
        let name = Place::from(self.temporary(text, node));
        let constant = Operand::Constant(Constant {
            ty: text,
            value: ConstantValue::Str(class.to_owned()),
        });
        self.assign(name.clone(), Rvalue::Use(constant), node);
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        let errors = self.typed.errors(node);
        let edge = self.error_edge(errors, node);
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Function {
                    item,
                    type_arguments: Vec::new(),
                },
                arguments: vec![Argument::Borrow(given), Argument::Borrow(name)],
                destination: Place::from(nothing),
                target: next,
                error: edge.clone(),
            },
            node,
        );
        if let Some(edge) = edge {
            self.dispatch(&edge, errors, node);
        }
        self.start(next);
        self.terminate(TerminatorKind::Unreachable, node);
    }
}
