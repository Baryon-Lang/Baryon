//! The elements of arrays of `bool` in the loops that make such arrays, read and written as bytes
//! (roadmap 2.75).
//!
//! ```python
//! for i in range(n):
//!     both[i] = near[i] and bright[i]
//! ```
//!
//! A `bool` is an `i1` in a register and fills a byte in memory. LLVM can load and store an `i1`,
//! but it computes no loop that does so several iterations at once: a vector of `i1`s is packed in
//! bits, and the bytes in memory are not. So an element of an `Array[bool, N]` is loaded as the
//! byte it fills and cut down to an `i1`, and widened to a byte before it is stored, as `clang` and
//! `rustc` do. Memory holds the same bytes either way, 0 or 1.
//!
//! Only an innermost loop that stores such an element loads them so. A loop that reads a mask to
//! count or add something else would be computed two elements at a time without AVX, each byte
//! widened to eight, and that takes up to twice as long as one at a time. A loop that compares
//! integers of 64 bits keeps the `i1` for the same reason: without AVX no instruction compares two
//! of them at once.
//!
//! A local or a `Fixed` array keeps the `i1`: LLVM moves these from memory to registers when every
//! access has the type of the value.

use crate::flow::{loop_blocks, predecessors};
use crate::function::Function;
use crate::late_loops::place_type;
use crate::ty::{Number, Types};
use mir::{
    BinaryOperator, BlockId, Body, Operand, Place, Projection, Rvalue, StatementKind,
    TerminatorKind,
};
use std::collections::BTreeSet;
use types::TypeKind;

/// The blocks of the innermost loops that store an element of an array of `bool`, by index.
#[derive(Default)]
pub(crate) struct FlagLoops(BTreeSet<usize>);

impl FlagLoops {
    /// The loops of `body` that store such an element, or none unless the build is `optimized`: a
    /// debug build computes one element at a time, and the byte would only be one step more.
    ///
    /// Cost: a look at each statement, and for a body with such a store a walk over each loop's
    /// blocks.
    pub(crate) fn new<'db>(types: Types<'_, 'db>, body: &Body<'db>, optimized: bool) -> Self {
        if !optimized {
            return Self::default();
        }
        let stores = |block: &mir::BasicBlock<'db>| {
            block.statements.iter().any(|statement| {
                matches!(&statement.kind, StatementKind::Assign(place, _)
                    if is_flag(types, body, place))
            })
        };
        let storing: Vec<usize> = (body.blocks.iter().enumerate())
            .filter(|(_, block)| stores(block))
            .map(|(index, _)| index)
            .collect();
        if storing.is_empty() {
            return Self::default();
        }
        let predecessors = predecessors(body);
        // Each loop's first block, and all of them.
        let loops: Vec<(usize, BTreeSet<usize>)> = (body.blocks.iter().enumerate())
            .filter_map(|(last, block)| match block.terminator.kind {
                TerminatorKind::Goto(header) if header.index() <= last => {
                    loop_blocks(&predecessors, last, header.index())
                        .map(|blocks| (header.index(), blocks))
                }
                _ => None,
            })
            .collect();
        let mut found = BTreeSet::new();
        for block in storing {
            let around = loops.iter().filter(|(_, blocks)| blocks.contains(&block));
            if let Some((header, blocks)) = around.min_by_key(|(_, blocks)| blocks.len())
                // One that stores beside an inner loop is not innermost, and the inner one may
                // only read a mask.
                && !loops
                    .iter()
                    .any(|(inner, _)| inner != header && blocks.contains(inner))
                && !compares_wide(types, body, blocks)
            {
                found.extend(blocks);
            }
        }
        Self(found)
    }

    /// Whether `block` is in one of the loops.
    fn contain(&self, block: BlockId) -> bool {
        self.0.contains(&block.index())
    }
}

/// Whether the loop of `blocks` compares an integer of 64 bits that comes from an array: an element
/// or what is worked out from one. The counter, which it compares with its end, does not.
///
/// Cost: a look at each statement of the loop, in the order of the blocks.
fn compares_wide<'db>(types: Types<'_, 'db>, body: &Body<'db>, blocks: &BTreeSet<usize>) -> bool {
    let is_wide = |place: &Place| {
        place_type(types, body, place)
            .is_some_and(|ty| matches!(types.number(ty), Some(Number::Integer { bits: 64, .. })))
    };
    // The locals that hold such an integer.
    let mut wide = BTreeSet::new();
    for statement in blocks
        .iter()
        .flat_map(|&block| &body.blocks[block].statements)
    {
        let StatementKind::Assign(to, rvalue) = &statement.kind else {
            continue;
        };
        let comes_from_array = |operand: &Operand<'db>| match operand {
            Operand::Copy(place) | Operand::Move(place) => match place.projections.last() {
                None => wide.contains(&place.local.index()),
                Some(step) => matches!(step, Projection::Index(_)) && is_wide(place),
            },
            Operand::Constant(_) => false,
        };
        let found = match rvalue {
            Rvalue::Use(operand) | Rvalue::Unary(_, operand) | Rvalue::Convert(operand, _) => {
                comes_from_array(operand)
            }
            Rvalue::Binary(_, left, right) | Rvalue::CheckedBinary(_, left, right) => {
                comes_from_array(left) || comes_from_array(right)
            }
            _ => false,
        };
        if found
            && let Rvalue::Binary(operator, ..) = rvalue
            && compares(*operator)
        {
            return true;
        }
        if found && to.projections.is_empty() && is_wide(to) {
            wide.insert(to.local.index());
        }
    }
    false
}

/// Whether `operator` compares two numbers.
fn compares(operator: BinaryOperator) -> bool {
    use BinaryOperator::{Equal, Greater, GreaterEqual, Less, LessEqual, NotEqual};
    matches!(
        operator,
        Equal | NotEqual | Less | LessEqual | Greater | GreaterEqual
    )
}

/// Whether `place` in `body` is one element of an `Array` of `bool`.
fn is_flag<'db>(types: Types<'_, 'db>, body: &Body<'db>, place: &Place) -> bool {
    let Some((Projection::Index(_), outer)) = place.projections.split_last() else {
        return false;
    };
    let array = Place {
        local: place.local,
        projections: outer.to_vec(),
    };
    let Some(array) = place_type(types, body, &array) else {
        return false;
    };
    let TypeKind::Array { element, .. } = *array.kind(types.db) else {
        return false;
    };
    matches!(types.number(element), Some(Number::Bool))
}

impl Function<'_, '_, '_> {
    /// Whether to load and store `place` in the block being written as a byte.
    pub(crate) fn as_byte(&self, place: &Place) -> bool {
        self.flag_loops.contain(self.block) && is_flag(self.types, self.body, place)
    }

    /// The `bool` at `address`, read as a byte, with the metadata `mark` after the load.
    pub(crate) fn load_flag(&mut self, address: &str, mark: &str) -> String {
        let byte = self.emit(&format!("load i8, ptr {address}{mark}"));
        self.emit(&format!("trunc i8 {byte} to i1"))
    }

    /// Writes `value` of the LLVM type `llvm` to `place`, whose address is `address`: a `bool` as a
    /// byte where [`as_byte`](Self::as_byte) says so.
    pub(crate) fn store_marked(&mut self, place: &Place, llvm: &str, value: &str, address: &str) {
        let mark = self.group(place);
        if self.as_byte(place) {
            let byte = self.emit(&format!("zext i1 {value} to i8"));
            self.line(&format!("store i8 {byte}, ptr {address}{mark}"));
        } else {
            self.line(&format!("store {llvm} {value}, ptr {address}{mark}"));
        }
    }
}
