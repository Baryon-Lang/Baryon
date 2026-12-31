//! Choosing the rows of a column where a mask is true, on every core: `df[mask]`, `dropna()`,
//! `bids[mask]` of an array with missing values, and the elements `sum()` and `mean()` of such
//! an array add up (roadmap 3.13.29, 3.13.30 and 3.13.41).
//!
//! `chosen_starts` of `<std>/frame_choice.byn` gives each block of rows its part of the result,
//! and `choose_block` copies one block. The loop over the blocks is emitted here, as the
//! [`ParallelFor`](TerminatorKind::ParallelFor) a `prange` becomes, because the checker lets a
//! `prange` body write an array only at the loop variable's own index, and a block writes a run
//! of elements. The parts do not overlap, so no element is written twice. `gap_starts` and
//! `present_block` do the same from a validity bitmap. The `csv_ahead` module fills the columns of
//! a CSV file with the same loop.
//!
//! A mask on a plain array, `a[mask]`, does not come here: the program did not ask for more
//! than one core, and it stays the loop the `selection` module makes.

use crate::builder::Builder;
use crate::frame_numbers::Floats;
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
        let starts = self.block_starts("long_starts", vec![mask.clone()], node)?;
        let outer = self.counted.replace((mask.clone(), starts));
        let chosen = choose(self);
        self.counted = outer;
        chosen
    }

    /// The array the library function `function` counts the blocks of the mask at `mask` in,
    /// dropped when the statement ends: `chosen_starts`, or `long_starts`, which gives an
    /// empty one for a mask too short to be chosen in blocks. `None` after a report.
    /// `gap_starts` counts them in a validity bitmap, which `arguments` then has with its length.
    fn block_starts(
        &mut self,
        function: &str,
        arguments: Vec<Place>,
        node: NodeId,
    ) -> Option<Local> {
        let positions = self.array_of(self.int_type());
        let starts = self.frame_call(function, Vec::new(), arguments, positions, node)?;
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
        let condition = Operand::Copy(Place::from(is_short));
        self.either(
            condition,
            returns,
            node,
            |builder| builder.frame_call(name, types, arguments, returns, node),
            long,
        )
    }

    /// The value of type `returns` that the code `then` makes gives when `condition` is true, and
    /// that of `otherwise` when it is false. The caller owns it. `None` after a report.
    pub(crate) fn either(
        &mut self,
        condition: Operand<'db>,
        returns: Type<'db>,
        node: NodeId,
        then: impl FnOnce(&mut Self) -> Option<Local>,
        otherwise: impl FnOnce(&mut Self) -> Option<Local>,
    ) -> Option<Local> {
        let (yes, no, after) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(
            TerminatorKind::Branch {
                condition,
                then: yes,
                otherwise: no,
            },
            node,
        );
        let result = self.temporary(returns, node);
        self.start(yes);
        let made = then(self)?;
        self.assign(
            Place::from(result),
            Rvalue::Use(Operand::Move(Place::from(made))),
            node,
        );
        self.terminate(TerminatorKind::Goto(after), node);
        self.start(no);
        let made = otherwise(self)?;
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
        let starts = match &self.counted {
            Some((counted, starts)) if *counted == mask => *starts,
            _ => self.block_starts("chosen_starts", vec![mask.clone()], node)?,
        };
        self.copied_in_blocks(element, column, ("choose_block", mask), starts, node)
    }

    /// The elements of the array of `element`s at `column` that the library function `copy`,
    /// `choose_block` or `present_block`, keeps of each block, by the mask or the validity
    /// bitmap at `by`, as a new array that the caller owns. `starts` holds where each block's
    /// elements go. `None` after a report.
    fn copied_in_blocks(
        &mut self,
        element: Type<'db>,
        column: Place,
        (copy, by): (&str, Place),
        starts: Local,
        node: NodeId,
    ) -> Option<Local> {
        let array = erase(self.db, self.array_of(element));
        let flags = if copy == "choose_block" {
            self.array_of(self.boolean_type())
        } else {
            self.bitmap_type()
        };
        let read = vec![(column, array), (by, flags)];
        self.built_in_blocks(element, (copy, vec![element]), read, starts, node)
    }

    /// A new array of `element`s that the caller owns, filled block by block on every core by the
    /// library function `fill`, its name and type arguments. The function gets the array to fill,
    /// the places `read`, each with its type, `starts` and the block's number, and may write only
    /// the block's own elements, from `starts[block]` up to `starts[block + 1]`. `starts` holds an
    /// `Array[i64, 1]` with one element more than there are blocks, the last the array's length.
    /// `None` after a report.
    pub(crate) fn built_in_blocks(
        &mut self,
        element: Type<'db>,
        (fill, types): (&str, Vec<Type<'db>>),
        read: Vec<(Place, Type<'db>)>,
        starts: Local,
        node: NodeId,
    ) -> Option<Local> {
        let int = self.int_type();
        let positions = self.array_of(int);
        let array = erase(self.db, self.array_of(element));
        let starts = Place::from(starts);
        // `starts` has one element more than there are blocks, the length of the array.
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

        let mut passed: Vec<Passed<'db>> = vec![
            ("block".into(), int, Mode::Owned, None),
            ("result".into(), array, Mode::InOut, None),
        ];
        let read_types = read.iter().map(|(_, ty)| *ty);
        passed.extend(read_types.map(|ty| ("read".into(), ty, Mode::Borrow, None)));
        passed.push(("starts".into(), positions, Mode::Borrow, None));
        let mut nested = self.nested(node, &passed, &BTreeSet::new());
        // Local 1 is the block's number and local 2 the array; what is read and `starts` follow.
        let [block, filled] = [1, 2].map(|position| Place::from(Local::new(position)));
        let mut given: Vec<Place> = (3..)
            .take(read.len() + 1)
            .map(|position| Place::from(Local::new(position)))
            .collect();
        given.push(block);
        nested.frame_update(fill, types, (vec![filled], given), node);
        nested.return_none(node);
        nested.terminate(TerminatorKind::Return, node);
        let body = match nested.finish() {
            Ok(body) => body,
            Err(diagnostics) => {
                self.report(diagnostics);
                return None;
            }
        };
        let mut arguments = vec![Argument::InOut(Place::from(result))];
        arguments.extend(read.into_iter().map(|(place, _)| Argument::Borrow(place)));
        arguments.push(Argument::Borrow(starts));
        let position = u32::try_from(self.body.outlined.len()).unwrap_or(u32::MAX);
        self.body.outlined.push(body);
        self.then(node, |target| TerminatorKind::ParallelFor {
            body: position,
            count: Operand::Copy(Place::from(blocks)),
            arguments,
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
    /// after a report. Cost: a pass over the bitmap and a copy of the values kept.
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
            let length = Place::from(builder.held(builder.int_type(), length, node));
            let starts = builder.block_starts("gap_starts", vec![bits.clone(), length], node)?;
            builder.copied_in_blocks(element, values, ("present_block", bits), starts, node)
        })?;
        self.drop_later(kept);
        Some(kept)
    }

    /// The elements of `floats` that are numbers, neither `None` nor NaN, in order, as a new
    /// array the caller owns: `dropna()`. `None` after a report. Cost: a count of them and a
    /// copy of the values kept, on every core for a long array.
    pub(crate) fn numbers_of(&mut self, floats: &Floats<'db>, node: NodeId) -> Option<Local> {
        let (element, values) = (floats.element, floats.values.clone());
        let Some(bits) = floats.bits.clone() else {
            let mask = self.number_mask(floats, false, node)?;
            self.drop_later(mask);
            return self.chosen_values(element, values, Place::from(mask), node);
        };
        let returns = erase(self.db, self.array_of(element));
        let short = ("numbers", vec![element], vec![values.clone(), bits.clone()]);
        self.by_length(&values.clone(), returns, short, node, |builder| {
            let positions = builder.array_of(builder.int_type());
            let arguments = vec![values.clone(), bits.clone()];
            let starts =
                builder.frame_call("number_starts", vec![element], arguments, positions, node)?;
            builder.drop_later(starts);
            builder.copied_in_blocks(element, values, ("number_block", bits), starts, node)
        })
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
