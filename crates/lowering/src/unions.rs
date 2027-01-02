//! Unions of structs (decision 0032): a member's value made into its union, and `match` cases
//! that pick a member and take a struct apart.
//!
//! A union value is a tag and its member (`types::layout`). A member becomes the union through
//! an [`Aggregate`](mir::Rvalue::Aggregate) of the union type around the member's value. A case
//! on a union subject reads the tag with [`MemberIndex`](mir::Rvalue::MemberIndex), switches to
//! the next case unless it is the member the pattern names, and tests the rest of the pattern
//! on the member, read with the [`Member`](mir::Projection::Member) step. A class pattern tests
//! each field it names, by position or by keyword, with the same tests as any other part.
//!
//! The first version leaves out what [`patterns`](crate::patterns) leaves out: captures inside
//! `a | b`.

use crate::builder::Builder;
use crate::frames::erase;
use crate::patterns::{Capture, Part};
use database::Definition;
use mir::{
    Argument, BinaryOperator, BlockId, Constant, ConstantValue, Operand, Place, Projection, Rvalue,
    TerminatorKind, UnaryOperator,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Mode, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Ends the block with the call of `item` at `type_arguments`, with `call`'s arguments,
    /// destination, target and error edge. A method called on a union calls instead the method
    /// of the member it holds (decision 0032), one call per member behind a switch. `false`
    /// when the call cannot be built, which has been reported.
    pub(crate) fn call_terminator(
        &mut self,
        item: Item<'db>,
        type_arguments: Vec<Type<'db>>,
        arguments: &[Option<NodeId>],
        call: (Vec<Argument<'db>>, Place, BlockId, Option<mir::ErrorEdge>),
        node: NodeId,
    ) -> bool {
        let is_method = self.is_method(item);
        let receiver = arguments.first().copied().flatten().filter(|_| is_method);
        if let Some(members) = receiver.and_then(|receiver| self.union_members(self.ty(receiver))) {
            // The type arguments after the first member's class's are the method's own, such
            // as the function a `Callable` parameter is given; each member's method takes them
            // after its own class's (roadmap 1.9.1210).
            let class = match members.first().map(|first| first.kind(self.db)) {
                Some(TypeKind::Struct(nominal)) => nominal.arguments.len(),
                _ => 0,
            };
            let own = type_arguments.get(class..).unwrap_or_default();
            return self.member_calls((item, own), members, call, node);
        }
        let (arguments, destination, target, error) = call;
        self.terminate(
            TerminatorKind::Call {
                callee: mir::Callee::Function {
                    item,
                    type_arguments,
                },
                arguments,
                destination,
                target,
                error,
            },
            node,
        );
        true
    }

    /// Whether a call of `item` passes its receiver first: a method's does, and neither a
    /// function's first argument nor that of `__init__`, which takes no receiver, is one.
    pub(crate) fn is_method(&self, item: Item<'db>) -> bool {
        let tree = self.db.parse(item.file(self.db)).tree();
        let Some((function, class @ Some(_))) = crate::definition(tree, item.name(self.db)) else {
            return false;
        };
        let text = item.file(self.db).source(self.db).text();
        !matches!(&self.db.declaration(item).declaration,
        Declaration::Function(signature) if crate::initializers::is_initializer(
            self.db, tree, text, (function, class), signature,
        ))
    }

    /// Makes the first of `parameters`, the receiver's, the union itself when the method `item`
    /// takes over its receiver, `self: Owned[Self]`, and is called on a union: the whole union
    /// moves into the call, and each member's own method takes the member out of it. The
    /// declared type is the first member's alone (issue #4076).
    pub(crate) fn take_over_union(
        &self,
        item: Item<'db>,
        arguments: &[Option<NodeId>],
        parameters: &mut [(Mode, Type<'db>)],
    ) {
        if let (Some((Mode::Owned, ty)), Some(&Some(receiver))) =
            (parameters.first_mut(), arguments.first())
            && let union = erase(self.db, self.ty(receiver))
            && self.union_members(union).is_some()
            && self.is_method(item)
        {
            *ty = union;
        }
    }

    /// The members of `ty` when it is a union.
    pub(crate) fn union_members(&self, ty: Type<'db>) -> Option<&'db [Type<'db>]> {
        match ty.kind(self.db) {
            TypeKind::Union(members) => Some(members),
            _ => None,
        }
    }

    /// The union `ty` without its `None` member, which a `None` check narrows it to, when that
    /// union has the same layout: `None` is always the last member, so only the tag's width
    /// could change, and it does not below 256 members. `None` otherwise.
    pub(crate) fn without_none(&self, ty: Type<'db>) -> Option<Type<'db>> {
        let (none, others) = self.union_members(ty)?.split_last()?;
        if !matches!(none.kind(self.db), TypeKind::None) || others.len() >= 0x100 {
            return None;
        }
        Some(types::union(self.db, others.iter().copied()))
    }

    /// `value is None`, or `value is not None` when `present`, into `place`, when `value` is a
    /// union with a `None` member: its tag says which member it holds (roadmap 1.9.305).
    /// Returns whether it wrote the test.
    pub(crate) fn union_is_none(
        &mut self,
        place: &Place,
        present: bool,
        value: NodeId,
        node: NodeId,
    ) -> bool {
        let ty = self.ty(value);
        if self.union_members(ty).is_none() {
            return false;
        }
        let union = self.borrow(value);
        let Some(holds) = self.union_present(&union, ty, node) else {
            return false;
        };
        let rvalue = if present {
            Rvalue::Use(holds)
        } else {
            Rvalue::Unary(UnaryOperator::Not, holds)
        };
        self.assign(place.clone(), rvalue, node);
        true
    }

    /// Whether the union at `place`, of type `ty`, holds a member other than `None`, as a
    /// `bool` operand: its member index compared with its `None` member's (roadmap 1.9.305).
    /// `None` when `ty` is not a union with a `None` member.
    pub(crate) fn union_present(
        &mut self,
        place: &Place,
        ty: Type<'db>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let position = self
            .union_members(ty)?
            .iter()
            .position(|member| matches!(member.kind(self.db), TypeKind::None))?;
        let tag = self.temporary(self.int_type(), node);
        self.assign(Place::from(tag), Rvalue::MemberIndex(place.clone()), node);
        let present = self.temporary(self.boolean_type(), node);
        let missing = Operand::Constant(Constant {
            ty: self.int_type(),
            value: ConstantValue::Integer(i128::try_from(position).ok()?),
        });
        self.assign(
            Place::from(present),
            Rvalue::Binary(
                BinaryOperator::NotEqual,
                Operand::Copy(Place::from(tag)),
                missing,
            ),
            node,
        );
        Some(Operand::Copy(Place::from(present)))
    }

    /// Tests whether the union at `place`, of type `ty` with the members `members`, holds the
    /// member `pattern` names, going to `fail` when not, then tests the rest of `pattern` on
    /// that member. Returns `false` after reporting what lowering does not handle.
    pub(crate) fn member_test(
        &mut self,
        pattern: NodeId,
        place: Place,
        members: &[Type<'db>],
        fail: BlockId,
        captures: &mut Vec<Capture<'db>>,
    ) -> bool {
        let Some(position) = self.member_of(pattern, members) else {
            self.unsupported(pattern, "this pattern on a union");
            return false;
        };
        let tag = self.temporary(self.int_type(), pattern);
        self.assign(
            Place::from(tag),
            Rvalue::MemberIndex(place.clone()),
            pattern,
        );
        let Ok(index) = u32::try_from(position) else {
            return false;
        };
        self.then(pattern, |then| TerminatorKind::Switch {
            value: Operand::Copy(Place::from(tag)),
            cases: vec![(i128::from(index), then)],
            otherwise: fail,
        });
        let member = members[position];
        if matches!(member.kind(self.db), TypeKind::None) {
            return true;
        }
        let inner = place.project(Projection::Member(index));
        self.test(pattern, inner, member, fail, captures)
    }

    /// `case A(...) as a:` on a union, `pattern`: tests the class pattern, then binds `a` to
    /// the member `A`, which the checker typed it as (roadmap 1.9.195). Returns whether the
    /// test can match, or `None` when `pattern` is any other `as`, which binds the whole value.
    pub(crate) fn member_as(
        &mut self,
        pattern: NodeId,
        place: &Place,
        ty: Type<'db>,
        fail: BlockId,
        captures: &mut Vec<Capture<'db>>,
    ) -> Option<bool> {
        let inner = self.tree.child(pattern, Role::Pattern)?;
        let TypeKind::Union(members) = ty.kind(self.db) else {
            return None;
        };
        if self.tree.kind(inner) != SyntaxKind::PatternClass {
            return None;
        }
        let position = self.member_of(inner, members)?;
        let index = u32::try_from(position).ok()?;
        let member = members[position];
        if !self.member_test(inner, place.clone(), members, fail, captures) {
            return Some(false);
        }
        if let Some(name) = self.tree.child(pattern, Role::Name) {
            let bound = place.clone().project(Projection::Member(index));
            captures.push((name, Part::Whole(bound), member));
        }
        Some(true)
    }

    /// The position in `members` of the member `pattern` matches: the struct a class pattern
    /// names, `None` for `case None:`, or the enum of an enum member. `None` as well for a class
    /// pattern without type arguments, `case Pair():`, on a union with two members of that
    /// class, `Pair[i64] | Pair[str]`: an alias of one, `PS = Pair[str]`, picks it.
    fn member_of(&self, pattern: NodeId, members: &[Type<'db>]) -> Option<usize> {
        match self.tree.kind(pattern) {
            SyntaxKind::PatternClass => {
                // An alias that writes the type arguments, `PS = Pair[str]`, names that member
                // alone. The checker refuses a plain `Pair` on a union of two of them.
                let (class, written) = self.pattern_class(pattern)?;
                members.iter().position(|&member| {
                    written.map_or_else(
                        || {
                            matches!(member.kind(self.db), TypeKind::Struct(nominal)
                                if (nominal.file, nominal.name) == class)
                        },
                        |written| written == erase(self.db, member),
                    )
                })
            }
            SyntaxKind::PatternSingleton if self.text_of(pattern) == "None" => members
                .iter()
                .position(|member| matches!(member.kind(self.db), TypeKind::None)),
            SyntaxKind::PatternValue => {
                let value = self.tree.child(pattern, Role::Value)?;
                let ty = self.ty(value);
                members.iter().position(|&member| member == ty)
            }
            _ => None,
        }
    }

    /// The class a class pattern names, as the file and `Name` node that declare it, and the
    /// struct as lowering stores it when the name is an alias that writes its type arguments,
    /// `PS = Pair[str]`.
    fn pattern_class(
        &self,
        pattern: NodeId,
    ) -> Option<((database::File, NodeId), Option<Type<'db>>)> {
        let class = self.tree.child(pattern, Role::Class)?;
        let name = match self.tree.kind(class) {
            SyntaxKind::Attribute => self.tree.child(class, Role::Attribute)?,
            _ => class,
        };
        let Some(&Definition::Item(file, name)) = self.definition(name) else {
            return None;
        };
        let item = Item::new(self.db, self.package, file, name);
        if let Declaration::Alias(ty) = &self.db.declaration(item).declaration
            && let TypeKind::Struct(nominal) = ty.kind(self.db)
        {
            return Some(((nominal.file, nominal.name), Some(erase(self.db, *ty))));
        }
        Some(((file, name), None))
    }

    /// Ends the current block with a call of the method `item`, the first member's method of
    /// its name, on a union receiver with the members `members`: a switch on the member the
    /// union holds, then in each branch a call of that member's own method of the same name,
    /// the receiver read as the member, at the member's class's type arguments followed by
    /// `own`, the method's own. `call` is the arguments, receiver first, the result's place,
    /// the block every call returns to, and the error edge they share. Returns `false` after
    /// reporting what lowering does not handle.
    pub(crate) fn member_calls(
        &mut self,
        (item, own): (Item<'db>, &[Type<'db>]),
        members: &[Type<'db>],
        call: (Vec<Argument<'db>>, Place, BlockId, Option<mir::ErrorEdge>),
        node: NodeId,
    ) -> bool {
        let (arguments, destination, target, error) = call;
        let Some((receiver, rest)) = arguments.split_first() else {
            return false;
        };
        let Some(base) = argument_place(receiver) else {
            self.unsupported(node, "a method call on a union that is not in a variable");
            return false;
        };
        let tree = self.db.parse(item.file(self.db)).tree();
        let text = item.file(self.db).source(self.db).text();
        let name = tree.text(item.name(self.db), text);
        let mut methods = Vec::with_capacity(members.len());
        for &member in members {
            let Some(method) = self.own_method(member, name) else {
                self.unsupported(node, "a method a union member gets from an embedded field");
                return false;
            };
            methods.push(method);
        }
        let tag = self.temporary(self.int_type(), node);
        self.assign(Place::from(tag), Rvalue::MemberIndex(base.clone()), node);
        let blocks: Vec<BlockId> = methods.iter().map(|_| self.new_block()).collect();
        let cases = (0..).zip(blocks.iter().copied()).collect();
        let Some(&first) = blocks.first() else {
            return false;
        };
        self.terminate(
            TerminatorKind::Switch {
                value: Operand::Copy(Place::from(tag)),
                cases,
                otherwise: first,
            },
            node,
        );
        for ((position, (method, type_arguments)), block) in (0_u32..).zip(methods).zip(blocks) {
            self.start(block);
            let member = base.clone().project(Projection::Member(position));
            let mut passed = vec![with_place(receiver, member)];
            passed.extend_from_slice(rest);
            self.terminate(
                TerminatorKind::Call {
                    callee: mir::Callee::Function {
                        item: method,
                        type_arguments: type_arguments
                            .into_iter()
                            .chain(own.iter().copied())
                            .collect(),
                    },
                    arguments: passed,
                    destination: destination.clone(),
                    target,
                    error: error.clone(),
                },
                node,
            );
        }
        true
    }

    /// The method `name` the struct `member` declares itself for its receiver, and the type
    /// arguments to call it at: the member's own, as a direct call passes them (roadmap
    /// 1.9.853, Neon's issue #1306).
    fn own_method(&self, member: Type<'db>, name: &str) -> Option<(Item<'db>, Vec<Type<'db>>)> {
        let TypeKind::Struct(nominal) = member.kind(self.db) else {
            return None;
        };
        let method = self.declared_method(nominal, name)?;
        let arguments = nominal
            .arguments
            .iter()
            .map(|&argument| erase(self.db, argument))
            .collect();
        Some((method, arguments))
    }

    /// Tests the fields a class pattern names on the struct at `place`, of type `ty`, each with
    /// the test of its own pattern. The checker proved the pattern names `ty`'s class.
    pub(crate) fn class_test(
        &mut self,
        pattern: NodeId,
        place: &Place,
        ty: Type<'db>,
        fail: BlockId,
        captures: &mut Vec<Capture<'db>>,
    ) -> bool {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            self.unsupported(pattern, "class patterns on values other than structs");
            return false;
        };
        let Some(fields) = self.fields((nominal.file, nominal.name)) else {
            return false;
        };
        // The declared types with the struct's type arguments in them, `a: T` of a `Pair[str]`
        // as `str` (roadmap 1.7.30).
        let class = Item::new(self.db, self.package, nominal.file, nominal.name);
        let types = self.field_types(class, ty);
        let items: Vec<NodeId> = self.tree.children_with(pattern, Role::Item).collect();
        let mut position = 0;
        for item in items {
            let (index, sub) = if self.tree.kind(item) == SyntaxKind::PatternKeyword {
                let (Some(name), Some(sub)) = (
                    self.tree.child(item, Role::Name),
                    self.tree.child(item, Role::Pattern),
                ) else {
                    return false;
                };
                let wanted = self.text_of(name);
                let Some(index) = fields.iter().position(|field| field.name == wanted) else {
                    return false;
                };
                (index, sub)
            } else {
                position += 1;
                (position - 1, item)
            };
            let (Some(&held), Ok(step)) = (types.get(index), u32::try_from(index)) else {
                return false;
            };
            let part = place.clone().project(Projection::Field(step));
            if !self.test(sub, part, held, fail, captures) {
                return false;
            }
        }
        true
    }
}

/// The place an argument names, or `None` for a constant.
fn argument_place(argument: &Argument<'_>) -> Option<Place> {
    match argument {
        Argument::Borrow(place)
        | Argument::InOut(place)
        | Argument::Spread(place)
        | Argument::Owned(Operand::Copy(place) | Operand::Move(place)) => Some(place.clone()),
        Argument::Owned(Operand::Constant(_)) => None,
    }
}

/// `argument` passed in the same way, but naming `place`.
fn with_place<'db>(argument: &Argument<'db>, place: Place) -> Argument<'db> {
    match argument {
        Argument::Borrow(_) => Argument::Borrow(place),
        Argument::InOut(_) => Argument::InOut(place),
        Argument::Spread(_) => Argument::Spread(place),
        Argument::Owned(Operand::Move(_)) => Argument::Owned(Operand::Move(place)),
        Argument::Owned(_) => Argument::Owned(Operand::Copy(place)),
    }
}
