//! `str` values (decision 0022). Building one: an f-string (the `formatted` module), a `copy()` of
//! a `str` and `a + b` all lower to one [`Format`](Rvalue::Format) rvalue, whose pieces are literal
//! text and values read in place, each with its format specification. Reading one: comparisons,
//! `in` and `len` call the runtime through [`Builtin::CompareStr`], [`Builtin::ContainsStr`] and
//! [`Builtin::LengthStr`], with each string borrowed where it is (roadmap 1.13.2).

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Operand, Piece, Place, Rvalue, TerminatorKind,
    TextMethod, UnaryOperator,
};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{FormatSpec, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Writes a new `str` holding the text of each of `values` in order into `place`: one value
    /// for `copy()`, two for `a + b`.
    pub(crate) fn joined(&mut self, place: Place, values: &[NodeId], node: NodeId) {
        let pieces = values
            .iter()
            .map(|&value| Piece::Value(self.borrow(value), FormatSpec::default()))
            .collect();
        self.assign(place, Rvalue::Format(pieces), node);
    }

    /// `target += value` on a `str`, where `target` is a variable, a field or an element,
    /// `w[0] += "q"`. See [`append_values`](Self::append_values).
    pub(crate) fn append_text(&mut self, target: NodeId, value: NodeId, statement: NodeId) {
        if let Some(place) = self.place(target) {
            self.append_values(&place, &[value], statement);
        }
    }

    /// The values that `target = value` adds to the end of a `str` variable: `a` and `b` of
    /// `s = s + a + b`, which is `s += a + b` with no text made in between. `None` for any other
    /// assignment, and when a value reads `target` itself, which adding the one before it would
    /// change.
    pub(crate) fn values_appended(&self, target: NodeId, value: NodeId) -> Option<Vec<NodeId>> {
        let named = |node: NodeId| {
            self.tree.kind(node) == SyntaxKind::Name && self.text_of(node) == self.text_of(target)
        };
        let is_text = |node: NodeId| matches!(self.ty(node).kind(self.db), TypeKind::Str);
        let mut values = Vec::new();
        let mut left = value;
        while self.tree.kind(left) == SyntaxKind::BinaryOperation
            && self.tree.node(left).operator() == Operator::Add
        {
            let right = self.tree.child(left, Role::Right)?;
            if !is_text(right) || self.holds(right, &named) {
                return None;
            }
            values.push(right);
            left = self.tree.child(left, Role::Left)?;
        }
        values.reverse();
        (named(target) && named(left) && is_text(left) && !values.is_empty()).then_some(values)
    }

    /// Whether `found` is true of `node` or of anything inside it.
    fn holds(&self, node: NodeId, found: &impl Fn(NodeId) -> bool) -> bool {
        found(node)
            || self
                .tree
                .children(node)
                .any(|child| self.holds(child, found))
    }

    /// Adds the text of each of `values` to the end of the `str` at `place`, where it is, by
    /// [`TextMethod::Append`]. Every value is computed before the text changes, so one that
    /// raises leaves it as it was.
    ///
    /// Cost: in proportion to the text added, on average, as in `CPython`. A value read from the
    /// variable `place` is in, such as `s += s`, is copied first.
    pub(crate) fn append_values(&mut self, place: &Place, values: &[NodeId], statement: NodeId) {
        let mut added = Vec::new();
        for &value in values {
            let mut source = self.borrow(value);
            if source.local == place.local {
                let copy = self.temporary(self.ty(value), value);
                let pieces = vec![Piece::Value(source, FormatSpec::default())];
                self.assign(Place::from(copy), Rvalue::Format(pieces), value);
                self.drop_later(copy);
                source = Place::from(copy);
            }
            added.push(source);
        }
        for source in added {
            let nothing = self.temporary(Type::new(self.db, TypeKind::None), statement);
            self.builtin_call(
                Builtin::Text(TextMethod::Append),
                vec![Argument::InOut(place.clone()), Argument::Borrow(source)],
                Place::from(nothing),
                statement,
            );
        }
    }

    /// One link of a comparison chain between two `str`s, or two `Path`s compared with `==` or
    /// `!=`, `left op right`, into the `bool` at
    /// `place`. `==`, `!=`, `<`, `<=`, `>` and `>=` compare the three-way order
    /// [`Builtin::CompareStr`] gives with 0; `in` and `not in` ask [`Builtin::ContainsStr`]
    /// whether `left` occurs in `right`. `previous` is the left string when the link before
    /// borrowed it, so a chain reads each operand once. Returns the right string, for the next
    /// link.
    pub(crate) fn text_comparison(
        &mut self,
        place: Place,
        operator: Operator,
        (left, right): (NodeId, NodeId),
        previous: Option<Operand<'db>>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        // A `Path` compares as its text does (`Builder::text_place`).
        let (left_type, right_type) = (self.ty(left), self.ty(right));
        let left = if let Some(Operand::Copy(place)) = previous {
            place
        } else {
            let place = self.borrow(left);
            self.text_place(place, left_type)
        };
        let right = self.borrow(right);
        let right = self.text_place(right, right_type);
        let returned = Some(Operand::Copy(right.clone()));
        if matches!(operator, Operator::In | Operator::NotIn) {
            let arguments = vec![Argument::Borrow(right), Argument::Borrow(left)];
            if operator == Operator::In {
                self.text_call(place, Builtin::ContainsStr, arguments, node);
            } else {
                let found = self.temporary(self.boolean_type(), node);
                self.text_call(Place::from(found), Builtin::ContainsStr, arguments, node);
                let found = Operand::Copy(Place::from(found));
                self.assign(place, Rvalue::Unary(UnaryOperator::Not, found), node);
            }
            return returned;
        }
        let compared = match operator {
            Operator::Equal => BinaryOperator::Equal,
            Operator::NotEqual => BinaryOperator::NotEqual,
            Operator::Less => BinaryOperator::Less,
            Operator::LessEqual => BinaryOperator::LessEqual,
            Operator::Greater => BinaryOperator::Greater,
            Operator::GreaterEqual => BinaryOperator::GreaterEqual,
            _ => {
                self.unsupported(node, &format!("`{}` on strings", operator.symbol()));
                return None;
            }
        };
        let int = self.int_type();
        let order = self.temporary(int, node);
        let arguments = vec![Argument::Borrow(left), Argument::Borrow(right)];
        self.text_call(Place::from(order), Builtin::CompareStr, arguments, node);
        let zero = Operand::Constant(self.number_constant(int, 0));
        let order = Operand::Copy(Place::from(order));
        self.assign(place, Rvalue::Binary(compared, order, zero), node);
        returned
    }

    /// `len(text)` of a `str` into `place`: its number of characters, through
    /// [`Builtin::LengthStr`].
    pub(crate) fn text_length(&mut self, place: Place, text: NodeId, node: NodeId) {
        let text = self.borrow(text);
        self.text_call(
            place,
            Builtin::LengthStr,
            vec![Argument::Borrow(text)],
            node,
        );
    }

    /// Whether the two `str`s `arguments` names are equal, into the `bool` at `place`.
    pub(crate) fn text_equal(&mut self, place: Place, arguments: Vec<Argument<'db>>, node: NodeId) {
        let int = self.int_type();
        let order = self.temporary(int, node);
        self.text_call(Place::from(order), Builtin::CompareStr, arguments, node);
        let zero = Operand::Constant(self.number_constant(int, 0));
        let order = Operand::Copy(Place::from(order));
        self.assign(
            place,
            Rvalue::Binary(BinaryOperator::Equal, order, zero),
            node,
        );
    }

    /// `place = builtin(arguments…)`, for a built-in over `str`s, which cannot fail.
    pub(crate) fn text_call(
        &mut self,
        place: Place,
        builtin: Builtin,
        arguments: Vec<Argument<'db>>,
        node: NodeId,
    ) {
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Builtin(builtin),
                arguments,
                destination: place,
                target: next,
                error: None,
            },
            node,
        );
        self.start(next);
    }
}
