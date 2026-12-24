//! Tests of the messages failed checks report: the lengths of a whole-array length check,
//! the exponent of integer `**`, the count of a shift, and the message of an assertion.

use super::{Database, end, primitive, span};
use crate::{BlockId, Body, Check, LocalKind, Operand, TerminatorKind};
use types::{Integer, Primitive, Type, TypeKind};

/// `a + b` over arrays checks that each dimension of `b` has `a`'s length, and the check reports
/// both lengths.
#[test]
fn same_length_check_reports_both_lengths() {
    let database = Database::default();
    let bool = primitive(&database, Primitive::Bool);
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let mut body = Body::new(bool, span());
    let expected = body.push_local(i64, LocalKind::Temporary, span());
    let found = body.push_local(i64, LocalKind::Temporary, span());
    let same = body.push_local(bool, LocalKind::Temporary, span());
    let check = Check::SameLength {
        dimension: 0,
        expected: Operand::Copy(expected.into()),
        found: Operand::Copy(found.into()),
    };
    assert_eq!(check.operands().len(), 2);
    body.push_block(end(TerminatorKind::Assert {
        condition: Operand::Copy(same.into()),
        check,
        target: BlockId::new(1),
    }));
    body.push_block(end(TerminatorKind::Return));

    assert_eq!(body.validate(&database), Vec::new());
    assert!(
        body.display(&database)
            .to_string()
            .contains("assert(copy _3, same length in dimension 0: copy _2 == copy _1) -> bb1;")
    );
}

/// Integer `x ** n` checks that `n` is not negative, and the check reports the exponent; its
/// multiplications check for overflow as `**`, which a release build leaves out. A negative
/// step, shift or `__len__` has no operand to report.
#[test]
fn exponent_check_reports_the_exponent() {
    let database = Database::default();
    let bool = primitive(&database, Primitive::Bool);
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let mut body = Body::new(bool, span());
    let exponent = body.push_local(i64, LocalKind::Temporary, span());
    let fits = body.push_local(bool, LocalKind::Temporary, span());
    let check = Check::NonNegativeExponent {
        exponent: Operand::Copy(exponent.into()),
    };
    assert_eq!(check.operands().len(), 1);
    assert!(!check.is_overflow() && Check::NoPowerOverflow.is_overflow());
    body.push_block(end(TerminatorKind::Assert {
        condition: Operand::Copy(fits.into()),
        check,
        target: BlockId::new(1),
    }));
    body.push_block(end(TerminatorKind::Assert {
        condition: Operand::Copy(fits.into()),
        check: Check::NonZeroStep { slice: false },
        target: BlockId::new(2),
    }));
    body.push_block(end(TerminatorKind::Assert {
        condition: Operand::Copy(fits.into()),
        check: Check::NonNegativeShift,
        target: BlockId::new(3),
    }));
    body.push_block(end(TerminatorKind::Assert {
        condition: Operand::Copy(fits.into()),
        check: Check::NonNegativeLength,
        target: BlockId::new(4),
    }));
    body.push_block(end(TerminatorKind::Assert {
        condition: Operand::Copy(fits.into()),
        check: Check::NonNegativeBound,
        target: BlockId::new(5),
    }));
    body.push_block(end(TerminatorKind::Return));

    assert_eq!(body.validate(&database), Vec::new());
    assert!(Check::NonNegativeLength.operands().is_empty());
    assert!(!Check::NonNegativeLength.is_overflow());
    assert!(Check::NonNegativeBound.operands().is_empty());
    assert!(!Check::NonNegativeBound.is_overflow());
    assert!(Check::NonNegativeShift.operands().is_empty());
    assert!(!Check::NonNegativeShift.is_overflow());
    let text = body.display(&database).to_string();
    assert!(text.contains("assert(copy _2, non-negative exponent: copy _1) -> bb1;"));
    assert!(text.contains("assert(copy _2, non-zero step) -> bb2;"));
    assert!(text.contains("assert(copy _2, non-negative shift count) -> bb3;"));
    assert!(text.contains("assert(copy _2, non-negative length) -> bb4;"));
    assert!(text.contains("assert(copy _2, non-negative bound) -> bb5;"));
}

/// An assertion reports its message's text when the statement has a message, and nothing
/// otherwise.
#[test]
fn assertion_check_reports_its_message() {
    let database = Database::default();
    let bool = primitive(&database, Primitive::Bool);
    let mut body = Body::new(bool, span());
    let str = Type::new(&database, TypeKind::Str);
    let text = body.push_local(str, LocalKind::Temporary, span());
    let fits = body.push_local(bool, LocalKind::Temporary, span());
    let checks =
        [None, Some(Operand::Move(text.into()))].map(|message| Check::Assertion { message });
    assert_eq!(
        checks.each_ref().map(|check| check.operands().len()),
        [0, 1]
    );
    for check in checks {
        body.push_block(end(TerminatorKind::Assert {
            condition: Operand::Copy(fits.into()),
            check,
            target: BlockId::new(1),
        }));
    }
    let written = body.display(&database).to_string();
    assert!(
        written.contains("assert(copy _2, assertion) -> bb1;"),
        "{written}"
    );
    assert!(
        written.contains("assert(copy _2, assertion: move _1) -> bb1;"),
        "{written}"
    );
}

/// `a, b = xs` checks that the list has two elements, and the check reports how many it has.
#[test]
fn unpack_check_reports_the_length() {
    let database = Database::default();
    let bool = primitive(&database, Primitive::Bool);
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let mut body = Body::new(bool, span());
    let found = body.push_local(i64, LocalKind::Temporary, span());
    let same = body.push_local(bool, LocalKind::Temporary, span());
    let mut check = Check::UnpackLength {
        expected: 2,
        found: Operand::Copy(found.into()),
    };
    assert_eq!(check.operands().len(), 1);
    assert_eq!(check.operands_mut().len(), 1);
    body.push_block(end(TerminatorKind::Assert {
        condition: Operand::Copy(same.into()),
        check,
        target: BlockId::new(1),
    }));
    body.push_block(end(TerminatorKind::Return));

    assert_eq!(body.validate(&database), Vec::new());
    assert!(
        body.display(&database)
            .to_string()
            .contains("assert(copy _2, 2 to unpack: copy _1) -> bb1;")
    );
}

/// `xs[::2] = ys` checks that the two have the same length, and the check reports both.
#[test]
fn stepped_slice_check_reports_both_lengths() {
    let database = Database::default();
    let bool = primitive(&database, Primitive::Bool);
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let mut body = Body::new(bool, span());
    let expected = body.push_local(i64, LocalKind::Temporary, span());
    let found = body.push_local(i64, LocalKind::Temporary, span());
    let same = body.push_local(bool, LocalKind::Temporary, span());
    let mut check = Check::SteppedSliceLength {
        expected: Operand::Copy(expected.into()),
        found: Operand::Copy(found.into()),
    };
    assert_eq!(check.operands().len(), 2);
    assert_eq!(check.operands_mut().len(), 2);
    body.push_block(end(TerminatorKind::Assert {
        condition: Operand::Copy(same.into()),
        check,
        target: BlockId::new(1),
    }));
    body.push_block(end(TerminatorKind::Return));

    assert_eq!(body.validate(&database), Vec::new());
    assert!(
        body.display(&database)
            .to_string()
            .contains("assert(copy _3, copy _2 assigned to a slice of copy _1) -> bb1;")
    );
}

/// `xs.remove(value)` checks that the list holds the value, and the check carries its text.
#[test]
fn item_check_reports_the_value() {
    let database = Database::default();
    let bool = primitive(&database, Primitive::Bool);
    let mut body = Body::new(bool, span());
    let text = body.push_local(
        Type::new(&database, TypeKind::Str),
        LocalKind::Temporary,
        span(),
    );
    let found = body.push_local(bool, LocalKind::Temporary, span());
    let mut check = Check::ItemPresent {
        value: Operand::Move(text.into()),
    };
    assert_eq!(check.operands().len(), 1);
    assert_eq!(check.operands_mut().len(), 1);
    body.push_block(end(TerminatorKind::Assert {
        condition: Operand::Copy(found.into()),
        check,
        target: BlockId::new(1),
    }));
    body.push_block(end(TerminatorKind::Return));

    assert_eq!(body.validate(&database), Vec::new());
    assert!(
        body.display(&database)
            .to_string()
            .contains("assert(copy _2, item present: move _1) -> bb1;")
    );
}

/// `s.remove(x)` checks that the element is in the set, and the check carries its text.
#[test]
fn element_present_check_carries_the_text() {
    let database = Database::default();
    let bool = primitive(&database, Primitive::Bool);
    let str = Type::new(&database, TypeKind::Str);
    let mut body = Body::new(bool, span());
    let text = body.push_local(str, LocalKind::Temporary, span());
    let found = body.push_local(bool, LocalKind::Temporary, span());
    let mut check = Check::ElementPresent {
        element: Operand::Move(text.into()),
    };
    assert_eq!(check.operands().len(), 1);
    assert_eq!(check.operands_mut().len(), 1);
    body.push_block(end(TerminatorKind::Assert {
        condition: Operand::Copy(found.into()),
        check,
        target: BlockId::new(1),
    }));
    body.push_block(end(TerminatorKind::Return));

    assert_eq!(body.validate(&database), Vec::new());
    assert!(
        body.display(&database)
            .to_string()
            .contains("assert(copy _2, element present: move _1) -> bb1;")
    );
}
