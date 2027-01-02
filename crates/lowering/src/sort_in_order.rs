//! The sorts of a list by a key that need no list of keys, or no sort at all (roadmap
//! `1.7.144`): elements in order already, elements that fall all the way, a sorted list with new
//! elements at its end, and a short list. Any other is left to the `sort_keys` module.
//!
//! Each compares elements, or their keys, where they are, two at a time, as Python does. That is
//! the fastest way when few comparisons are needed, and in lists this common it is few: `n - 1`
//! for a list in order, where the look ends at the first element that is not, so a list in no
//! order pays for two or three.
//!
//! Every sort keeps the order of equal elements and puts NaN last, the rules of `sorted`. A NaN
//! has no place that comparisons can find, so a new element that holds one is left to
//! `sort_keys` too.

use crate::builder::Builder;
use crate::item_comparisons::Compared;
use crate::sequence_comparisons::Walk;
use mir::{
    Argument, BinaryOperator, BlockId, Callee, Constant, Local, Operand, Place, Projection, Rvalue,
    TerminatorKind,
};
use syntax::NodeId;
use types::{Type, TypeKind};

/// A sort whose elements are compared where they are.
pub(crate) struct Sorting<'db> {
    /// The lists that hold the keys, each with the type of its elements: the keys of the element
    /// at `i` are what each holds at `i`, and the first that differs decides.
    pub(crate) keys: Vec<(Compared<'db>, Type<'db>)>,
    /// How many elements there are.
    pub(crate) count: Local,
    /// The `bool` that says to sort from the largest.
    pub(crate) reverse: Local,
    /// The positions of the elements: rising at first, in the order of the sort at the end.
    pub(crate) order: Local,
    /// The call of `sorted` or `list.sort`.
    pub(crate) node: NodeId,
}

/// The first positions of an order, those from `base` up to but not with `end`, which are sorted.
#[derive(Clone, Copy)]
struct Run {
    /// Where they begin.
    base: Local,
    /// Where they end.
    end: Local,
}

impl<'db> Builder<'db> {
    /// Sorts the positions of `sorting` when one of this module's ways is the fastest, and goes to
    /// `done`. Goes on in a new block, started here, when none is: the positions still rise then.
    ///
    /// Cost: a comparison for each element that is in order, up to the first that is not; about
    /// `log2 n` for each new element. No key is copied.
    pub(crate) fn sort_in_order(&mut self, sorting: &Sorting<'db>, done: BlockId) -> Option<()> {
        let node = sorting.node;
        let (int, boolean) = (self.int_type(), self.boolean_type());
        let settled = self.agreeing(sorting, false);
        let arguments = [settled, sorting.count].map(Place::from).to_vec();
        let way = self.frame_call("sort_way", Vec::new(), arguments, int, node)?;
        let (inserted, falling, left) = (self.new_block(), self.new_block(), self.new_block());
        for (wanted, target) in [(0, done), (1, inserted)] {
            let next = self.new_block();
            self.branch_on((way, wanted), (target, next), node);
            self.start(next);
        }
        self.branch_on((way, 2), (falling, left), node);

        self.start(falling);
        let settled_down = self.agreeing(sorting, true);
        let arguments = [settled_down, sorting.count].map(Place::from).to_vec();
        let all = self.frame_call("sort_done", Vec::new(), arguments, boolean, node)?;
        let turned = self.new_block();
        self.branch(Operand::Copy(Place::from(all)), (turned, left), node);
        self.start(turned);
        self.order_call("sort_turned", sorting, &[])?;
        self.terminate(TerminatorKind::Goto(done), node);

        self.start(inserted);
        self.leave_on_a_nan(sorting, settled, left);
        self.enter();
        self.insert_new(sorting, settled)?;
        self.leave(node);
        self.terminate(TerminatorKind::Goto(done), node);
        self.start(left);
        Some(())
    }

    /// How many elements from the first are in the order of the sort, or, when `falling`, in the
    /// strict opposite of it; 1 for an empty list.
    fn agreeing(&mut self, sorting: &Sorting<'db>, falling: bool) -> Local {
        let node = sorting.node;
        let at = self.position_held(1, node);
        let (test, compare) = (self.new_block(), self.new_block());
        let (next, end) = (self.new_block(), self.new_block());
        self.terminate(TerminatorKind::Goto(test), node);
        self.start(test);
        self.loop_test(
            (BinaryOperator::Less, at, sorting.count, compare, end),
            node,
        );
        self.start(compare);
        let before = self.position_by((at, BinaryOperator::Subtract, 1), node);
        let agrees = if falling {
            self.keys_compare(sorting, BinaryOperator::Less, (at, before))
        } else {
            self.keys_compare(sorting, BinaryOperator::LessEqual, (before, at))
        };
        self.branch(Operand::Copy(agrees), (next, end), node);
        self.start(next);
        self.add_one(at, node);
        self.terminate(TerminatorKind::Goto(test), node);
        self.start(end);
        at
    }

    /// Goes to `left` when an element from the position `from` on has a NaN in its keys: such a key
    /// is not even `<=` itself.
    fn leave_on_a_nan(&mut self, sorting: &Sorting<'db>, from: Local, left: BlockId) {
        if !sorting.keys.iter().any(|(_, ty)| self.holds_float(*ty)) {
            return;
        }
        let node = sorting.node;
        self.positions_from(from, sorting.count, node, &mut |builder, at| {
            let whole = builder.keys_compare(sorting, BinaryOperator::LessEqual, (at, at));
            let next = builder.new_block();
            builder.branch(Operand::Copy(whole), (next, left), node);
            builder.start(next);
        });
    }

    /// Whether a value of type `ty` can hold a NaN: a float, or a tuple with one in it.
    fn holds_float(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Tuple(items) => items.iter().any(|&item| self.holds_float(item)),
            _ => self.is_float(ty),
        }
    }

    /// Sorts the elements from the position `settled` on into the sorted ones before it. In a short
    /// list each is put in its place in turn. In a long one the new elements are first sorted among
    /// themselves, so the many before them move once.
    fn insert_new(&mut self, sorting: &Sorting<'db>, settled: Local) -> Option<()> {
        let node = sorting.node;
        let (int, positions) = (self.int_type(), self.positions_type());
        let arguments = [settled, sorting.count].map(Place::from).to_vec();
        let base = self.frame_call("sort_base", Vec::new(), arguments, int, node)?;
        let mut reported = false;
        self.positions_from(settled, sorting.count, node, &mut |builder, at| {
            let slot = builder.slot(sorting, Run { base, end: at }, at);
            reported |= slot
                .and_then(|slot| builder.order_call("sort_insert", sorting, &[slot, at]))
                .is_none();
        });
        if reported {
            return None;
        }
        let arguments = [sorting.order, base].map(Place::from).to_vec();
        let new = self.frame_call("sort_new", Vec::new(), arguments, positions, node)?;
        self.drop_later(new);
        // The last new element first: each moves the elements after it to where they stay.
        let length = self.length(&Place::from(new), positions, 0, node);
        let left = self.held(int, length, node);
        let end = self.held(int, Operand::Copy(Place::from(base)), node);
        let zero = self.position_held(0, node);
        let (test, body, after) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(TerminatorKind::Goto(test), node);
        self.start(test);
        self.loop_test((BinaryOperator::Greater, left, zero, body, after), node);
        self.start(body);
        let last = self.position_by((left, BinaryOperator::Subtract, 1), node);
        let from = Place::from(new).project(Projection::Index(vec![last]));
        let position = self.held(int, Operand::Copy(from), node);
        let slot = self.slot(sorting, Run { base: zero, end }, position)?;
        self.order_call("sort_merge", sorting, &[slot, end, left, position])?;
        for (counter, now) in [(end, slot), (left, last)] {
            let now = Rvalue::Use(Operand::Copy(Place::from(now)));
            self.assign(Place::from(counter), now, node);
        }
        self.terminate(TerminatorKind::Goto(test), node);
        self.start(after);
        Some(())
    }

    /// Where in the sorted `run` of the order the element at `position` belongs: after every
    /// element that is not after it, so equal ones keep their order. Cost: `log2` of the run's
    /// length comparisons.
    fn slot(&mut self, sorting: &Sorting<'db>, run: Run, position: Local) -> Option<Local> {
        let node = sorting.node;
        let int = self.int_type();
        let low = self.held(int, Operand::Copy(Place::from(run.base)), node);
        let high = self.held(int, Operand::Copy(Place::from(run.end)), node);
        let (test, body, end) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(TerminatorKind::Goto(test), node);
        self.start(test);
        self.loop_test((BinaryOperator::Less, low, high, body, end), node);
        self.start(body);
        let arguments = [low, high].map(Place::from).to_vec();
        let middle = self.frame_call("sort_middle", Vec::new(), arguments, int, node)?;
        let from = Place::from(sorting.order).project(Projection::Index(vec![middle]));
        let other = self.held(int, Operand::Copy(from), node);
        let stays = self.keys_compare(sorting, BinaryOperator::LessEqual, (other, position));
        let (after, before) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(stays), (after, before), node);
        self.start(after);
        let next = self.position_by((middle, BinaryOperator::Add, 1), node);
        for (block, bound, now) in [(after, low, next), (before, high, middle)] {
            if block == before {
                self.start(before);
            }
            let now = Rvalue::Use(Operand::Copy(Place::from(now)));
            self.assign(Place::from(bound), now, node);
            self.terminate(TerminatorKind::Goto(test), node);
        }
        self.start(end);
        Some(low)
    }

    /// Whether `first operator second` holds in the order of the sort for the keys of the elements
    /// at two positions: with the two exchanged when the sort is from the largest.
    fn keys_compare(
        &mut self,
        sorting: &Sorting<'db>,
        operator: BinaryOperator,
        (first, second): (Local, Local),
    ) -> Place {
        let node = sorting.node;
        let int = self.int_type();
        let [left, right] = [first, second]
            .map(|position| self.held(int, Operand::Copy(Place::from(position)), node));
        let (turn, compare) = (self.new_block(), self.new_block());
        let reverse = Operand::Copy(Place::from(sorting.reverse));
        self.branch(reverse, (turn, compare), node);
        self.start(turn);
        for (side, position) in [(left, second), (right, first)] {
            let position = Rvalue::Use(Operand::Copy(Place::from(position)));
            self.assign(Place::from(side), position, node);
        }
        self.terminate(TerminatorKind::Goto(compare), node);
        self.start(compare);
        let found = Place::from(self.temporary(self.boolean_type(), node));
        let done = self.new_block();
        let walk = Walk {
            found: &found,
            done,
        };
        let key = |(list, ty): &(Compared<'db>, Type<'db>), at: Local| {
            list.part(self.db, Projection::Index(vec![at]), *ty)
        };
        if let Some((last, others)) = sorting.keys.split_last() {
            for keys in others {
                let sides = (&key(keys, left), &key(keys, right));
                self.first_unequal(&walk, operator, sides, node);
            }
            self.items_ordered(&found, operator, &key(last, left), &key(last, right), node);
        }
        self.terminate(TerminatorKind::Goto(done), node);
        self.start(done);
        found
    }

    /// Calls the library's `name`, which changes the order of `sorting`, with the integers
    /// `numbers` after it. `None` after a report.
    fn order_call(&mut self, name: &str, sorting: &Sorting<'db>, numbers: &[Local]) -> Option<()> {
        let node = sorting.node;
        let Some(item) = self.frame_function(name) else {
            self.unsupported(node, "a sort without the standard library");
            return None;
        };
        let mut arguments = vec![Argument::InOut(Place::from(sorting.order))];
        arguments.extend(numbers.iter().map(|&at| Argument::Borrow(Place::from(at))));
        let nothing = Type::new(self.db, TypeKind::None);
        let destination = Place::from(self.temporary(nothing, node));
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Function {
                item,
                type_arguments: Vec::new(),
            },
            arguments,
            destination,
            target: next,
            error: None,
        });
        Some(())
    }

    /// Runs `each` with every position from `from` up to but not with `end`.
    fn positions_from(
        &mut self,
        from: Local,
        end: Local,
        node: NodeId,
        each: &mut dyn FnMut(&mut Self, Local),
    ) {
        let at = self.held(self.int_type(), Operand::Copy(Place::from(from)), node);
        let (test, body, after) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(TerminatorKind::Goto(test), node);
        self.start(test);
        self.loop_test((BinaryOperator::Less, at, end, body, after), node);
        self.start(body);
        each(self, at);
        self.add_one(at, node);
        self.terminate(TerminatorKind::Goto(test), node);
        self.start(after);
    }

    /// Goes to the first of `targets` when the integer `number` is `wanted`, else to the second.
    fn branch_on(
        &mut self,
        (number, wanted): (Local, i128),
        targets: (BlockId, BlockId),
        node: NodeId,
    ) {
        let holds = Place::from(self.temporary(self.boolean_type(), node));
        let wanted = Operand::Constant(Constant::integer(self.int_type(), wanted));
        let number = Operand::Copy(Place::from(number));
        let test = Rvalue::Binary(BinaryOperator::Equal, number, wanted);
        self.assign(holds.clone(), test, node);
        self.branch(Operand::Copy(holds), targets, node);
    }

    /// A new `i64` temporary that holds `value`.
    fn position_held(&mut self, value: i128, node: NodeId) -> Local {
        let int = self.int_type();
        self.held(int, Operand::Constant(Constant::integer(int, value)), node)
    }

    /// `number operator other` in a new temporary; positions are far too small to overflow.
    fn position_by(
        &mut self,
        (number, operator, other): (Local, BinaryOperator, i128),
        node: NodeId,
    ) -> Local {
        let int = self.int_type();
        let result = self.temporary(int, node);
        let other = Operand::Constant(Constant::integer(int, other));
        let value = Rvalue::Binary(operator, Operand::Copy(Place::from(number)), other);
        self.assign(Place::from(result), value, node);
        result
    }

    /// Adds 1 to the counter `at`.
    fn add_one(&mut self, at: Local, node: NodeId) {
        let next = self.position_by((at, BinaryOperator::Add, 1), node);
        let next = Rvalue::Use(Operand::Copy(Place::from(next)));
        self.assign(Place::from(at), next, node);
    }
}
