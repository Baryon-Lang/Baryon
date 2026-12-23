//! Conversions whose range check reports after the loop they are in, so that LLVM can vectorize
//! the loop (roadmap 2.14).
//!
//! `u8(x[i])` panics when the value does not fit. Written as a branch to the panic, the check
//! leaves the loop from its middle, which LLVM never vectorizes: a loop that stores 6,000 `f32`s
//! as `i32`s took 1.06 ns an element, against 0.16 ns with the check after it. In the loops this
//! module picks, the conversion only notes that a value did not fit, and the loop's one way out
//! reads the note and panics, with the message and the source location the conversion has.
//!
//! # Why it changes nothing a program can see
//!
//! A panic prints its message and ends the program, and nothing can catch it (language
//! reference, "Panics"). So what the loop stores after the first lost value is never read. The
//! loops picked do nothing else that shows, and always end:
//!
//! - It is an innermost loop that counts: the counter goes up by 1 to a stop the loop does not
//!   write, and running out is the only way to leave.
//! - Its statements read, compute and store numbers, and its calls are of mathematical functions.
//!   A loop with any other check, call or drop is left as it is. Bounds checks are gone from the
//!   loops worth vectorizing: `bounds_hoisting` makes a copy of the loop without them.
//! - It converts at least eight times in all where the source says how often it runs, so
//!   `for c in range(3)` with one conversion is not one.
//! - No index depends on a converted value, or on an element of an array, which may be one the loop
//!   writes. After a lost value those hold any number, which must not become an address.
//! - No branch tests a number that may come from a lost value. It could lead to a store the program
//!   would never reach, which `unchecked` may let past the end of an array.
//!
//! A converted value that did not fit is frozen: LLVM calls the result of such a conversion
//! *poison*, which would make every branch on it undefined, and freezing makes it some number.
//!
//! # Several conversions in a pass
//!
//! The panic must name the conversion that failed first. With one conversion that is known; with
//! more, noting the pass each failed in would need an `i64` apiece, and three `u8`s a pass took
//! 4.9 ns that way, against 3.3 ns with branches and 1.1 ns with one note. So they share the note,
//! and a lost value runs the loop again from its first pass, one value at a time, to the
//! conversion that panics. The `late_replay` module adds that second loop, where it can; a loop
//! it cannot repeat is left as it is. The first loop then makes one conversion of the two in
//! `u8(int(x))`, as the `late_narrowing` module describes.

use crate::eight_lanes::successors;
use crate::function::{Function, block_label};
use crate::late_loops::{checked, late_loop};
use crate::late_narrowing::{Carried, convert_at_once};
use crate::late_replay::add_replay;
use crate::ty::Types;
use mir::{BlockId, Body, Statement};
use source::Span;
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use types::Type;

/// The loops of a function's body whose conversions report after the loop.
#[derive(Default)]
pub(crate) struct LateChecks<'db> {
    /// The loops, none inside another.
    loops: Vec<LateLoop<'db>>,
}

/// One such loop.
struct LateLoop<'db> {
    /// The block each pass starts at, which leaves the loop when the counter reaches the stop.
    header: usize,
    /// Its blocks, by index, the header among them.
    blocks: BTreeSet<usize>,
    /// Where the source writes one of its checked conversions, for the panic.
    span: Span,
    /// The type that conversion converts to, which the message names.
    to: Type<'db>,
    /// The first block of the loop that finds which conversion to report, where it has several.
    replay: Option<Replay>,
    /// The stack slot of the note, a `bool`, once a block that uses it is written.
    note: Option<String>,
}

/// The loop that runs again after a lost value.
#[derive(Clone, Copy)]
pub(crate) struct Replay {
    /// The block that sets the locals back to what they were before the first pass.
    pub(crate) entry: BlockId,
    /// The block each pass starts at.
    pub(crate) header: BlockId,
}

impl<'db> LateChecks<'db> {
    /// The loops of `body` whose conversions can report after the loop, where nothing is written
    /// yet, and the body to write: `body` itself, or a copy with a second loop for each loop
    /// that converts several times a pass.
    ///
    /// Cost: a look at each statement, and in a body with a checked conversion a few walks over
    /// the blocks of each counted loop.
    pub(crate) fn new<'b>(
        types: Types<'_, 'db>,
        body: &'b Body<'db>,
    ) -> (Cow<'b, Body<'db>>, Self) {
        let mut written = Cow::Borrowed(body);
        let converts = |statement: &Statement<'db>| checked(types, body, statement).is_some();
        if !body
            .blocks
            .iter()
            .any(|block| block.statements.iter().any(converts))
        {
            return (written, Self::default());
        }
        let mut predecessors = vec![Vec::new(); body.blocks.len()];
        for (index, block) in body.blocks.iter().enumerate() {
            for target in successors(&block.terminator.kind) {
                predecessors[target.index()].push(index);
            }
        }
        let mut loops = Vec::new();
        let mut carried = None;
        for header in 0..body.blocks.len() {
            let Some((found, conversions)) = late_loop(types, body, header, &predecessors) else {
                continue;
            };
            let carried = carried.get_or_insert_with(|| Carried::of(body));
            let replay = match conversions.as_slice() {
                [_] => None,
                _ => match add_replay(body, &found, &predecessors[header], &mut written) {
                    Some(replay) => {
                        for &index in &found.order {
                            convert_at_once(types, written.to_mut(), carried, index);
                        }
                        Some(replay)
                    }
                    None => continue,
                },
            };
            let (span, to) = conversions[0];
            loops.push(LateLoop {
                header,
                blocks: found.order.into_iter().collect(),
                span,
                to,
                replay,
                note: None,
            });
        }
        (written, Self { loops })
    }

    /// The loop that holds `block`.
    fn around(&mut self, block: BlockId) -> Option<&mut LateLoop<'db>> {
        self.loops
            .iter_mut()
            .find(|held| held.blocks.contains(&block.index()))
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// Checks `fits`, whether the value being converted to `to` keeps its value: notes a lost
    /// one, in a loop that reports after it, or panics at once. Returns whether it only noted it,
    /// so that the conversion goes on with a value that does not fit.
    pub(crate) fn check_fits(&mut self, fits: &str, to: Type<'db>) -> bool {
        let Some(note) = self.late_note(self.block) else {
            self.check(fits, &self.lost_value(to));
            return false;
        };
        let lost = self.emit(&format!("xor i1 {fits}, true"));
        let before = self.emit(&format!("load i1, ptr {note}"));
        let either = self.emit(&format!("or i1 {before}, {lost}"));
        self.line(&format!("store i1 {either}, ptr {note}"));
        true
    }

    /// The stack slot of the note of the late loop around `block`, made on first use. The
    /// function's entry clears it: a note that is ever made ends the program, so no later run of
    /// the loop finds it.
    fn late_note(&mut self, block: BlockId) -> Option<String> {
        let made = self.late.around(block)?.note.clone();
        let note = made.unwrap_or_else(|| {
            let note = self.slot("i1");
            let _ = writeln!(self.slots, "  store i1 false, ptr {note}");
            note
        });
        self.late.around(block)?.note = Some(note.clone());
        Some(note)
    }

    /// Writes the branch that ends the header of a late loop, to `then` when `condition` holds
    /// and out to `exit` otherwise, where a value that did not fit panics first, or first runs
    /// the loop again to find which. Returns whether the block being written is such a header.
    pub(crate) fn late_exit(&mut self, condition: &str, then: BlockId, exit: BlockId) -> bool {
        let block = self.block;
        let ends = |held: &LateLoop<'db>| {
            let replays = held.replay.is_some_and(|replay| replay.header == block);
            (held.header == block.index() || replays).then_some((held.span, held.to, held.replay))
        };
        let Some((span, to, replay)) = self.late.loops.iter().find_map(ends) else {
            return false;
        };
        let lost = match replay {
            Some(replay) if replay.header != block => block_label(replay.entry),
            // A loop that runs again always stops inside. Were that ever wrong, the panic would
            // name another of its conversions, and the program would still not go on.
            _ => {
                let here = std::mem::replace(&mut self.span, span);
                let failure = self.failure_block(&self.lost_value(to));
                self.span = here;
                failure
            }
        };
        let Some(note) = self.late_note(block) else {
            self.line(&format!(
                "br i1 {condition}, label %{}, label %{lost}",
                block_label(then)
            ));
            return true;
        };
        let done = self.fresh_block();
        self.line(&format!(
            "br i1 {condition}, label %{}, label %{done}",
            block_label(then)
        ));
        self.line_label(&done);
        let noted = self.emit(&format!("load i1, ptr {note}"));
        self.line(&format!(
            "br i1 {noted}, label %{lost}, label %{}",
            block_label(exit)
        ));
        true
    }
}
