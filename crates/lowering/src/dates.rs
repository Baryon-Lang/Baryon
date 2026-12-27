//! Arrays of Python's `datetime`s and `timedelta`s, which a frame's column of them is (roadmap
//! 3.13.60).
//!
//! Rows of such a column are chosen, copied and filled like those of any other array of a copy
//! type. What needs the class's own arithmetic is a call of the library's
//! `<std>/frame_dates.byn`: an operator with an array of them on either side, `min` and `max`,
//! the numbers a sort orders them by, stacking two columns, and the text `print` and `to_csv`
//! write. A single value beside an array is handed over as an array of one, so each operator has
//! one function for every pairing.

use crate::builder::Builder;
use crate::text_arrays::comparison_number;
use mir::Local;
use mir::{Argument, Callee, Constant, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Type, TypeKind};

/// The library's file of functions for arrays of dates and spans.
const DATES: &str = "frame_dates";

/// Which of the two classes an array holds.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dated {
    /// `datetime`, of `<std>/datetime.byn`.
    Moment,
    /// `timedelta`, of `<std>/datetime_spans.byn`.
    Span,
}

impl<'db> Builder<'db> {
    /// Which class `ty` is when it is Python's `datetime` or `timedelta`, and `None` for any other
    /// type.
    pub(crate) fn dated(&self, ty: Type<'db>) -> Option<Dated> {
        let TypeKind::Struct(class) = ty.kind(self.db) else {
            return None;
        };
        if !class.arguments.is_empty() {
            return None;
        }
        let source = class.file.source(self.db);
        let tree = self.db.parse(class.file).tree();
        match (source.name(), tree.text(class.name, source.text())) {
            ("<std>/datetime.byn", "datetime") => Some(Dated::Moment),
            ("<std>/datetime_spans.byn", "timedelta") => Some(Dated::Span),
            _ => None,
        }
    }

    /// Calls the function `name` of the library's file for dates with `type_arguments`, borrowing
    /// each of `arguments`, and gives the temporary of type `returns` that holds its result, which
    /// the caller owns. `None` after reporting at `node` that the library is missing.
    pub(crate) fn dated_call(
        &mut self,
        (name, type_arguments): (&str, Vec<Type<'db>>),
        arguments: Vec<Place>,
        returns: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let Some(item) = self.library_function(DATES, name) else {
            self.unsupported(node, "a column of dates without the standard library");
            return None;
        };
        let result = self.temporary(returns, node);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Function {
                item,
                type_arguments,
            },
            arguments: arguments.into_iter().map(Argument::Borrow).collect(),
            destination: Place::from(result),
            target: next,
            error: None,
        });
        Some(result)
    }

    /// The text of the array of dates or spans at `place`, of type `ty`, as `print` and an f-string
    /// write it, dropped when the statement ends; `None` for any other value and after a report.
    pub(crate) fn dated_text(
        &mut self,
        place: &Place,
        ty: Type<'db>,
        node: NodeId,
    ) -> Option<Place> {
        if self.rank(ty) != 1 || !matches!(ty.kind(self.db), TypeKind::Array { .. }) {
            return None;
        }
        let name = match self.dated(self.element(ty))? {
            Dated::Moment => "moments_shown",
            Dated::Span => "spans_shown",
        };
        let text = Type::new(self.db, TypeKind::Str);
        let shown = self.dated_call((name, Vec::new()), vec![place.clone()], text, node)?;
        self.drop_later(shown);
        Some(Place::from(shown))
    }

    /// The operator and the two sides of `node` when it is a comparison or an arithmetic operator
    /// with an array of dates or spans on either side.
    fn dated_sides(&self, node: NodeId) -> Option<(Operator, NodeId, NodeId)> {
        let (operator, left, right) = match self.tree.kind(node) {
            SyntaxKind::Compare => self.compared(node)?,
            SyntaxKind::BinaryOperation => (
                self.tree.node(node).operator(),
                self.tree.child(node, Role::Left)?,
                self.tree.child(node, Role::Right)?,
            ),
            _ => return None,
        };
        let holds = |side| {
            let ty = self.ty(side);
            self.is_array(ty) && self.dated(self.element(ty)).is_some()
        };
        (holds(left) || holds(right)).then_some((operator, left, right))
    }

    /// Whether `node` is an operator or a comparison of an array of dates or spans, element by
    /// element, `df.when >= start` or `df.when - start`.
    pub(crate) fn is_dated_operation(&self, node: NodeId) -> bool {
        self.dated_sides(node).is_some()
    }

    /// The operator or comparison `node`, for which [`Builder::is_dated_operation`] holds, into
    /// `place`, as a new array. Two arrays of different lengths panic, as two arrays of numbers do.
    /// Cost: one pass on every core, with a few divisions for each `datetime`.
    pub(crate) fn dated_operation(&mut self, place: Place, node: NodeId) {
        let Some((operator, left, right)) = self.dated_sides(node) else {
            return;
        };
        let sides = [left, right].map(|side| {
            let element = self.element(self.ty(side));
            (self.dated(element), element)
        });
        let back = operator == Operator::Subtract;
        let (name, rest) = match (sides[0].0, sides[1].0, operator) {
            (Some(Dated::Moment), Some(Dated::Moment), Operator::Subtract) => {
                ("moments_apart", None)
            }
            (Some(Dated::Moment), Some(Dated::Span), Operator::Add | Operator::Subtract) => {
                ("moments_moved", Some(self.held_flag(back, node)))
            }
            (Some(Dated::Span), Some(Dated::Span), Operator::Add | Operator::Subtract) => {
                ("spans_added", Some(self.held_flag(back, node)))
            }
            (Some(Dated::Span), Some(Dated::Span), Operator::Divide) => ("spans_divided", None),
            (Some(one), _, _) => {
                let Some(how) = comparison_number(operator, false) else {
                    return self.unsupported(node, "this operator on an array of dates");
                };
                let int = self.int_type();
                let how = self.held(int, Operand::Constant(Constant::integer(int, how)), node);
                let name = match one {
                    Dated::Moment => "moments_compared",
                    Dated::Span => "spans_compared",
                };
                (name, Some(how))
            }
            _ => return self.unsupported(node, "this operator on an array of dates"),
        };
        let Some(one) = self.dated_side(left, sides[0].1) else {
            return;
        };
        let Some(other) = self.dated_side(right, sides[1].1) else {
            return;
        };
        let (left_type, right_type) = (self.ty(left), self.ty(right));
        if self.is_array(left_type) && self.is_array(right_type) {
            let expected = self.length(&one, left_type, 0, node);
            let found = self.length(&other, right_type, 0, node);
            self.same_length(0, expected, found, node);
        }
        let mut arguments = vec![one, other];
        arguments.extend(rest.map(Place::from));
        let returns = self.ty(node);
        if let Some(result) = self.dated_call((name, Vec::new()), arguments, returns, node) {
            self.assign(place, Rvalue::Use(Operand::Move(Place::from(result))), node);
        }
    }

    /// The operand `side` of an operator on an array of `element`s, as an array: the array itself,
    /// or a new one that holds the single value, dropped when the statement ends. `None` after a
    /// report.
    fn dated_side(&mut self, side: NodeId, element: Type<'db>) -> Option<Place> {
        if self.is_array(self.ty(side)) {
            return Some(self.borrow(side));
        }
        let value = self.operand(side);
        let value = self.held(element, value, side);
        let int = self.int_type();
        let one = self.held(int, Operand::Constant(Constant::integer(int, 1)), side);
        let arguments = vec![Place::from(one), Place::from(value)];
        let array = self.array_of(element);
        let array = self.frame_call("repeated", vec![element], arguments, array, side)?;
        self.drop_later(array);
        Some(Place::from(array))
    }

    /// A whole number for each element of the array of `element`s at `values`, in the order of the
    /// dates or spans, by which a sort orders them and a group finds its earliest and latest. The
    /// new array is dropped when the statement ends. Cost: one pass and 8 bytes for each element.
    /// `None` after a report.
    pub(crate) fn dated_ranks(
        &mut self,
        values: Place,
        element: Dated,
        node: NodeId,
    ) -> Option<Place> {
        let name = match element {
            Dated::Moment => "moments_ranked",
            Dated::Span => "spans_ranked",
        };
        let positions = self.positions_type();
        let ranks = self.dated_call((name, Vec::new()), vec![values], positions, node)?;
        self.drop_later(ranks);
        Some(Place::from(ranks))
    }

    /// The columns `parts` of `element`s, dates or spans, of which there are at least two, end to
    /// end as a new column, which the caller owns. The steps on the way are dropped when the
    /// statement ends. `None` after a report.
    pub(crate) fn dates_joined(
        &mut self,
        parts: Vec<Place>,
        element: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let array = self.array_of(element);
        let mut parts = parts.into_iter();
        let mut whole = parts.next()?;
        let mut newest = None;
        for part in parts {
            let joined = ("dates_joined", vec![element]);
            let next = self.dated_call(joined, vec![whole, part], array, node)?;
            if let Some(step) = newest.replace(next) {
                self.drop_later(step);
            }
            whole = Place::from(next);
        }
        newest
    }

    /// The earliest or shortest element, when `smallest`, or else the latest or longest one, of
    /// the array of dates or spans at `source`, of type `ty`, into `place`; the first of equal
    /// ones. An empty array panics, as one of numbers does.
    pub(crate) fn dated_extreme(
        &mut self,
        place: Place,
        smallest: bool,
        of: (Place, Type<'db>, Dated),
        node: NodeId,
    ) {
        let source = of.0.clone();
        if let Some(row) = self.dated_extreme_row(smallest, of, node) {
            let found = source.project(Projection::Index(vec![row]));
            self.assign(place, Rvalue::Use(Operand::Copy(found)), node);
        }
    }

    /// The position of the element that [`dated_extreme`](Self::dated_extreme) gives, as `argmin`
    /// and `argmax` do. An empty array panics. `None` after a report.
    pub(crate) fn dated_extreme_row(
        &mut self,
        smallest: bool,
        (source, ty, element): (Place, Type<'db>, Dated),
        node: NodeId,
    ) -> Option<Local> {
        let length = self.length(&source, ty, 0, node);
        self.not_empty(&[length], false, node);
        let ranks = self.dated_ranks(source, element, node)?;
        let arguments = vec![ranks, Place::from(self.held_flag(!smallest, node))];
        let int = self.int_type();
        self.dated_call(("extreme_row", Vec::new()), arguments, int, node)
    }
}
