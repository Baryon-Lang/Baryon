//! Lists read in place: a local list whose elements are all constants, and which nothing in the
//! body can change or take, is a header over a [table](crate::constants::Constants::table) in
//! constant data (roadmap 2.10). Making one costs three stores and dropping it nothing, however
//! long it is, where any other literal allocates a buffer and copies the table into it.
//!
//! That is what makes a table of coefficients in the source as cheap as a C `static const`
//! array: a function that holds one and reads some of it, as every routine of `erfa` with a
//! series does, no longer pays for all of it on each call.
//!
//! The choice is made from the MIR alone, one body at a time. A list qualifies when each place
//! the body names it is one of:
//!
//! - its one assignment: a literal of constants, or the move of a local that qualifies, which
//!   is how `values = [1.0, 2.0]` reaches the MIR, the literal in a temporary first;
//! - that move;
//! - a read of one element, or of its length;
//! - an argument lent to a call or a `prange` loop, whole or one element of it, which the
//!   callee can only read (decision 0006);
//! - its drop.
//!
//! Anything else, such as an append, an element assignment, a `mut` argument, a return or a
//! move, leaves the list on the heap, where its buffer can grow, change and be freed by whoever
//! ends up with it.

use mir::{
    Argument, Body, Constant, ConstantValue, LocalKind, Operand, Place, Projection, Rvalue,
    StatementKind, TerminatorKind,
};
use types::{Type, TypeKind};

/// Whether every one of `elements`, of which there is at least one, is a number, `bool` or
/// optional constant of type `element`, whose text is a constant LLVM can put in a table. A
/// `str` constant is left out: its value is built from another constant.
pub(crate) fn tabulable<'db>(
    db: &'db dyn database::Db,
    element: Type<'db>,
    elements: &[Operand<'db>],
) -> bool {
    let optional = matches!(element.kind(db), TypeKind::Optional(_));
    let constant = |constant: &Constant<'db>| {
        constant.ty == element
            && match constant.value {
                ConstantValue::Str(_) => false,
                ConstantValue::None => optional,
                _ => true,
            }
    };
    !elements.is_empty()
        && elements
            .iter()
            .all(|operand| matches!(operand, Operand::Constant(value) if constant(value)))
}

/// Which locals of `body` are lists read in place, by [`Local::index`](mir::Local::index).
///
/// Cost: one pass over the body, and one more when it assigns a literal of constants.
pub(crate) fn read_in_place<'db>(db: &'db dyn database::Db, body: &Body<'db>) -> Vec<bool> {
    let count = body.locals.len();
    let mut in_place = vec![false; count];
    let statements = || body.blocks.iter().flat_map(|block| &block.statements);
    // A parameter arrives with a list of its own, which its drop must still free.
    let own = |place: &Place| {
        let kind = &body.locals[place.local.index()].kind;
        place.projections.is_empty()
            && matches!(kind, LocalKind::Variable { .. } | LocalKind::Temporary)
    };
    // The locals assigned a literal of constants, and the moves of a whole local to another.
    let mut literals = Vec::new();
    let mut moves = Vec::new();
    for statement in statements() {
        match &statement.kind {
            StatementKind::Assign(place, Rvalue::Aggregate(ty, elements))
                if own(place)
                    && matches!(ty.kind(db), TypeKind::List(element)
                        if tabulable(db, *element, elements)) =>
            {
                literals.push(place.local.index());
            }
            StatementKind::Assign(to, Rvalue::Use(Operand::Move(from))) if own(to) && own(from) => {
                moves.push((from.local.index(), to.local.index()));
            }
            _ => {}
        }
    }
    if literals.is_empty() {
        return in_place;
    }
    // How often each local is named in any way a list read in place cannot be: every mention,
    // less the reads.
    let mut reads = Reads(vec![0; count]);
    let mut others = vec![0_usize; count];
    for statement in statements() {
        reads.statement(&statement.kind);
        for local in statement.kind.locals() {
            others[local.index()] += 1;
        }
    }
    for block in &body.blocks {
        reads.terminator(&block.terminator.kind);
        for local in block.terminator.kind.locals() {
            others[local.index()] += 1;
        }
    }
    for (others, reads) in others.iter_mut().zip(&reads.0) {
        *others -= reads;
    }
    for literal in literals {
        // The literal's assignment is one such mention, and a move to a variable another; the
        // variable's assignment by that move is the variable's only one.
        match others[literal] {
            1 => in_place[literal] = true,
            2 => {
                if let Some(&(_, to)) = moves.iter().find(|&&(from, _)| from == literal)
                    && others[to] == 1
                {
                    in_place[literal] = true;
                    in_place[to] = true;
                }
            }
            _ => {}
        }
    }
    in_place
}

/// How many times a body names each local in a way that can only read a list there, or drop it.
/// A form this does not know counts as no read, which keeps the list on the heap.
struct Reads(Vec<usize>);

impl Reads {
    /// Counts the reads in `statement`.
    fn statement(&mut self, statement: &StatementKind<'_>) {
        match statement {
            StatementKind::Assign(_, rvalue) => self.rvalue(rvalue),
            StatementKind::Drop(place) => self.whole(place),
            StatementKind::Accumulate { value, .. } => self.operand(value),
        }
    }

    /// Counts the reads in `rvalue`.
    fn rvalue(&mut self, rvalue: &Rvalue<'_>) {
        match rvalue {
            Rvalue::Use(operand)
            | Rvalue::Unary(_, operand)
            | Rvalue::Convert(operand, _)
            | Rvalue::Reinterpret(operand, _) => {
                self.operand(operand);
            }
            Rvalue::Binary(_, left, right) | Rvalue::CheckedBinary(_, left, right) => {
                self.operand(left);
                self.operand(right);
            }
            Rvalue::Aggregate(_, operands)
            | Rvalue::NewArray(_, operands)
            | Rvalue::ZeroedArray(_, operands)
            | Rvalue::Reshaped(_, operands) => {
                for operand in operands {
                    self.operand(operand);
                }
            }
            Rvalue::Length(place, _) => self.whole(place),
            _ => {}
        }
    }

    /// Counts the reads in `terminator`.
    fn terminator(&mut self, terminator: &TerminatorKind<'_>) {
        let (TerminatorKind::Call { arguments, .. }
        | TerminatorKind::ParallelFor { arguments, .. }) = terminator
        else {
            return;
        };
        for argument in arguments {
            match argument {
                Argument::Borrow(place) => {
                    self.whole(place);
                    self.element(place);
                }
                Argument::Owned(operand) => self.operand(operand),
                Argument::InOut(_) | Argument::Spread(_) => {}
            }
        }
    }

    /// Counts `operand` when it copies one element.
    fn operand(&mut self, operand: &Operand<'_>) {
        if let Operand::Copy(place) = operand {
            self.element(place);
        }
    }

    /// Counts `place` when it is a whole local.
    fn whole(&mut self, place: &Place) {
        if place.projections.is_empty() {
            self.0[place.local.index()] += 1;
        }
    }

    /// Counts `place` when it is one element of a local.
    fn element(&mut self, place: &Place) {
        if matches!(place.projections.as_slice(), [Projection::Index(_)]) {
            self.0[place.local.index()] += 1;
        }
    }
}
