//! Patterns on a list (language reference, "Syntax", "Patterns on lists"; roadmap 1.7.121.8): one
//! comparison of the length, then a test of each item in place. A `*rest` becomes a new list only
//! once its whole pattern matched, so a case that is not taken copies nothing.

use crate::builder::Builder;
use crate::patterns::{Capture, Part};
use mir::{
    BinaryOperator, BlockId, Constant, Local, Operand, Place, Projection, Rvalue, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::Type;

/// The items of a list that a `*rest` stands for.
pub(crate) struct Rest {
    /// The list matched.
    list: Place,
    /// The index of the first of them, a constant.
    start: Local,
    /// The length of the list.
    length: Local,
    /// How many items the pattern has around the `*rest`.
    around: i128,
}

impl<'db> Builder<'db> {
    /// [`test`](Self::test) of `[a, *rest, b]`, `pattern`, on the list at `place`, of type `ty`:
    /// its length first, then the items before the star, counted from the start, and those after
    /// it, counted from the end.
    pub(crate) fn list_test(
        &mut self,
        pattern: NodeId,
        place: &Place,
        ty: Type<'db>,
        fail: BlockId,
        captures: &mut Vec<Capture<'db>>,
    ) -> bool {
        let Some(item) = self.list_element(ty, pattern) else {
            return false;
        };
        let written: Vec<NodeId> = self.tree.children_with(pattern, Role::Item).collect();
        let is_star = |&part: &NodeId| self.tree.kind(part) == SyntaxKind::PatternStar;
        let star = written.iter().position(is_star);
        let count = i128::try_from(written.len()).unwrap_or(i128::MAX);
        let around = if star.is_some() { count - 1 } else { count };
        let int = self.int_type();
        let length = self.temporary(int, pattern);
        let found = self.length(place, ty, 0, pattern);
        self.assign(Place::from(length), Rvalue::Use(found), pattern);
        let operator = if star.is_some() {
            BinaryOperator::GreaterEqual
        } else {
            BinaryOperator::Equal
        };
        let wanted = Operand::Constant(Constant::integer(int, around));
        let fits = self.compare_locals(operator, length, Some(wanted), pattern);
        self.then(pattern, |then| TerminatorKind::Branch {
            condition: Operand::Copy(Place::from(fits)),
            then,
            otherwise: fail,
        });
        for (position, (at, &part)) in (0..).zip(written.iter().enumerate()) {
            if star == Some(at) {
                if let Some(name) = self.tree.child(part, Role::Name) {
                    let rest = Rest {
                        list: place.clone(),
                        start: self.integer_local(position, part),
                        length,
                        around,
                    };
                    captures.push((name, Part::Rest(rest), ty));
                }
                continue;
            }
            let index = if star.is_some_and(|star| star < at) {
                // Counted from the end: the length is at least `around`, so it is not negative.
                let back = self.integer_local(count - position, part);
                self.binary_locals(BinaryOperator::Subtract, (length, back), int, part)
            } else {
                self.integer_local(position, part)
            };
            let held = place.clone().project(Projection::Index(vec![index]));
            if !self.test(part, held, item, fail, captures) {
                return false;
            }
        }
        true
    }

    /// Stores the items `rest` stands for in the capture `name`, as a new list of type `ty`.
    ///
    /// Cost: one pass over the items taken, with the appends that grow the new list. The checker
    /// refuses items other than copy types and texts.
    pub(crate) fn rest_capture(&mut self, name: NodeId, rest: &Rest, ty: Type<'db>) {
        let Some(variable) = self.target_variable(name) else {
            return;
        };
        if !self.copyable_elements(ty, "*rest", name) {
            return;
        }
        let around = self.integer_local(rest.around, name);
        let int = self.int_type();
        let count = self.binary_locals(BinaryOperator::Subtract, (rest.length, around), int, name);
        let list = Place::from(self.temporary(ty, name));
        self.assign(list.clone(), Rvalue::Aggregate(ty, Vec::new()), name);
        self.loop_nest(
            &[Operand::Copy(Place::from(count))],
            &mut Vec::new(),
            name,
            &mut |builder, at| {
                let index =
                    builder.binary_locals(BinaryOperator::Add, (rest.start, at[0]), int, name);
                let from = rest.list.clone().project(Projection::Index(vec![index]));
                builder.append_copy(&list, from, ty, name);
            },
        );
        let wanted = self.local_type(variable);
        let value = self.convert(Operand::Move(list), ty, wanted, name);
        self.replace(Place::from(variable), value, name);
    }

    /// The integer `value` in a new `int` local, as an index is given.
    fn integer_local(&mut self, value: i128, node: NodeId) -> Local {
        let int = self.int_type();
        let local = self.temporary(int, node);
        let constant = Operand::Constant(Constant::integer(int, value));
        self.assign(Place::from(local), Rvalue::Use(constant), node);
        local
    }
}
