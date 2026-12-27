//! Joining and repeating a list or a text, `xs + ys` and `"-" * 40` (language reference, "Lists"
//! and "Text", roadmap 1.7.51), as operators, in place and as `xs.extend(ys)`; and joining two
//! dicts, `a | b`, in the same way (roadmap 1.9.2253).

use super::Body;
use super::dicts::copies_out;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `left operator right` where it joins two lists or two texts of one type, or
    /// repeats a list or a text a whole number of times, on either side as in Python, or
    /// combines two sets (the `sets` module) or two dicts. `None` for any other pair, which
    /// other rules judge.
    pub(super) fn joined_or_repeated(
        &self,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Type<'db>> {
        let sequence =
            |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::List(_) | TypeKind::Str);
        match operator {
            Operator::Add if sequence(left) && left == right => Some(left),
            Operator::Multiply if sequence(left) && self.is_count(right) => Some(left),
            Operator::Multiply if sequence(right) && self.is_count(left) => Some(right),
            Operator::BitOr if left == right && self.dict_joins(left) => Some(left),
            _ => self.sets_combined(operator, left, right),
        }
    }

    /// Whether `|` joins two values of type `ty`: a dict, whose values copy without being asked, as
    /// numbers and texts do. One of lists or structs says so with `copy` and `update`.
    fn dict_joins(&self, ty: Type<'db>) -> bool {
        ty.set_item(self.db).is_none()
            && matches!(ty.kind(self.db), &TypeKind::Dict { value, .. } if copies_out(self.db, value))
    }

    /// Whether `ty` is an integer type whose every value is an `i64`, which counts repeats.
    pub(super) fn is_count(&self, ty: Type<'db>) -> bool {
        matches!(
            ty.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(integer)) if *integer != Integer::U64
        )
    }

    /// The type to give a list written out beside a list of type `ty`, as in `xs + [1]` with
    /// `xs` a `list[f64]`, or an operation that may hold one, `[0] * 3`, and to a dict written out
    /// beside a dict, `d | {"k": 1}`. `None` when `node` is none of these or `ty` is no list or dict. The same for what is written beside a set (the `sets`
    /// module).
    pub(super) fn display_context(&self, node: NodeId, ty: Option<Type<'db>>) -> Option<Type<'db>> {
        let written = matches!(
            self.tree.kind(node),
            SyntaxKind::List | SyntaxKind::BinaryOperation
        );
        let entries = matches!(
            self.tree.kind(node),
            SyntaxKind::Dictionary | SyntaxKind::BinaryOperation
        );
        ty.filter(|ty| match ty.kind(self.db) {
            TypeKind::List(_) => written,
            TypeKind::Dict { .. } => entries && ty.set_item(self.db).is_none(),
            _ => false,
        })
        .or_else(|| self.set_context(node, ty?))
    }

    /// Checks `xs += other` on a list of type `current`, `other` being the node and type given:
    /// Python adds the items of anything it can loop over, Baryon those of a list. Returns
    /// whether the statement is that one. Also reports `xs += ys` and `xs *= n` where they would
    /// copy elements that own memory.
    pub(super) fn list_grown(
        &mut self,
        statement: NodeId,
        operator: Operator,
        current: Type<'db>,
        (value, found): (NodeId, Type<'db>),
    ) -> bool {
        let grown = operator == Operator::Add && matches!(current.kind(self.db), TypeKind::List(_));
        if grown {
            self.expect(value, current, found, "`+=` adds a list of the same type");
        }
        if let Some(target) = self.tree.child(statement, Role::Target) {
            if grown {
                let written = format!("{} += ", self.tree.text(target, self.text));
                self.list_added(statement, (&written, value, ""), current);
            } else if operator == Operator::Multiply {
                self.list_joined(statement, operator, (target, value), current);
            }
        }
        grown
    }

    /// Checks `xs.extend(other)` on `base`, the list's type, which gives `None` as in Python.
    /// `other` is a list of the same type.
    pub(super) fn list_extend(
        &mut self,
        node: NodeId,
        other: NodeId,
        base: Type<'db>,
    ) -> Type<'db> {
        let found = self.expression(other, self.display_context(other, Some(base)));
        self.expect(other, base, found, "`extend` adds a list of the same type");
        let written = self
            .tree
            .child(node, Role::Function)
            .map(|function| format!("{}(", self.tree.text(function, self.text)));
        self.list_added(node, (&written.unwrap_or_default(), other, ")"), base);
        Type::new(self.db, TypeKind::None)
    }
}
