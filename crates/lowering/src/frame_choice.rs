//! Choosing the rows of a column where a mask is true, on every core: `df[mask]`, `dropna()`,
//! `bids[mask]` of an array with missing values, and the elements `sum()` and `mean()` of such
//! an array add up (roadmap 3.13.29 and 3.13.30).
//!
//! `chosen_starts` of `<std>/frame_choice.byn` gives each block of rows its part of the result,
//! and `choose_block` copies one block. The loop over the blocks is emitted here, as the
//! [`ParallelFor`](TerminatorKind::ParallelFor) a `prange` becomes, because the checker lets a
//! `prange` body write an array only at the loop variable's own index, and a block writes a run
//! of elements. The parts do not overlap, so no element is written twice.
//!
//! A mask on a plain array, `a[mask]`, does not come here: the program did not ask for more
//! than one core, and it stays the loop the `selection` module makes.

use crate::builder::Builder;
use crate::frames::erase;
use crate::parallel::Passed;
use mir::{
    Argument, BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue, TerminatorKind,
};
use std::collections::BTreeSet;
use syntax::NodeId;
use types::{Mode, Type};

/// The fewest rows chosen on every core, four blocks, as `long_starts` of
/// `<std>/frame_choice.byn` and `missing` of `<std>/frame_missing.byn` have it too.
/// Waking the threads costs about as much as choosing this many rows on one core.
const LONG: i128 = 262_144;

impl<'db> Builder<'db> {
    /// The elements of the array of `element`s at `column` where the `Array[bool, 1]` at
    /// `mask`, of the same length, is true: a new array, in order, that the caller owns.
    /// `None` after a report. Cost: two passes over the mask and one over the column.
    pub(crate) fn chosen_values(
        &mut self,
        element: Type<'db>,
        column: Place,
        mask: Place,
        node: NodeId,
    ) -> Option<Local> {
        let returns = erase(self.db, self.array_of(element));
        let short = ("masked", vec![element], vec![column.clone(), mask.clone()]);
        self.by_length(&mask.clone(), returns, short, node, |builder| {
            builder.chosen_in_blocks(element, column, mask, node)
        })
    }

    /// Runs `choose`, which chooses rows of several columns with the mask at `mask`, so that
    /// the rows each block keeps are counted once, before it, and not for each column.
    pub(crate) fn with_counted<T>(
        &mut self,
        mask: &Place,
        node: NodeId,
        choose: impl FnOnce(&mut Self) -> Option<T>,
    ) -> Option<T> {
        let starts = self.block_starts("long_starts", mask, node)?;
        let outer = self.counted.replace((mask.clone(), starts));
        let chosen = choose(self);
        self.counted = outer;
        chosen
    }

    /// The array the library function `function` counts the blocks of the mask at `mask` in,
    /// dropped when the statement ends: `chosen_starts`, or `long_starts`, which gives an
    /// empty one for a mask too short to be chosen in blocks. `None` after a report.
    fn block_starts(&mut self, function: &str, mask: &Place, node: NodeId) -> Option<Local> {
        let positions = self.array_of(self.int_type());
        let starts = self.frame_call(function, Vec::new(), vec![mask.clone()], positions, node)?;
        self.drop_later(starts);
        Some(starts)
    }

    /// The array of type `returns` that the library function `short` gives, its name, type
    /// arguments and arguments, when the array at `along` has fewer than
    /// [`LONG`] elements, or that `long` makes, when it has more: the code for one core, which
    /// starts no threads, or the code for all. The caller owns the array. `None` after a
    /// report.
    fn by_length(
        &mut self,
        along: &Place,
        returns: Type<'db>,
        (name, types, arguments): (&str, Vec<Type<'db>>, Vec<Place>),
        node: NodeId,
        long: impl FnOnce(&mut Self) -> Option<Local>,
    ) -> Option<Local> {
        let length = self.values_length(along, node);
        let is_short = self.temporary(self.boolean_type(), node);
        let bound = Operand::Constant(Constant::integer(self.int_type(), LONG));
        self.assign(
            Place::from(is_short),
            Rvalue::Binary(BinaryOperator::Less, length, bound),
            node,
        );
        let (then, otherwise, after) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(
            TerminatorKind::Branch {
                condition: Operand::Copy(Place::from(is_short)),
                then,
                otherwise,
            },
            node,
        );
        let result = self.temporary(returns, node);
        self.start(then);
        let made = self.frame_call(name, types, arguments, returns, node)?;
        self.assign(
            Place::from(result),
            Rvalue::Use(Operand::Move(Place::from(made))),
            node,
        );
        self.terminate(TerminatorKind::Goto(after), node);
        self.start(otherwise);
        let made = long(self)?;
        self.assign(
            Place::from(result),
            Rvalue::Use(Operand::Move(Place::from(made))),
            node,
        );
        self.terminate(TerminatorKind::Goto(after), node);
        self.start(after);
        Some(result)
    }

    /// What [`chosen_values`](Self::chosen_values) gives, block by block on every core. Cost
    /// beyond it: 8 bytes for each 65,536 rows.
    fn chosen_in_blocks(
        &mut self,
        element: Type<'db>,
        column: Place,
        mask: Place,
        node: NodeId,
    ) -> Option<Local> {
        let int = self.int_type();
        let positions = self.array_of(int);
        let array = erase(self.db, self.array_of(element));
        let starts = match &self.counted {
            Some((counted, starts)) if *counted == mask => *starts,
            _ => self.block_starts("chosen_starts", &mask, node)?,
        };
        let starts = Place::from(starts);
        // `starts` has one element more than there are blocks, the number of rows kept.
        let length = self.temporary(int, node);
        self.assign(Place::from(length), Rvalue::Length(starts.clone(), 0), node);
        let blocks = self.temporary(int, node);
        self.assign(
            Place::from(blocks),
            Rvalue::Binary(
                BinaryOperator::Subtract,
                Operand::Copy(Place::from(length)),
                Operand::Constant(Constant::integer(int, 1)),
            ),
            node,
        );
        let kept = starts.clone().project(Projection::Index(vec![blocks]));
        let result = self.temporary(array, node);
        self.assign(
            Place::from(result),
            Rvalue::NewArray(array, vec![Operand::Copy(kept)]),
            node,
        );

        let boolean = self.array_of(self.boolean_type());
        let passed: [Passed<'db>; 5] = [
            ("block".into(), int, Mode::Owned, None),
            ("result".into(), array, Mode::InOut, None),
            ("column".into(), array, Mode::Borrow, None),
            ("mask".into(), boolean, Mode::Borrow, None),
            ("starts".into(), positions, Mode::Borrow, None),
        ];
        let mut nested = self.nested(node, &passed, &BTreeSet::new());
        let [block, chosen, column_there, mask_there, starts_there] =
            [1, 2, 3, 4, 5].map(|position| Place::from(Local::new(position)));
        nested.frame_update(
            "choose_block",
            vec![element],
            (
                vec![chosen],
                vec![column_there, mask_there, starts_there, block],
            ),
            node,
        );
        nested.return_none(node);
        nested.terminate(TerminatorKind::Return, node);
        let body = match nested.finish() {
            Ok(body) => body,
            Err(diagnostics) => {
                self.report(diagnostics);
                return None;
            }
        };
        let position = u32::try_from(self.body.outlined.len()).unwrap_or(u32::MAX);
        self.body.outlined.push(body);
        self.then(node, |target| TerminatorKind::ParallelFor {
            body: position,
            count: Operand::Copy(Place::from(blocks)),
            arguments: vec![
                Argument::InOut(Place::from(result)),
                Argument::Borrow(column),
                Argument::Borrow(mask),
                Argument::Borrow(starts),
            ],
            reductions: Vec::new(),
            accumulations: Vec::new(),
            target,
            device: None,
        });
        Some(result)
    }

    /// The elements of the array of `element`s at `values` whose bit in the validity bitmap at
    /// `bits` is 1, in order, as a new array dropped when the statement ends. `sum()` and
    /// `mean()` add this array up as they add any array, so each gives exactly what it gives
    /// `values.dropna()`: a float sum adds in the pairwise order of every array's sum. `None`
    /// after a report. Cost: a mask of a byte for each element and a copy of the values kept.
    pub(crate) fn present_values(
        &mut self,
        element: Type<'db>,
        (values, bits): (Place, Place),
        node: NodeId,
    ) -> Option<Local> {
        let returns = erase(self.db, self.array_of(element));
        let short = ("present", vec![element], vec![values.clone(), bits.clone()]);
        let kept = self.by_length(&values.clone(), returns, short, node, |builder| {
            let length = builder.values_length(&values, node);
            let there = builder.validity_mask(bits, length, false, node)?;
            builder.drop_later(there);
            builder.chosen_in_blocks(element, values, Place::from(there), node)
        })?;
        self.drop_later(kept);
        Some(kept)
    }

    /// The validity bitmap of the elements where the `Array[bool, 1]` at `by` is true, for
    /// an array with missing values whose bitmap is at `bits`, when `function` is `masked`, or
    /// of the elements at the positions `by`, when it is `taken`: a new one, in step with the
    /// values the same choice gives. `None` after a report. Cost of a mask: two arrays of a
    /// byte for each element, dropped when the statement ends.
    pub(crate) fn chosen_bitmap(
        &mut self,
        function: &str,
        bits: Place,
        by: Place,
        node: NodeId,
    ) -> Option<Local> {
        let bitmap = self.bitmap_type();
        if function != "masked" {
            return self.frame_call("taken_bits", Vec::new(), vec![bits, by], bitmap, node);
        }
        let mask = by;
        let short = ("masked_bits", Vec::new(), vec![bits.clone(), mask.clone()]);
        self.by_length(&mask.clone(), bitmap, short, node, |builder| {
            let length = builder.values_length(&mask, node);
            let there = builder.validity_mask(bits, length, false, node)?;
            builder.drop_later(there);
            let boolean = builder.boolean_type();
            let kept = builder.chosen_in_blocks(boolean, Place::from(there), mask, node)?;
            builder.drop_later(kept);
            let kept = vec![Place::from(kept)];
            builder.frame_call("packed_bits", Vec::new(), kept, bitmap, node)
        })
    }
}
