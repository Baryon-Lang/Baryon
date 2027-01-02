//! Operators: arithmetic, bitwise and boolean operators, and comparisons, with the number
//! mixing rules of the `numbers` module.

use super::{Body, numbers, relations};
use crate::traits::Trait;
use syntax::{NodeId, Operator, Role};
use types::{Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// `left op right`.
    pub(super) fn binary(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let (Some(left), Some(right)) = (
            self.tree.child(node, Role::Left),
            self.tree.child(node, Role::Right),
        ) else {
            return self.lowerer.unknown();
        };
        let operator = self.tree.node(node).operator();
        let (left_type, right_type) = self
            .listed_operands(operator, (left, right), expected)
            .unwrap_or_else(|| self.operands((left, right), expected));
        if self.maybe_none(left, left_type) | self.maybe_none(right, right_type) {
            return self.lowerer.unknown();
        }
        let sides = ((left, left_type), (right, right_type));
        if let Some(dated) = self.dated_binary(node, operator, left_type, right_type) {
            return dated;
        }
        if let Some(result) = self.struct_binary(node, operator, sides.0, sides.1) {
            return result;
        }
        if let Some(result) = self.unit_binary(node, operator, sides.0, sides.1) {
            return result;
        }
        if self.is_device_array(left_type) || self.is_device_array(right_type) {
            return self.not_on_host(node, &format!("`{}`", operator.symbol()));
        }
        if let Some(refused) = self.frame_operator(node, operator.symbol(), left_type, right_type) {
            return refused;
        }
        if self.is_text_array(left_type) || self.is_text_array(right_type) {
            return self.text_array_unbuilt(node, &format!("`{}`", operator.symbol()));
        }
        if self.is_optional_array(left_type) || self.is_optional_array(right_type) {
            return self.optional_array_arithmetic(node, operator, left_type, right_type);
        }
        if operator == Operator::Divide
            && let Some(path) = self.path_join(node, left_type, right_type)
        {
            return path;
        }
        let result = self.combine(node, operator, left_type, right_type);
        self.list_joined(node, operator, (left, right), result);
        result
    }

    /// The types of two operands. A number literal takes the other side's type, and a list written
    /// out the type of the list beside it, or the one `expected` of a result that is a list.
    pub(super) fn operands(
        &mut self,
        (left, right): (NodeId, NodeId),
        expected: Option<Type<'db>>,
    ) -> (Type<'db>, Type<'db>) {
        if self.is_number_literal(left) && !self.is_number_literal(right) {
            let context = self.display_context(right, expected);
            let right = self.expression(right, context);
            let left = self.expression(left, self.number_context(right));
            (left, right)
        } else {
            let context = self.display_context(left, expected);
            let left = self.expression(left, context);
            let context = self.display_context(right, Some(left));
            let right = self.expression(right, context.or_else(|| self.number_context(left)));
            (left, right)
        }
    }

    /// The type of `left operator right`, reporting operands that do not combine.
    pub(super) fn combine(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Type<'db> {
        if let Some(result) = self.generic_arithmetic(node, operator, left, right) {
            return result;
        }
        if let Some(result) = self.joined_or_repeated(operator, left, right) {
            return result;
        }
        if let Some(result) = self.tuples_joined(node, operator, left, right) {
            return result;
        }
        if self.adds_generic_arrays(operator, left, right) {
            return left;
        }
        if operator == Operator::MatrixMultiply && self.float_arrays(left, right) {
            return self.matrix_product(node, left, right);
        }
        let unknown = self.lowerer.unknown();
        if relations::is_open(self.db, left) || relations::is_open(self.db, right) {
            let judged = self.outer_kind(left) || self.outer_kind(right);
            if judged
                && !relations::is_unknown(self.db, left)
                && !relations::is_unknown(self.db, right)
            {
                self.uncombinable(node, operator, left, right);
            }
            return unknown;
        }
        let symbol = operator.symbol();
        match (left.kind(self.db), right.kind(self.db)) {
            (TypeKind::Primitive(a), TypeKind::Primitive(b)) => {
                let fraction =
                    |p: &Primitive| matches!(p, Primitive::Float(_) | Primitive::Complex(_));
                let result = match operator {
                    Operator::BitAnd
                    | Operator::BitOr
                    | Operator::BitXor
                    | Operator::LeftShift
                    | Operator::RightShift
                        if fraction(a) || fraction(b) =>
                    {
                        let found = if fraction(a) { *a } else { *b };
                        return self.bits_of_fraction(node, operator, found);
                    }
                    Operator::BitAnd
                    | Operator::BitOr
                    | Operator::BitXor
                    | Operator::LeftShift
                    | Operator::RightShift => match (a, b) {
                        (Primitive::Integer(_), Primitive::Integer(_)) if a == b => Some(*a),
                        (Primitive::Bool, Primitive::Bool)
                            if matches!(
                                operator,
                                Operator::BitAnd | Operator::BitOr | Operator::BitXor
                            ) =>
                        {
                            Some(*a)
                        }
                        _ => None,
                    },
                    Operator::MatrixMultiply => None,
                    Operator::FloorDivide | Operator::Modulo
                        if matches!(a, Primitive::Complex(_))
                            || matches!(b, Primitive::Complex(_)) =>
                    {
                        let message = format!("`{symbol}` is not defined on complex numbers");
                        return self.lowerer.error(
                            node,
                            &message,
                            "a complex number",
                            Some("Python has no `//` or `%` of complex numbers either"),
                        );
                    }
                    _ => numbers::arithmetic(operator, *a, *b),
                };
                match result {
                    Some(result) => Type::new(self.db, TypeKind::Primitive(result)),
                    None => self.mixing_error(node, symbol, *a, *b),
                }
            }
            _ if self.uncombinable(node, operator, left, right) => unknown,
            _ if let Some(result) = self.array_arithmetic(node, operator, left, right) => result,
            _ if self.is_scalar(left) && self.is_scalar(right) => {
                let message = format!(
                    "`{symbol}` cannot combine `{}` and `{}`",
                    self.show(left),
                    self.show(right)
                );
                let hint = self.combining_note(operator, left, right);
                self.lowerer
                    .error(node, &message, "no such operation", hint)
            }
            _ => unknown,
        }
    }

    /// Reports a bitwise operator or a shift given `found`, a float or complex number (roadmap
    /// 1.9.65). Before, `1.5 & 2.5` said `&` cannot mix `f64` and `f64`, which reads as two
    /// different types.
    fn bits_of_fraction(
        &mut self,
        node: NodeId,
        operator: Operator,
        found: Primitive,
    ) -> Type<'db> {
        let symbol = operator.symbol();
        let wanted = if matches!(operator, Operator::LeftShift | Operator::RightShift) {
            "whole numbers"
        } else {
            "whole numbers or `bool`s"
        };
        let message = format!("`{symbol}` needs {wanted}, found `{found}`");
        self.lowerer
            .error(node, &message, "not a whole number", None)
    }

    /// `-x`, `+x`, `~x` and `not x`.
    pub(super) fn unary(&mut self, node: NodeId) -> Type<'db> {
        let operator = self.tree.node(node).operator();
        let operand = self.child_type(node, Role::Value);
        if operator != Operator::Not
            && let Some(value) = self.tree.child(node, Role::Value)
            && self.maybe_none(value, operand)
        {
            return self.lowerer.unknown();
        }
        if let Some(result) = self.struct_unary(node, operator, operand) {
            return result;
        }
        if let Some(result) = self.unit_unary(node, operator, operand) {
            return result;
        }
        if self.is_device_array(operand) && operator != Operator::Not {
            return self.not_on_host(node, &format!("`{}`", operator.symbol()));
        }
        if self.is_text_array(operand) {
            return self.text_array_unbuilt(node, &format!("`{}`", operator.symbol()));
        }
        if self.is_optional_array(operand) {
            return self.optional_array_unary(node, operator, operand);
        }
        if matches!(operator, Operator::Negate | Operator::Plus)
            && self.number_context(operand) == Some(operand)
        {
            // A number, or a type parameter whose bound allows literals.
            return operand;
        }
        if matches!(operand.kind(self.db), TypeKind::Parameter { .. }) {
            if operator == Operator::Negate && self.trait_of(operand) == Some(Trait::VectorSpace) {
                return operand;
            }
            let message = format!(
                "`{}` does not apply to `{}`",
                operator.symbol(),
                self.show(operand)
            );
            return self.lowerer.error(
                node,
                &message,
                "the type parameter's bound does not allow it",
                None,
            );
        }
        if operator == Operator::Negate && self.is_generic_number_array(operand) {
            return operand;
        }
        if operator != Operator::Not && matches!(operand.kind(self.db), TypeKind::DataFrame { .. })
        {
            let message = format!("`{}` of a whole frame is not built yet", operator.symbol());
            let hint = "write it for each column: `df[\"total\"] = -df[\"total\"]`";
            return self
                .lowerer
                .unbuilt(node, &message, "not built yet", Some(hint));
        }
        if relations::is_open(self.db, operand) && !self.outer_kind(operand) {
            return self.lowerer.unknown();
        }
        if matches!(
            operator,
            Operator::Negate | Operator::Plus | Operator::Invert
        ) && let TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. } =
            operand.kind(self.db)
        {
            // Element by element, like the binary operators on arrays: `-a` and `+a` of numbers,
            // `~a` of `bool`s, which is `not` of each, and of integers.
            let applies = match element.kind(self.db) {
                TypeKind::Primitive(Primitive::Bool | Primitive::Integer(_))
                    if operator == Operator::Invert =>
                {
                    true
                }
                TypeKind::Primitive(primitive) if operator != Operator::Invert => {
                    numbers::is_number(*primitive)
                }
                _ => false,
            };
            if applies {
                return operand;
            }
            let label = if operator == Operator::Invert {
                "its elements are not `bool`s or integers"
            } else {
                "its elements are not numbers"
            };
            let message = format!(
                "`{}` does not apply to `{}`",
                operator.symbol(),
                self.show(operand)
            );
            return self.lowerer.error(node, &message, label, None);
        }
        self.plain_unary(node, operator, operand)
    }

    /// `-x`, `+x`, `~x` and `not x` on an operand that is not a struct, a quantity, an array
    /// or a type parameter: a `bool` for `not`, an integer for `~`, a number for `-` and `+`.
    fn plain_unary(&mut self, node: NodeId, operator: Operator, operand: Type<'db>) -> Type<'db> {
        let valid = match (operator, operand.kind(self.db)) {
            (Operator::Not, TypeKind::Primitive(Primitive::Bool))
            | (Operator::Invert, TypeKind::Primitive(Primitive::Integer(_))) => true,
            (Operator::Negate | Operator::Plus, TypeKind::Primitive(primitive)) => {
                numbers::is_number(*primitive)
            }
            (Operator::Not, _) => false,
            _ => {
                !self.is_scalar(operand) && !self.no_arithmetic(operand) && !self.sequence(operand)
            }
        };
        if !valid {
            let message = format!(
                "`{}` does not apply to `{}`",
                operator.symbol(),
                self.show(operand)
            );
            let advice = (operator == Operator::Not)
                .then(|| self.tree.child(node, Role::Value))
                .flatten()
                .and_then(|value| self.negation_note(value, operand));
            let label = "no such operation";
            return if operator == Operator::Not {
                self.lowerer.error(node, &message, label, advice.as_deref())
            } else {
                self.refused(node, (&message, label), advice.as_deref(), &[operand])
            };
        }
        if self.is_scalar(operand) {
            operand
        } else {
            self.lowerer.unknown()
        }
    }

    /// `a and b`, `a or b`: every operand is a `bool`.
    pub(super) fn boolean(&mut self, node: NodeId) -> Type<'db> {
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let symbol = self.tree.node(node).operator().symbol();
        let and = self.tree.node(node).operator() == Operator::And;
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let entry = self.state.narrowed.clone();
        for &item in &items {
            let found = self.expression(item, Some(boolean));
            // `x is not None and x > 0`: each operand runs only when those before it allow.
            let (yes, no) = self.facts(item);
            self.assume(if and { &yes } else { &no });
            if !relations::compatible(self.db, boolean, found) {
                let message = format!(
                    "`{symbol}` needs `bool` operands, found `{}`",
                    self.show(found)
                );
                let advice = self
                    .repeated_question(&items, item, and)
                    .unwrap_or_else(|| self.operand_note(item, found, !and));
                self.lowerer
                    .error(item, &message, "not a `bool`", Some(&advice));
            }
        }
        self.state.narrowed = entry;
        boolean
    }

    /// Reports a chain of `count` comparisons whose link compared arrays: an array of `bool`s
    /// has no single truth value for the next link to read.
    fn array_chain(&mut self, node: NodeId, count: usize) {
        if count > 1 {
            self.lowerer.error(
                node,
                "a chain of comparisons cannot compare arrays",
                "more than one comparison",
                Some("compare in pairs and combine them: `(a < b) & (b < c)`"),
            );
        }
    }

    /// The types of the operands of one link of a comparison: `left_node`, whose type `left` is
    /// known after the first link, and `right_node`, read in the context the left one gives.
    fn linked_operands(
        &mut self,
        operator: Operator,
        (left_node, left): (NodeId, Option<Type<'db>>),
        right_node: NodeId,
    ) -> (Type<'db>, Type<'db>) {
        match left {
            Some(left_type) => {
                let context = self.compared_context(right_node, left_type);
                let right = self.expression(right_node, context);
                (left_type, right)
            }
            None if matches!(operator, Operator::In | Operator::NotIn) => {
                self.membership_operands(left_node, right_node)
            }
            None => self.compared_operands(left_node, right_node),
        }
    }

    /// `a < b <= c`: each link compares numbers that mix, or values of one type. A single
    /// comparison with an array on either side compares element by element and gives an array
    /// of `bool`s (the `elementwise` module).
    pub(super) fn compare(&mut self, node: NodeId) -> Type<'db> {
        if let Some(contains) = self.h5by_contains(node) {
            return contains;
        }
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let Some(mut left_node) = self.tree.child(node, Role::Left) else {
            return boolean;
        };
        let comparators: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let count = comparators.len();
        let mut left: Option<Type<'db>> = None;
        for comparator in comparators {
            let operator = self.tree.node(comparator).operator();
            let Some(right_node) = self.tree.child(comparator, Role::Right) else {
                continue;
            };
            if matches!(operator, Operator::In | Operator::NotIn) && self.is_environ(right_node) {
                // `name in os.environ`: whether the variable is set.
                let name = left.unwrap_or_else(|| self.expression(left_node, None));
                let str = Type::new(self.db, TypeKind::Str);
                self.expect(left_node, str, name, "a variable's name is");
                left = Some(self.lowerer.unknown());
                left_node = right_node;
                continue;
            }
            let (left_type, right_type) =
                self.linked_operands(operator, (left_node, left), right_node);
            if let Some(dated) = self.dated_comparison(comparator, operator, left_type, right_type)
            {
                self.array_chain(node, count);
                return dated;
            }
            let sides = ((left_node, left_type), (right_node, right_type));
            if matches!(operator, Operator::Equal | Operator::NotEqual)
                && left_type == right_type
                && self.compares_no_unions(comparator, operator.symbol(), left_type)
            {
                return boolean;
            }
            if let Some(given) =
                self.struct_comparison((node, comparator), operator, sides.0, sides.1)
            {
                if count == 1 {
                    return given;
                }
                (left, left_node) = (Some(right_type), right_node);
                continue;
            }
            if count == 1
                && let Some(answer) = self.units_equal(node, operator, sides.0, sides.1)
            {
                return answer;
            }
            // Two quantities compare as their numbers, once the right one is in the left
            // one's unit; the next link of a chain sees the right one as that quantity.
            let units = self.unit_comparison(comparator, operator, sides.0, sides.1);
            let chained = units.map_or(right_type, |(_, _, chained)| chained);
            let (left_type, right_type) =
                units.map_or((left_type, right_type), |(left, right, _)| (left, right));
            if let Some(compared) =
                self.special_comparison(comparator, operator, left_type, right_type)
            {
                self.array_chain(node, count);
                return compared;
            }
            let ordering = matches!(
                operator,
                Operator::Less | Operator::LessEqual | Operator::Greater | Operator::GreaterEqual
            );
            // `in` needs a container, as Python's does (roadmap 1.9.152); see `sought`.
            let containment = matches!(operator, Operator::In | Operator::NotIn);
            let (collection, sought) = self.sought(left_type, right_type);
            let unchecked = (ordering
                && (self.maybe_none(left_node, left_type)
                    | self.maybe_none(right_node, right_type)))
                || (containment
                    && (self.maybe_none(right_node, right_type)
                        | (!collection && self.maybe_none(left_node, left_type))));
            let identity = matches!(
                operator,
                Operator::Is | Operator::IsNot | Operator::In | Operator::NotIn
            );
            self.json_is_none(comparator, operator, (left_node, left_type), right_type);
            if !unchecked
                && !identity
                && let Some(array) =
                    self.array_comparison(comparator, operator, left_type, right_type)
            {
                // Element by element, giving an array, which no further link can read.
                self.array_chain(node, count);
                return array;
            }
            if !unchecked && !identity {
                self.comparable(comparator, operator, left_type, right_type);
            }
            if matches!(operator, Operator::In | Operator::NotIn)
                && let Some(sought) = sought
            {
                self.dict_contains(left_node, sought, right_type);
                self.contains(comparator, sought, right_type, unchecked);
            }
            left = Some(chained);
            left_node = right_node;
        }
        boolean
    }

    /// Checks that `collection`, the type on the right of the `in` of the link `link`, may hold a
    /// value of type `sought`, unless the link is `unchecked` for an operand that may be `None`.
    fn contains(
        &mut self,
        link: NodeId,
        sought: Type<'db>,
        collection: Type<'db>,
        unchecked: bool,
    ) {
        self.array_contains(link, sought, collection);
        if !unchecked && !self.mixed_membership(link, sought, collection) {
            self.never_found(link, sought, collection);
        }
    }
}
