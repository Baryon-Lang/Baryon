//! A list of numbers times or divided by a unit, `[1, 2] * u.deg` (decision 0112): the array of
//! those numbers with that unit, a quantity, as `AstroPy` gives.
//!
//! `[1, 2] * 3` still repeats the list, as in Python: only a unit on the other side makes an
//! array. The numbers are `f64`s, or `f32`s in a `list[f32]`, since a quantity's values are
//! floats; a list written out may mix whole numbers and fractions, `[1, 2.5]`. A list of lists
//! gives an array of rank 2 or more, whose lists must have one length at each depth, as in
//! `Array([[1.0], [2.0]])`.
//!
//! `[1, 2] << u.deg` is the same array, `AstroPy`'s other spelling (roadmap 3.35.19).
//!
//! `Quantity([1, 2], u.m)` and `u.h.to(u.s, [1, 2])` take a list the same way, and `Quantity`
//! takes one of quantities, `[60.0 * u.s, 1.0 * u.min]`, each converted to the first one's unit
//! (roadmap 3.35.14).

use super::operator_methods::Operand;
use super::{Body, numbers, relations};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Float, Key, Primitive, Type, TypeKind, Unit};

impl<'db> Body<'db> {
    /// The types of `left op right` when one side is a list written out and the other a unit read
    /// by its names, `[1, 2] * u.deg`: the list is checked as one of `f64`s. Beside another name,
    /// `[1] * n`, it takes the type `expected` of the result, as in `operands`. `None`, with
    /// nothing checked, for any other two operands. Reading a unit's names runs no code, so its
    /// side can be checked first.
    pub(super) fn listed_operands(
        &mut self,
        operator: Operator,
        (left, right): (NodeId, NodeId),
        expected: Option<Type<'db>>,
    ) -> Option<(Type<'db>, Type<'db>)> {
        if !matches!(
            operator,
            Operator::Multiply | Operator::Divide | Operator::LeftShift
        ) {
            return None;
        }
        let is_list = |node| self.tree.kind(node) == SyntaxKind::List;
        let (list, unit) = match (is_list(left), is_list(right)) {
            (true, false) => (left, right),
            (false, true) => (right, left),
            _ => return None,
        };
        if self.is_number_literal(unit) || !self.only_names(unit) {
            return None;
        }
        let unit = self.expression(unit, None);
        let beside = matches!(unit.kind(self.db), TypeKind::Unit(_));
        let list_type = match self.written_depth(list) {
            Some(depth) if beside => self.written_numbers(list, depth),
            _ => {
                let context = self.display_context(list, expected);
                self.expression(list, context)
            }
        };
        Some(if list == left {
            (list_type, unit)
        } else {
            (unit, list_type)
        })
    }

    /// The type of `node` where a list of numbers makes an array: that of any other expression, but
    /// for a list written out, whose whole numbers and fractions may be mixed, `[1, 2.5]`.
    pub(super) fn listed_numbers(&mut self, node: NodeId) -> Type<'db> {
        let depth = (self.tree.kind(node) == SyntaxKind::List)
            .then(|| self.written_depth(node))
            .flatten();
        match depth {
            Some(depth) => self.written_numbers(node, depth),
            None => self.expression(node, None),
        }
    }

    /// The array that the list `list` holds the numbers of and the unit they are in: the plain
    /// number one, or for a list of quantities the first one's, to which the others written out
    /// with it are converted. `None` when `list` is no list, and an unknown type after reporting
    /// why it gives no array.
    pub(super) fn listed_quantities(&mut self, list: Operand<'db>) -> Option<(Type<'db>, Unit)> {
        let parts = match list.1.kind(self.db) {
            TypeKind::List(item) => self.quantity_parts(*item),
            _ => None,
        };
        let Some((value, unit)) = parts else {
            return Some((self.listed_array(list)?, Unit::number()));
        };
        if !self.items_in(list.0, &unit) {
            return Some((self.lowerer.unknown(), unit));
        }
        let numbers = Type::new(self.db, TypeKind::List(value));
        Some((self.listed_array((list.0, numbers))?, unit))
    }

    /// Converts each quantity written out in the list `list` to `unit`, and returns whether every
    /// item could be: `false` after reporting one of another kind or one with no unit.
    fn items_in(&mut self, list: NodeId, unit: &Unit) -> bool {
        if self.tree.kind(list) != SyntaxKind::List {
            return true;
        }
        let items: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        items.into_iter().all(|item| {
            let Some(&found) = self.typed.expressions.get(&Key(item)) else {
                return false;
            };
            if let Some((_, held)) = self.quantity_parts(found) {
                return self.converts(item, (item, found), &held, unit);
            }
            if !relations::is_unknown(self.db, found) {
                let message = format!(
                    "a list of quantities holds quantities, found `{}`",
                    self.show(found)
                );
                let hint = "give the number its unit, such as `2.0 * u.m`";
                self.lowerer.error(item, &message, "no unit", Some(hint));
            }
            false
        })
    }

    /// Whether `node` is made only of names, attributes, numbers and operators, as `u.km / u.s` is.
    fn only_names(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Name | SyntaxKind::Integer | SyntaxKind::Float => true,
            SyntaxKind::Attribute | SyntaxKind::BinaryOperation => {
                self.tree.children(node).all(|part| self.only_names(part))
            }
            _ => false,
        }
    }

    /// How many lists deep the list display `list` is written, when every item at one depth is a
    /// list display or none is: `None` for an empty one, and for a list held in a variable beside
    /// one written out, `[row, [3, 4]]`.
    fn written_depth(&self, list: NodeId) -> Option<u32> {
        let mut items = self.tree.children_with(list, Role::Item);
        let first = items.next()?;
        let kind = |item| self.tree.kind(item);
        if kind(first) != SyntaxKind::List {
            return items
                .all(|item| kind(item) != SyntaxKind::List)
                .then_some(1);
        }
        let depth = self.written_depth(first)?;
        items
            .all(|item| kind(item) == SyntaxKind::List && self.written_depth(item) == Some(depth))
            .then_some(depth + 1)
    }

    /// Checks the numbers written in the list display `list`, `depth` lists deep, and gives its
    /// type, a list of `f64`s: a whole number beside a fraction, or a variable that holds one,
    /// becomes a float when the array is made. A list whose numbers are all `f32`s stays one, and
    /// one that holds something else gets that item's type, for `listed_array` to report.
    fn written_numbers(&mut self, list: NodeId, depth: u32) -> Type<'db> {
        let float = |float| Type::new(self.db, TypeKind::Primitive(Primitive::Float(float)));
        let (single, double) = (float(Float::F32), float(Float::F64));
        let mut lists = vec![(list, depth)];
        let mut found = Vec::new();
        let mut at = 0;
        while let Some(&(list, depth)) = lists.get(at) {
            at += 1;
            let items: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
            for item in items {
                if depth > 1 {
                    lists.push((item, depth - 1));
                } else {
                    let context = self.is_number_literal(item).then_some(double);
                    found.push(self.expression(item, context));
                }
            }
        }
        let is_real = |ty: &Type<'db>| {
            matches!(ty.kind(self.db), TypeKind::Primitive(primitive)
                if numbers::is_number(*primitive) && !matches!(primitive, Primitive::Complex(_)))
        };
        let number = match found.iter().find(|ty| !is_real(ty)) {
            Some(&other) => other,
            None if found.iter().all(|&ty| ty == single) => single,
            None => double,
        };
        let listed =
            |depth| (0..depth).fold(number, |item, _| Type::new(self.db, TypeKind::List(item)));
        for (list, depth) in lists {
            self.typed.expressions.insert(Key(list), listed(depth));
        }
        listed(depth)
    }

    /// The type of `left op right` at `node` when it is a list times or divided by a unit, or a
    /// unit times a list: the array of the numbers with the unit. `None` for any other two
    /// operands.
    pub(super) fn listed_quantity(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Option<Type<'db>> {
        let (list, unit) = match (operator, left.1.kind(self.db), right.1.kind(self.db)) {
            (Operator::Multiply | Operator::LeftShift, _, TypeKind::Unit(unit)) => {
                (left, Some(unit.clone()))
            }
            (Operator::Multiply, TypeKind::Unit(unit), _) => (right, Some(unit.clone())),
            (Operator::Divide, _, TypeKind::Unit(unit)) => (left, Unit::number().divide(unit)),
            _ => return None,
        };
        let array = self.listed_array(list)?;
        Some(self.quantity_type(node, array, unit))
    }

    /// The array that the list `list` gives beside a unit, or an unknown type after reporting why
    /// it gives none. `None` when `list` is no list.
    pub(super) fn listed_array(&mut self, list: Operand<'db>) -> Option<Type<'db>> {
        let (node, ty) = list;
        // A list with an error of its own is reported once.
        if relations::is_unknown(self.db, ty) {
            return Some(self.lowerer.unknown());
        }
        if !matches!(ty.kind(self.db), TypeKind::List(_)) {
            return None;
        }
        let (mut element, mut rank) = (ty, 0_u32);
        while let TypeKind::List(inner) = element.kind(self.db) {
            (element, rank) = (*inner, rank + 1);
        }
        if relations::is_open(self.db, element) {
            return Some(self.lowerer.unknown());
        }
        let number = match element.kind(self.db) {
            TypeKind::Primitive(primitive) if numbers::is_number(*primitive) => *primitive,
            kind => {
                let missing = matches!(kind, TypeKind::None | TypeKind::Optional(_));
                let hint = missing.then_some("write a missing number as `nan`, from `math`");
                let message = format!(
                    "a list beside a unit holds numbers, found `{}`",
                    self.show(element)
                );
                return Some(
                    self.lowerer
                        .error(node, &message, "not a list of numbers", hint),
                );
            }
        };
        if rank > 1 && !self.rectangular(node, rank) {
            return Some(self.lowerer.unknown());
        }
        // The values of a quantity are floats, so whole numbers become them.
        let element = match number {
            Primitive::Float(_) | Primitive::Complex(_) => element,
            _ => Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64))),
        };
        Some(Type::new(self.db, TypeKind::Array { element, rank }))
    }
}
