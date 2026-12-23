//! What an enum member's `value` is, and the member a value belongs to (language reference,
//! "Structs", "Enums"; roadmap 1.7.52): `phase.value` and `Phase(2)`, as Python has them.
//!
//! The members of a class share one type, that of their values: `int`, `f64`, `str` or `bool`. A
//! class that mixes them compiles, as in Python, and only reading a `value` or looking one up is
//! an error, since the result would have no one type.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::{
    Callee, Declaration, Float, Integer, Item, MemberValue, Mode, Nominal, Parameter, Primitive,
    Signature, Type, TypeKind, Value,
};

impl<'db> Body<'db> {
    /// The type of `member.value`, at `node`, for a member of the enum `nominal`.
    pub(super) fn member_value(&mut self, node: NodeId, nominal: &Nominal<'db>) -> Type<'db> {
        let item = Item::new(self.db, self.lowerer.package, nominal.file, nominal.name);
        self.values_type(node, item, "read a `value` of")
    }

    /// The type of the call `node` of the enum `item`, written `callee`: `Phase(2)`, the member
    /// with that value. A value no member has raises `ValueError`, as in Python.
    pub(super) fn member_of_value(
        &mut self,
        node: NodeId,
        callee: &str,
        item: Item<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let ty = self.values_type(node, item, "look a member up in");
        if matches!(ty.kind(self.db), TypeKind::Unknown) {
            return self.untyped(arguments);
        }
        let nominal = Nominal {
            file: item.file(self.db),
            name: item.name(self.db),
            arguments: Vec::new(),
        };
        let member = Type::new(self.db, TypeKind::Enum(nominal));
        let signature = Signature {
            type_parameters: Vec::new(),
            parameters: vec![Parameter {
                name: "value".to_owned(),
                ty,
                mode: Mode::Borrow,
                default: false,
            }],
            borrows: false,
            returns: self.raises_library_error(node, member, "ValueError"),
        };
        let builtin = Callee::Builtin("enum.member".to_owned());
        self.check_call(node, callee, &signature, None, builtin, arguments)
    }

    /// The type the values of the enum `item` share. Reports, at `node`, a class whose values
    /// are of two types or of one Baryon does not read; `doing` is what the program does there.
    fn values_type(&mut self, node: NodeId, item: Item<'db>, doing: &str) -> Type<'db> {
        let Declaration::Enum { variants, values } = &self.db.declaration(item).declaration else {
            return self.lowerer.unknown();
        };
        let file = item.file(self.db);
        let text = file.source(self.db).text();
        let class = self.db.parse(file).tree().text(item.name(self.db), text);
        let mut first: Option<(&str, Type<'db>)> = None;
        for (variant, value) in variants.iter().zip(values) {
            let Some(value) = value else {
                let message = format!(
                    "cannot {doing} `{class}`: Baryon does not read the value of `{variant}`"
                );
                let hint = "a member's value is a number, a `bool`, `auto()` or a `str` in one \
                            piece and without a backslash";
                return self
                    .lowerer
                    .error(node, &message, "has no type", Some(hint));
            };
            let ty = self.type_of_value(value);
            match first {
                None => first = Some((variant, ty)),
                Some((_, earlier)) if earlier == ty => {}
                Some((name, earlier)) => {
                    let message =
                        format!("cannot {doing} `{class}`, whose values are not of one type");
                    let hint = format!(
                        "`{name}` is of type `{}` and `{variant}` of type `{}`; give every member \
                         a value of one type",
                        self.show(earlier),
                        self.show(ty)
                    );
                    return self
                        .lowerer
                        .error(node, &message, "has no one type", Some(&hint));
                }
            }
        }
        if let Some((_, ty)) = first {
            return ty;
        }
        let message = format!("cannot {doing} `{class}`, which has no members");
        self.lowerer.error(node, &message, "has no type", None)
    }

    /// The type of `value` as a literal of its own.
    fn type_of_value(&self, value: &MemberValue) -> Type<'db> {
        let kind = match value {
            MemberValue::Number(Value::Integer(_)) => {
                TypeKind::Primitive(Primitive::Integer(Integer::I64))
            }
            MemberValue::Number(Value::Float(_)) => {
                TypeKind::Primitive(Primitive::Float(Float::F64))
            }
            MemberValue::Bool(_) => TypeKind::Primitive(Primitive::Bool),
            MemberValue::Text(_) => TypeKind::Str,
        };
        Type::new(self.db, kind)
    }
}
