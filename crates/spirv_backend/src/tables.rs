//! Tables of constants: a `Fixed` array whose elements are all constants, and which its function
//! only reads one element at a time, is stored once after the loop's arguments in device memory
//! instead of in a variable, which every thread would fill again (decision 0103). It changes how
//! fast a look-up is and nothing else.

use crate::Unsupported;
use crate::function::{Writer, low_bits};
use crate::module::narrowed;
use crate::ty::{Form, Number};
use mir::{
    Argument, Body, Constant, ConstantValue, Local, LocalKind, Operand, Place, Projection, Rvalue,
    StatementKind, TerminatorKind,
};
use std::collections::HashMap;

/// The fewest elements a table has. A smaller array is cheap in a thread's own registers, where
/// a read costs less than one of device memory.
const FEWEST: usize = 16;

/// The tables of one kernel, one after another.
#[derive(Default)]
pub(crate) struct Tables {
    /// Where the first one starts in the run of arguments, in bytes.
    pub(crate) start: u64,
    /// Their contents, lowest byte first as every device reads them, each table filled up to a
    /// whole number of words.
    pub(crate) words: Vec<u64>,
    /// Where each starts among the words. Two arrays with the same contents are one table.
    found: HashMap<Vec<u64>, usize>,
}

impl Tables {
    /// Where the table that holds `words` starts in the run of arguments, in bytes, adding it when
    /// the kernel has none like it.
    fn add(&mut self, words: Vec<u64>) -> u64 {
        let at = if let Some(&at) = self.found.get(&words) {
            at
        } else {
            let at = self.words.len();
            self.words.extend(&words);
            self.found.insert(words, at);
            at
        };
        self.start + at as u64 * 8
    }
}

impl<'db> Writer<'_, 'db> {
    /// The locals of `body` that are tables, each with where it starts in the run of arguments.
    ///
    /// A local is one when `body` names it only in its one assignment, a `Fixed` array of at
    /// least [`FEWEST`] constants, and in reads of one element.
    ///
    /// Cost: one pass over the body, and one more for each such array it assigns.
    pub(crate) fn tables(&mut self, body: &Body<'db>) -> Result<HashMap<Local, u64>, Unsupported> {
        let mut tables = HashMap::new();
        for statement in body.blocks.iter().flat_map(|block| &block.statements) {
            let StatementKind::Assign(place, Rvalue::Aggregate(_, operands)) = &statement.kind
            else {
                continue;
            };
            let local = place.local;
            let declared = &body.locals[local.index()];
            if place.projections.is_empty()
                && !matches!(declared.kind, LocalKind::Parameter { .. })
                && operands.len() >= FEWEST
                && let Form::Fixed { element, .. } = self.form(declared.ty)?
                && let Form::Number(number) = self.form(element)?
                && let Some(words) = contents(operands, number)
                && mentions(body, local) == 1 + element_reads(body, local)
            {
                tables.insert(local, self.tables.add(words));
            }
        }
        Ok(tables)
    }
}

/// The words of a table of `operands`, each a `number`; `None` when one is not a constant.
fn contents(operands: &[Operand<'_>], number: Number) -> Option<Vec<u64>> {
    let size = match number {
        Number::Bool => 1,
        Number::Integer { bits, .. } | Number::Float(bits) => bits as usize / 8,
    };
    let mut bytes = Vec::with_capacity(operands.len() * size);
    for operand in operands {
        let Operand::Constant(constant) = operand else {
            return None;
        };
        bytes.extend_from_slice(&bits(constant, number)?.to_le_bytes()[..size]);
    }
    bytes.resize(bytes.len().next_multiple_of(8), 0);
    let word = |bytes: &[u8]| {
        bytes
            .iter()
            .rev()
            .fold(0, |bits, &byte| (bits << 8) | u64::from(byte))
    };
    Some(bytes.chunks_exact(8).map(word).collect())
}

/// The bits `constant` is stored as when it is a `number`, in the low bits of the result.
fn bits(constant: &Constant<'_>, number: Number) -> Option<u64> {
    match (&constant.value, number) {
        (ConstantValue::Bool(value), Number::Bool) => Some(u64::from(*value)),
        (ConstantValue::Integer(value), Number::Integer { .. }) => Some(low_bits(*value)),
        (ConstantValue::Float(bits), Number::Float(64)) => Some(*bits),
        (ConstantValue::Float(bits), Number::Float(_)) => {
            Some(u64::from(narrowed(f64::from_bits(*bits)).to_bits()))
        }
        _ => None,
    }
}

/// How often `body` names `local`.
fn mentions(body: &Body<'_>, local: Local) -> usize {
    let mut named = Vec::new();
    for block in &body.blocks {
        for statement in &block.statements {
            named.extend(statement.kind.locals());
        }
        named.extend(block.terminator.kind.locals());
    }
    named.iter().filter(|&&named| named == local).count()
}

/// How often `body` reads one element of the array in `local`, as an operand or lent to a call.
fn element_reads(body: &Body<'_>, local: Local) -> usize {
    let element = |place: &Place| {
        place.local == local && matches!(place.projections[..], [Projection::Index(_)])
    };
    let read = |operand: &Operand<'_>| matches!(operand, Operand::Copy(place) | Operand::Move(place) if element(place));
    let mut count = 0;
    for block in &body.blocks {
        for statement in &block.statements {
            let StatementKind::Assign(_, rvalue) = &statement.kind else {
                continue;
            };
            count += match rvalue {
                Rvalue::Use(operand)
                | Rvalue::Unary(_, operand)
                | Rvalue::Convert(operand, _)
                | Rvalue::Reinterpret(operand, _) => usize::from(read(operand)),
                Rvalue::Binary(_, left, right) | Rvalue::CheckedBinary(_, left, right) => {
                    usize::from(read(left)) + usize::from(read(right))
                }
                Rvalue::Aggregate(_, operands) => {
                    operands.iter().filter(|operand| read(operand)).count()
                }
                _ => 0,
            };
        }
        if let TerminatorKind::Call { arguments, .. } = &block.terminator.kind {
            let lent = arguments.iter().filter(|argument| match argument {
                Argument::Borrow(place) => element(place),
                Argument::Owned(operand) => read(operand),
                Argument::InOut(_) | Argument::Spread(_) => false,
            });
            count += lent.count();
        }
    }
    count
}
