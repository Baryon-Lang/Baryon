//! What can fail in a kernel, and what no kernel can be made from.

use super::{
    Database, Read, Types, axpy, block, compile, compile_with, copy, element, iteration, span,
};
use crate::opcode::Opcode;
use crate::{FailedCheck, Failure};
use mir::{BinaryOperator, Check, Local, Operand, ReductionOperator, Rvalue, TerminatorKind};
use types::Mode;

/// Each check that can fail is listed with its place in the source, so the host can report it.
#[test]
fn checks_are_listed_with_their_places() {
    let database = Database::default();
    let kernel = compile(&database, &axpy(&Types::new(&database)), &[]).unwrap();
    let [FailedCheck { failure, span: at }] = kernel.checks.as_slice() else {
        panic!("{:?}", kernel.checks);
    };
    assert!(matches!(
        failure,
        Failure::Check(Check::IndexInBounds { dimension: 0, .. })
    ));
    assert_eq!(*at, span(20));
}

/// Joining a sum of whole numbers fails a check when it overflows in a debug build, and wraps in
/// a release build, as on the processor.
#[test]
fn a_sum_that_overflows_is_checked_only_when_it_does_not_wrap() {
    let database = Database::default();
    let types = Types::new(&database);
    let mut body = iteration(&types, &[("total", types.i64, Mode::InOut)]);
    body.blocks.push(block(
        vec![(
            Local::new(2).into(),
            Rvalue::Binary(BinaryOperator::Add, copy(2), copy(1)),
        )],
        TerminatorKind::Return,
    ));
    let add = [ReductionOperator::Add];
    let recorded = |words: &[u32]| Read::new(words).count(Opcode::AtomicCompareExchange);
    let checked = compile_with(&database, &body, &add, false).unwrap();
    assert_eq!(checked.checks.len(), 1);
    assert_eq!(recorded(&checked.words), 1);
    let wrapping = compile_with(&database, &body, &add, true).unwrap();
    assert!(wrapping.checks.is_empty());
    assert_eq!(recorded(&wrapping.words), 0);
}

/// What a device cannot do is an error that names it, and the statement when one is at fault.
#[test]
fn unsupported_bodies_are_refused() {
    let database = Database::default();
    let types = Types::new(&database);
    let mut text = iteration(&types, &[("name", types.str, Mode::Borrow)]);
    text.blocks.push(block(Vec::new(), TerminatorKind::Return));
    assert_eq!(
        compile(&database, &text, &[]).unwrap_err().to_string(),
        "a loop on a GPU does not support a value of type `str` yet"
    );
    let mut remainder = iteration(&types, &[("x", types.array, Mode::InOut)]);
    let x = || Operand::Copy(element(2));
    remainder.blocks.push(block(
        vec![(
            element(2),
            Rvalue::Binary(BinaryOperator::Remainder, x(), x()),
        )],
        TerminatorKind::Return,
    ));
    let refused = compile(&database, &remainder, &[]).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "a loop on a GPU does not support `%` of floats yet"
    );
    assert_eq!(refused.span(), Some(span(10)));
}
