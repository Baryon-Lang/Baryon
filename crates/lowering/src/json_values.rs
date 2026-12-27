//! Values made for `json.dumps` and `json.dump` to write (decision 0110, roadmap 3.29.4): a
//! `json.Value` from an argument of another type, built from what the type says, with the
//! functions of `<std>/json_value.byn`.
//!
//! A list becomes a list of the values made from its items, in a loop, and a dict an object, as
//! the `shown_holders` module steps through both. A list, tuple or dict written in the call,
//! which may mix types, is built from its parts where they stand. The argument is only read, so
//! its texts are copied. Cost: one pass over the argument, and about 40 bytes for each value in
//! it until it is written.

use crate::builder::Builder;
use mir::{Argument, BinaryOperator, Builtin, Callee, Constant, Local, Operand, Piece, Place};
use mir::{Projection, Rvalue, StatementKind, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{FormatSpec, Primitive, Type, TypeKind};

/// The library's file with `Value` and the functions that make one.
const MODULE: &str = "json_value";

impl<'db> Builder<'db> {
    /// The place of the `json.Value` made from `argument` for a parameter of type `ty`, dropped
    /// with the statement's temporaries. `None` when `ty` is another type or `argument` is one
    /// already.
    pub(crate) fn json_made(&mut self, argument: NodeId, ty: Type<'db>) -> Option<Place> {
        let from = self.ty(argument);
        if from == ty
            || !matches!(ty.kind(self.db), TypeKind::Struct(_))
            || self.library_class(MODULE, "Value") != Some(ty)
        {
            return None;
        }
        let place = self.borrow(argument);
        let made = self.json_value(&place, from, (ty, argument))?;
        self.drop_later(made);
        Some(Place::from(made))
    }

    /// The list, tuple or dict display `node`, a `json.Value`, into `place`.
    pub(crate) fn json_display(&mut self, place: Place, node: NodeId) {
        let value = self.ty(node);
        let items = self.empty_list(value, node);
        let text = Type::new(self.db, TypeKind::Str);
        let names = self.empty_list(text, node);
        // A later part may raise, and the parts already made are dropped then too.
        self.drop_later(items);
        self.drop_later(names);
        let is_object = self.tree.kind(node) == SyntaxKind::Dictionary;
        let parts: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        for part in parts {
            let part = if is_object {
                let (Some(key), Some(part)) = (
                    self.tree.child(part, Role::Key),
                    self.tree.child(part, Role::Value),
                ) else {
                    continue;
                };
                let from = self.borrow(key);
                self.append_name(names, from, node);
                part
            } else {
                part
            };
            let ty = self.ty(part);
            let from = self.borrow(part);
            if let Some(made) = self.json_value(&from, ty, (value, node)) {
                self.append_made(items, made, node);
            }
        }
        let made = if is_object {
            self.json_call("named_values", (items, Some(names)), (value, node))
        } else {
            self.json_call("list_value", (items, None), (value, node))
        };
        if let Some(made) = made {
            self.assign(place, Rvalue::Use(Operand::Move(Place::from(made))), node);
        }
    }

    /// A new `json.Value`, the type `to.0`, from the value of type `ty` at `from`. The caller
    /// owns it. `None` after a report.
    fn json_value(
        &mut self,
        from: &Place,
        ty: Type<'db>,
        to: (Type<'db>, NodeId),
    ) -> Option<Local> {
        let (value, node) = to;
        let (function, wide) = match ty.kind(self.db) {
            TypeKind::Str => ("text_value", ty),
            TypeKind::None => return self.json_leaf("null_value", Vec::new(), to),
            TypeKind::Primitive(Primitive::Bool) => ("truth_value", ty),
            TypeKind::Primitive(Primitive::Integer(_)) => ("whole_value", self.int_type()),
            TypeKind::Primitive(Primitive::Float(_)) => ("real_value", self.float_type()),
            &TypeKind::Optional(inner) => return self.json_optional(from, inner, to),
            &TypeKind::List(item) => return self.json_list(from, (ty, item), to),
            &TypeKind::Dict {
                key: _,
                value: held,
            } => return self.json_dict(from, held, to),
            TypeKind::Tuple(items) => {
                let items = items.clone();
                let list = self.empty_list(value, node);
                for (field, item) in (0_u32..).zip(items) {
                    let at = from.clone().project(Projection::Field(field));
                    let made = self.json_value(&at, item, to)?;
                    self.append_made(list, made, node);
                }
                return self.json_call("list_value", (list, None), to);
            }
            _ if ty == value => {
                let copy = self.copied_part(from.clone(), ty, node);
                let made = self.temporary(ty, node);
                self.assign(Place::from(made), Rvalue::Use(copy), node);
                return Some(made);
            }
            TypeKind::Struct(nominal) => {
                let item = self.declared_method(nominal, "to_json")?;
                let made = self.temporary(value, node);
                self.then(node, |next| TerminatorKind::Call {
                    callee: Callee::Function {
                        item,
                        type_arguments: Vec::new(),
                    },
                    arguments: vec![Argument::Borrow(from.clone())],
                    destination: Place::from(made),
                    target: next,
                    error: None,
                });
                return Some(made);
            }
            _ => {
                self.unsupported(node, "writing this value as JSON");
                return None;
            }
        };
        let from = if ty == wide {
            from.clone()
        } else {
            let number = self.temporary(wide, node);
            let cast = Rvalue::Convert(Operand::Copy(from.clone()), wide);
            self.assign(Place::from(number), cast, node);
            Place::from(number)
        };
        self.json_leaf(function, vec![Argument::Borrow(from)], to)
    }

    /// The value inside the `T | None` at `from`, whose `T` is `inner`, or `null`.
    fn json_optional(
        &mut self,
        from: &Place,
        inner: Type<'db>,
        to: (Type<'db>, NodeId),
    ) -> Option<Local> {
        let (value, node) = to;
        let result = self.temporary(value, node);
        let present = self.temporary(self.boolean_type(), node);
        self.assign(Place::from(present), Rvalue::IsPresent(from.clone()), node);
        let (there, gone, end) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(present)), (there, gone), node);
        self.start(there);
        let made = self.json_value(&from.clone().project(Projection::Value), inner, to)?;
        let moved = Rvalue::Use(Operand::Move(Place::from(made)));
        self.assign(Place::from(result), moved, node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(gone);
        let made = self.json_leaf("null_value", Vec::new(), to)?;
        let moved = Rvalue::Use(Operand::Move(Place::from(made)));
        self.assign(Place::from(result), moved, node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(end);
        Some(result)
    }

    /// The list of the values made from the items, of type `list.1`, of the list at `from`, of
    /// type `list.0`.
    fn json_list(
        &mut self,
        from: &Place,
        (ty, item): (Type<'db>, Type<'db>),
        to: (Type<'db>, NodeId),
    ) -> Option<Local> {
        let (value, node) = to;
        let items = self.empty_list(value, node);
        let length = self.length(from, ty, 0, node);
        self.loop_nest(&[length], &mut Vec::new(), node, &mut |builder, indices| {
            let at = from.clone().project(Projection::Index(indices.to_vec()));
            if let Some(made) = builder.json_value(&at, item, to) {
                builder.append_made(items, made, node);
            }
        });
        self.json_call("list_value", (items, None), to)
    }

    /// The object of the entries of the dict at `from`, whose values have type `held`, in the
    /// order they were added.
    fn json_dict(
        &mut self,
        from: &Place,
        held: Type<'db>,
        to: (Type<'db>, NodeId),
    ) -> Option<Local> {
        let (value, node) = to;
        let int = self.int_type();
        let items = self.empty_list(value, node);
        let names = self.empty_list(Type::new(self.db, TypeKind::Str), node);
        let position = self.temporary(int, node);
        let zero = Operand::Constant(Constant::integer(int, 0));
        self.next_entry(from, position, zero, node);
        let (header, body, end) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(header);
        let more = self.at_least_zero(position, node);
        self.branch(more, (body, end), node);
        self.start(body);
        let entry = from.clone().project(Projection::Index(vec![position]));
        self.append_name(names, entry.clone().project(Projection::Field(0)), node);
        let made = self.json_value(&entry.project(Projection::Field(1)), held, to)?;
        self.append_made(items, made, node);
        let after = self.temporary(int, node);
        let one = Operand::Constant(Constant::integer(int, 1));
        let next = Rvalue::Binary(
            BinaryOperator::Add,
            Operand::Copy(Place::from(position)),
            one,
        );
        self.assign(Place::from(after), next, node);
        self.next_entry(from, position, Operand::Copy(Place::from(after)), node);
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(end);
        let made = self.json_call("named_values", (items, Some(names)), to);
        self.push(StatementKind::Drop(Place::from(names)), node);
        made
    }

    /// Adds the text of the key at `from`, a `str` or a whole number, to the `list[str]` `names`.
    fn append_name(&mut self, names: Local, from: Place, node: NodeId) {
        let name = self.temporary(Type::new(self.db, TypeKind::Str), node);
        let piece = Piece::Value(from, FormatSpec::default());
        self.assign(Place::from(name), Rvalue::Format(vec![piece]), node);
        self.append_made(names, name, node);
    }

    /// Moves `made` to the end of `list`.
    fn append_made(&mut self, list: Local, made: Local, node: NodeId) {
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        let arguments = vec![
            Argument::InOut(Place::from(list)),
            Argument::Owned(Operand::Move(Place::from(made))),
        ];
        self.builtin_call(Builtin::Append, arguments, Place::from(nothing), node);
    }

    /// An empty list of items of type `item`.
    fn empty_list(&mut self, item: Type<'db>, node: NodeId) -> Local {
        let ty = Type::new(self.db, TypeKind::List(item));
        let list = self.temporary(ty, node);
        self.assign(Place::from(list), Rvalue::Aggregate(ty, Vec::new()), node);
        list
    }

    /// The value the library's `name` makes of the list `parts.0`, which moves in, and of the
    /// names `parts.1`.
    fn json_call(
        &mut self,
        name: &str,
        (items, names): (Local, Option<Local>),
        to: (Type<'db>, NodeId),
    ) -> Option<Local> {
        let mut arguments = vec![Argument::Owned(Operand::Move(Place::from(items)))];
        arguments.extend(names.map(|names| Argument::Borrow(Place::from(names))));
        self.json_leaf(name, arguments, to)
    }

    /// The value the library's `name` makes of `arguments`.
    fn json_leaf(
        &mut self,
        name: &str,
        arguments: Vec<Argument<'db>>,
        (value, node): (Type<'db>, NodeId),
    ) -> Option<Local> {
        let Some(item) = self.library_function(MODULE, name) else {
            self.unsupported(node, "JSON without the standard library");
            return None;
        };
        let made = self.temporary(value, node);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Function {
                item,
                type_arguments: Vec::new(),
            },
            arguments,
            destination: Place::from(made),
            target: next,
            error: None,
        });
        Some(made)
    }
}
