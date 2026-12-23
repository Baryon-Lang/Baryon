//! `str` values (decision 0022). Building one: an f-string, a `copy()` of a `str` and `a + b`
//! all lower to one [`Format`](Rvalue::Format) rvalue, whose pieces are literal text and values
//! read in place, each with its format specification. Reading one: comparisons, `in` and `len`
//! call the runtime through [`Builtin::CompareStr`], [`Builtin::ContainsStr`] and
//! [`Builtin::LengthStr`], with each string borrowed where it is (roadmap 1.13.2).

use crate::builder::Builder;
use crate::escapes::{self, string};
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Operand, Piece, Place, Rvalue, TerminatorKind,
    UnaryOperator,
};
use syntax::{Flags, NodeId, Operator, Role, SyntaxKind};
use types::FormatSpec;

impl<'db> Builder<'db> {
    /// Writes the f-string `node` into `place`: its literal text and each interpolated value with
    /// its specification, which the checker has checked against the value's type.
    pub(crate) fn formatted(&mut self, place: Place, node: NodeId) {
        let mut pieces = Vec::new();
        if self.formatted_pieces(&mut pieces, node) {
            self.assign(place, Rvalue::Format(pieces), node);
        }
    }

    /// Appends the pieces of the f-string `node` to `pieces`: its literal text and each
    /// interpolated value with its specification. `false` after a report.
    pub(crate) fn formatted_pieces(&mut self, pieces: &mut Vec<Piece>, node: NodeId) -> bool {
        let raw = self
            .text_of(node)
            .chars()
            .take_while(|&letter| letter != '"' && letter != '\'')
            .any(|letter| letter.eq_ignore_ascii_case(&'r'));
        let items: Vec<NodeId> = self.tree.children(node).collect();
        for item in items {
            match self.tree.kind(item) {
                SyntaxKind::StringLiteral => {
                    let Some(text) = string(self.text_of(item)) else {
                        self.unsupported(item, "strings with `\\N{…}` escapes or a `b` prefix");
                        return false;
                    };
                    pieces.push(Piece::Text(text));
                }
                SyntaxKind::FormattedText => {
                    let Some(text) = escapes::formatted(self.text_of(item), raw) else {
                        self.unsupported(item, "f-string text with `\\N{…}` escapes");
                        return false;
                    };
                    pieces.push(Piece::Text(text));
                }
                SyntaxKind::Interpolation => {
                    let flags = self.tree.node(item).flags();
                    if flags.contains(Flags::CONVERT_ASCII) {
                        self.unsupported(item, "`!a` in an f-string");
                        return false;
                    }
                    let Some(value) = self.tree.child(item, Role::Value) else {
                        return false;
                    };
                    let Some(spec) = self.format_spec(item) else {
                        return false;
                    };
                    self.converted_pieces(pieces, item, value, spec);
                }
                _ => {
                    self.unsupported(item, "this part of an f-string");
                    return false;
                }
            }
        }
        true
    }

    /// Appends the pieces that write the value of `node` as `print` shows it, or as `spec`
    /// says, to `pieces`: what `f"{node}"` holds, and the message of a failed `assert`.
    pub(crate) fn shown_pieces(&mut self, pieces: &mut Vec<Piece>, node: NodeId, spec: FormatSpec) {
        // A unit is its name, and a quantity is followed by its unit (0078).
        let unit = self.unit_text(node);
        if let Some((name, true)) = unit {
            pieces.push(Piece::Text(name));
            return;
        }
        // A `Path` is formatted as its text, as Python's `str(path)`.
        let ty = self.ty(node);
        let place = self.borrow(node);
        pieces.push(Piece::Value(self.shown_place(node, place, ty), spec));
        pieces.extend(unit.map(|(suffix, _)| Piece::Text(suffix)));
    }

    /// `str(value)` into `place`: a new `str` with the text `print` and `f"{value}"` write
    /// (roadmap 1.7.68).
    ///
    /// Cost: one new string; `value` is only read.
    pub(crate) fn text_of_value(&mut self, place: Place, value: NodeId, node: NodeId) {
        let mut pieces = Vec::new();
        self.shown_pieces(&mut pieces, value, FormatSpec::default());
        self.assign(place, Rvalue::Format(pieces), node);
    }

    /// Writes a new `str` holding the text of each of `values` in order into `place`: one value
    /// for `copy()`, two for `a + b`.
    pub(crate) fn joined(&mut self, place: Place, values: &[NodeId], node: NodeId) {
        let pieces = values
            .iter()
            .map(|&value| Piece::Value(self.borrow(value), FormatSpec::default()))
            .collect();
        self.assign(place, Rvalue::Format(pieces), node);
    }

    /// `target += value` on a `str`: the joined text is built into a temporary, reading the old
    /// text, then replaces it, as Python's `s = s + value` does. `target` is a variable, a
    /// field or an element, `w[0] += "q"`.
    ///
    /// Cost: one new string the length of both; the old one is freed.
    pub(crate) fn append_text(&mut self, target: NodeId, value: NodeId, statement: NodeId) {
        let Some(place) = self.place(target) else {
            return;
        };
        let ty = self.ty(target);
        let added = self.borrow(value);
        let pieces = vec![
            Piece::Value(place.clone(), FormatSpec::default()),
            Piece::Value(added, FormatSpec::default()),
        ];
        let joined = self.temporary(ty, statement);
        self.assign(Place::from(joined), Rvalue::Format(pieces), statement);
        self.replace(place, Operand::Move(Place::from(joined)), statement);
    }

    /// The specification of the interpolation `node`, the default when it has none, or `None`
    /// after reporting one this slice does not lower: one with a value inside, `{x:{width}}`.
    fn format_spec(&mut self, node: NodeId) -> Option<FormatSpec> {
        let Some(format) = self.tree.child(node, Role::Format) else {
            return Some(FormatSpec::default());
        };
        let mut text = String::new();
        let parts: Vec<NodeId> = self.tree.children(format).collect();
        for part in parts {
            if self.tree.kind(part) != SyntaxKind::FormattedText {
                self.unsupported(part, "a value inside a format specification");
                return None;
            }
            text.push_str(self.text_of(part));
        }
        // The checker reported a specification that does not parse.
        FormatSpec::parse(&text).ok()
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
