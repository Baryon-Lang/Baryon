//! One conversion in place of two, for `u8(int(x))` in a loop that reports after itself
//! (roadmap 2.19).
//!
//! `int(x)` makes an `i64`, and few processors convert several floats to `i64`s at once: x86-64
//! has no such instruction before AVX-512. `u8(int(x))` took 1.57 ns an element of an `f64` array,
//! and `u8(x)`, which gives the same number, 0.85. So the loop converts `x` to the `u8` itself.
//!
//! # Why it changes nothing a program can see
//!
//! Both conversions cut the fraction off, so where the value fits they agree. Every value of the
//! narrow type is one of the wide type, so one that does not fit the wide type does not fit the
//! narrow one either: the loop notes a lost value exactly when one of the two would have failed.
//! Then the loop that runs again, which keeps both conversions, finds which of them to name.

use crate::late_loops::{place_type, widens};
use crate::ty::{Number, Types};
use mir::{Body, Local, LocalKind, Operand, Rvalue, StatementKind};
use std::collections::BTreeSet;
use types::Type;

/// The locals of a body that a block reads without having set them, by index: they carry a value
/// from one block to another. Locals only named within blocks that set them first do not, however
/// many copies of a loop name them.
pub(crate) struct Carried(BTreeSet<usize>);

impl Carried {
    /// Finds them. Costs one walk over `body`.
    pub(crate) fn of(body: &Body<'_>) -> Self {
        let mut carried = BTreeSet::new();
        for block in &body.blocks {
            let mut set = BTreeSet::new();
            for statement in &block.statements {
                let mut named: Vec<usize> = indices(statement.kind.locals());
                let made = match &statement.kind {
                    StatementKind::Assign(place, _) if place.projections.is_empty() => {
                        Some(place.local.index())
                    }
                    _ => None,
                };
                if let Some(at) = named.iter().position(|&local| Some(local) == made) {
                    named.remove(at);
                }
                carried.extend(named.into_iter().filter(|local| !set.contains(local)));
                set.extend(made);
            }
            let named = indices(block.terminator.kind.locals());
            carried.extend(named.into_iter().filter(|local| !set.contains(local)));
        }
        Self(carried)
    }

    /// Whether `local` holds a step of one expression of block `index`: set once in it, read once
    /// in it, and not carried to another block.
    fn is_step(&self, body: &Body<'_>, index: usize, local: Local) -> bool {
        let block = &body.blocks[index];
        let named = block
            .statements
            .iter()
            .flat_map(|statement| statement.kind.locals())
            .chain(block.terminator.kind.locals());
        body.locals[local.index()].kind == LocalKind::Temporary
            && !self.0.contains(&local.index())
            && named.filter(|&other| other == local).count() == 2
    }
}

/// The index of each of `locals`.
fn indices(locals: Vec<Local>) -> Vec<usize> {
    locals.into_iter().map(Local::index).collect()
}

/// In block `index` of `body`, joins each conversion of a float to an integer with a later one
/// that narrows its result, where nothing but copies come between and nothing else reads it.
pub(crate) fn convert_at_once<'db>(
    types: Types<'_, 'db>,
    body: &mut Body<'db>,
    carried: &Carried,
    index: usize,
) {
    // From the last on, so that taking statements out moves none that is still to be looked at.
    for last in (1..body.blocks[index].statements.len()).rev() {
        let Some((first, float)) = widened(types, body, carried, index, last) else {
            continue;
        };
        let statements = &mut body.blocks[index].statements;
        if let StatementKind::Assign(_, Rvalue::Convert(from, _)) = &mut statements[last].kind {
            *from = float;
            statements.drain(first..last);
        }
    }
}

/// Where statement `last` of block `index` narrows an integer that an earlier statement converted
/// from a float: the number of that statement, and the float.
fn widened<'db>(
    types: Types<'_, 'db>,
    body: &Body<'db>,
    carried: &Carried,
    index: usize,
    last: usize,
) -> Option<(usize, Operand<'db>)> {
    let integer = |ty: Type<'db>| match types.number(ty)? {
        Number::Integer { bits, signed } => Some((bits, signed)),
        _ => None,
    };
    let statements = &body.blocks[index].statements;
    let StatementKind::Assign(_, Rvalue::Convert(from, narrow)) = &statements.get(last)?.kind
    else {
        return None;
    };
    let mut read = from;
    for (first, statement) in statements[..last].iter().enumerate().rev() {
        let (Operand::Copy(place) | Operand::Move(place)) = read else {
            return None;
        };
        let StatementKind::Assign(made, value) = &statement.kind else {
            return None;
        };
        if made != place
            || !made.projections.is_empty()
            || !carried.is_step(body, index, made.local)
        {
            return None;
        }
        match value {
            Rvalue::Use(copied) => read = copied,
            Rvalue::Convert(float, wide) => {
                let from = match float {
                    Operand::Copy(place) | Operand::Move(place) => place_type(types, body, place)?,
                    Operand::Constant(constant) => constant.ty,
                };
                let joins = matches!(types.number(from), Some(Number::Float(_)))
                    && widens(integer(*narrow)?, integer(*wide)?);
                return joins.then(|| (first, float.clone()));
            }
            _ => return None,
        }
    }
    None
}
