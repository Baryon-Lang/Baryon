//! What can fail in a kernel, and what no kernel can be made from.

use super::{
    Database, Read, Types, axpy, block, compile, compile_with, copy, element, iteration, span,
};
use crate::opcode::Opcode;
use crate::{FailedCheck, Failure};
use mir::{
    BinaryOperator, BlockId, Check, Constant, ConstantValue, Local, LocalKind, Operand, Piece,
    Place, Projection, ReductionOperator, Rvalue, StatementKind, TerminatorKind,
};
use types::{FormatSpec, Mode, Type, TypeKind};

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

/// The text an `assert` builds for its message on the way to its panic is left out, and the
/// check has no message, so the host quotes the source; a message that is a constant stays.
#[test]
fn messages_of_assertions_are_not_built() {
    let database = Database::default();
    let types = Types::new(&database);
    let mut body = iteration(&types, &[("n", types.i64, Mode::Borrow)]);
    let holds = body.push_local(types.bool, LocalKind::Temporary, span(0));
    let text = body.push_local(types.str, LocalKind::Temporary, span(0));
    let less = Rvalue::Binary(BinaryOperator::Less, copy(1), copy(2));
    body.blocks.push(block(
        vec![(holds.into(), less)],
        TerminatorKind::Branch {
            condition: copy(holds.index()),
            then: BlockId::new(2),
            otherwise: BlockId::new(1),
        },
    ));
    let piece = Piece::Value(Local::new(1).into(), FormatSpec::default());
    body.blocks.push(block(
        vec![(text.into(), Rvalue::Format(vec![piece]))],
        TerminatorKind::Assert {
            condition: copy(holds.index()),
            check: Check::Assertion {
                message: Some(Operand::Move(text.into())),
            },
            target: BlockId::new(3),
        },
    ));
    body.blocks.push(block(Vec::new(), TerminatorKind::Return));
    body.blocks
        .push(block(Vec::new(), TerminatorKind::Unreachable));
    let assertion = |message| FailedCheck {
        failure: Failure::Check(Check::Assertion { message }),
        span: span(20),
    };
    let kernel = compile(&database, &body, &[]).unwrap();
    assert_eq!(kernel.checks, [assertion(None)]);
    let written = Operand::Constant(Constant {
        ty: types.str,
        value: ConstantValue::Str("assertion failed: too big".to_owned()),
    });
    body.blocks[0].terminator.kind = TerminatorKind::Assert {
        condition: copy(holds.index()),
        check: Check::Assertion {
            message: Some(written.clone()),
        },
        target: BlockId::new(2),
    };
    body.locals[text.index()].ty = types.none;
    let kernel = compile(&database, &body, &[]).unwrap();
    assert_eq!(kernel.checks, [assertion(Some(written))]);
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
    let mut power = iteration(&types, &[("x", types.array, Mode::InOut)]);
    let x = || Operand::Copy(element(2));
    power.blocks.push(block(
        vec![(element(2), Rvalue::Binary(BinaryOperator::Power, x(), x()))],
        TerminatorKind::Return,
    ));
    let refused = compile(&database, &power, &[]).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "a loop on a GPU does not support `**` of floats yet"
    );
    assert_eq!(refused.span(), Some(span(10)));
}

/// A part of a tuple no device can hold, such as a text, stops a loop only where the loop uses it
/// (issue #3398).
#[test]
fn a_part_no_device_holds_is_refused_where_it_is_used() {
    let database = Database::default();
    let types = Types::new(&database);
    let items = vec![types.str, types.array, types.f64];
    let tuple = Type::new(&database, TypeKind::Tuple(items));
    let part = |index| Place::from(Local::new(2)).project(Projection::Field(index));
    let mut body = iteration(&types, &[("pair", tuple, Mode::Borrow)]);
    let number = body.push_local(types.f64, LocalKind::Temporary, span(0));
    let element = part(1).project(Projection::Index(vec![Local::new(1)]));
    body.blocks.push(block(
        vec![
            (number.into(), Rvalue::Use(Operand::Copy(part(2)))),
            (element, Rvalue::Use(copy(number.index()))),
        ],
        TerminatorKind::Return,
    ));
    compile(&database, &body, &[]).unwrap();
    let text = body.push_local(types.str, LocalKind::Temporary, span(0));
    let used = Rvalue::Use(Operand::Copy(part(0)));
    body.blocks[0].statements[0].kind = StatementKind::Assign(text.into(), used);
    let refused = compile(&database, &body, &[]).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "a loop on a GPU does not support a value of type `str` yet"
    );
}
