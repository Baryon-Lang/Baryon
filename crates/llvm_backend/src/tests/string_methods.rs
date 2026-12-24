//! `str`'s methods (roadmap 1.13.12): each is one call of its runtime function, with each `str`
//! passed as its bytes and their count, the "not owned" bit masked off.

use super::{Database, end, module, parameter, primitive, span};
use mir::{Argument, BlockId, Body, Builtin, Callee, Constant, ConstantValue, ErrorEdge, Operand};
use mir::{Local, LocalKind, TerminatorKind, TextMethod};
use types::{Integer, Mode, Primitive, Type, TypeKind};

/// `def fields(line: str) -> list[str]: return line.split(",")`: the separator's length is
/// checked first, an empty one panics as Python's `ValueError` would, then the runtime writes
/// the new list straight into the return value's header.
#[test]
fn split_checks_the_separator_and_writes_the_list() {
    let database = Database::default();
    let str = Type::new(&database, TypeKind::Str);
    let list = Type::new(&database, TypeKind::List(str));
    let mut body = Body::new(list, span());
    let line = body.push_local(str, parameter("line", Mode::Borrow), span());
    let comma = Operand::Constant(Constant {
        ty: str,
        value: ConstantValue::Str(",".to_owned()),
    });
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::Text(TextMethod::Split)),
        arguments: vec![Argument::Borrow(line.into()), Argument::Owned(comma)],
        destination: Local::RETURN.into(),
        target: BlockId::new(1),
        error: None,
    }));
    body.push_block(end(TerminatorKind::Return));
    let written = module(&database, &[("fields", body)]);
    for expected in [
        "  %t7 = icmp ne i64 %t6, 0\n",
        "  call void @baryon_rt_str_split(ptr %t1, i64 %t3, ptr %t4, i64 %t6, ptr %_0)\n",
        "declare void @baryon_rt_str_split(ptr, i64, ptr, i64, ptr) nounwind\n",
        "empty separator",
    ] {
        assert!(
            written.contains(expected),
            "{expected} missing from\n{written}"
        );
    }
}

/// `def middle(name: str, start: int, count: int) -> str: return name[start:start + count]`,
/// reduced to its call: the text, then three `i64` positions; the runtime returns a new owned
/// `str`, stored as it is. A plain text's bytes are copied from the position first, with no call
/// to find it. The positions are registers: `start` is the parameter itself, and
/// `count`, a temporary this reduced body never assigns, reads as `poison`.
#[test]
fn take_passes_positions_and_returns_owned_text() {
    let database = Database::default();
    let str = Type::new(&database, TypeKind::Str);
    let int = Type::new(
        &database,
        TypeKind::Primitive(Primitive::Integer(Integer::I64)),
    );
    let mut body = Body::new(str, span());
    let name = body.push_local(str, parameter("name", Mode::Borrow), span());
    let start = body.push_local(int, parameter("start", Mode::Owned), span());
    let count = body.push_local(int, LocalKind::Temporary, span());
    let one = Operand::Constant(Constant::integer(int, 1));
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::Text(TextMethod::Take)),
        arguments: vec![
            Argument::Borrow(name.into()),
            Argument::Owned(Operand::Copy(start.into())),
            Argument::Owned(Operand::Copy(count.into())),
            Argument::Owned(one),
        ],
        destination: Local::RETURN.into(),
        target: BlockId::new(1),
        error: None,
    }));
    body.push_block(end(TerminatorKind::Return));
    let written = module(&database, &[("middle", body)]);
    for expected in [
        "  %t9 = call { ptr, i64 } @baryon_rt_text_copy(ptr %t8, i64 poison)\n",
        "call { ptr, i64 } @baryon_rt_str_take(ptr %t14, i64 %t16, i64 %a2, i64 poison, i64 1)\n",
        "declare { ptr, i64 } @baryon_rt_str_take(ptr, i64, i64, i64, i64) nounwind\n",
    ] {
        assert!(
            written.contains(expected),
            "{expected} missing from\n{written}"
        );
    }
}

/// `def at(name: str, index: int) -> str: return name[index]`, reduced to its call: the character
/// of a plain text is a constant, flagged as not owned and plain, and any other text's comes
/// from the runtime.
#[test]
fn a_character_of_plain_text_is_a_constant() {
    let database = Database::default();
    let str = Type::new(&database, TypeKind::Str);
    let int = primitive(&database, Primitive::Integer(Integer::I64));
    let mut body = Body::new(str, span());
    let name = body.push_local(str, parameter("name", Mode::Borrow), span());
    let index = body.push_local(int, parameter("index", Mode::Owned), span());
    let one = || Argument::Owned(Operand::Constant(Constant::integer(int, 1)));
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::Text(TextMethod::Take)),
        arguments: vec![
            Argument::Borrow(name.into()),
            Argument::Owned(Operand::Copy(index.into())),
            one(),
            one(),
        ],
        destination: Local::RETURN.into(),
        target: BlockId::new(1),
        error: None,
    }));
    body.push_block(end(TerminatorKind::Return));
    let written = module(&database, &[("at", body)]);
    for expected in [
        "  %t9 = load i8, ptr %t8\n",
        "  %t11 = getelementptr inbounds i8, ptr @baryon.str.0, i64 %t10\n",
        "  %t13 = insertvalue { ptr, i64 } %t12, i64 -4611686018427387903, 1\n",
        "@baryon.str.0 = private unnamed_addr constant [128 x i8] c\"\\00\\01",
        "@baryon_rt_str_take(ptr %t15, i64 %t17, i64 %a2, i64 1, i64 1)\n",
    ] {
        assert!(
            written.contains(expected),
            "{expected} missing from\n{written}"
        );
    }
}

/// `n = int("42")` (decision 0037): the runtime reads the number into the destination and
/// raises through the error edge's local, so its failure flag picks the edge's block. `i64`
/// stands for `ValueError`, since the backend only passes the local's address.
#[test]
fn reading_a_number_branches_on_the_failure_flag() {
    let database = Database::default();
    let none = Type::new(&database, TypeKind::None);
    let str = Type::new(&database, TypeKind::Str);
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let raised = Type::new(
        &database,
        TypeKind::Fallible {
            value: none,
            errors: vec![i64],
        },
    );
    let mut body = Body::new(none, span());
    let number = body.push_local(i64, LocalKind::Temporary, span());
    let error = body.push_local(raised, LocalKind::Temporary, span());
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::Text(TextMethod::ParseInt)),
        arguments: vec![Argument::Owned(Operand::Constant(Constant {
            ty: str,
            value: ConstantValue::Str("42".to_owned()),
        }))],
        destination: number.into(),
        target: BlockId::new(1),
        error: Some(ErrorEdge {
            error,
            target: BlockId::new(2),
        }),
    }));
    body.push_block(end(TerminatorKind::Return));
    body.push_block(end(TerminatorKind::Return));
    assert_eq!(
        module(&database, &[("read", body)]),
        "\
define void @read() {
start:
  %_1 = alloca i64
  %_2 = alloca { i8, [1 x i64] }
  br label %bb0
bb0:
  %t0 = extractvalue { ptr, i64 } { ptr @baryon.str.0, i64 -4611686018427387902 }, 0
  %t1 = extractvalue { ptr, i64 } { ptr @baryon.str.0, i64 -4611686018427387902 }, 1
  %t2 = and i64 %t1, 4611686018427387903
  %t3 = call zeroext i1 @baryon_rt_str_parse_int(ptr %t0, i64 %t2, ptr %_1, ptr %_2)
  br i1 %t3, label %bb2, label %bb1
bb1:
  ret void
bb2:
  ret void
}

@baryon.str.0 = private unnamed_addr constant [2 x i8] c\"42\"

declare zeroext i1 @baryon_rt_str_parse_int(ptr, i64, ptr, ptr) nounwind
"
    );
}

/// `def dots(name: str) -> str: return name.ljust(8, ".")`: the fill is checked to be one
/// character, then the runtime pads the text on the side the last argument names.
#[test]
fn padding_checks_the_fill() {
    let database = Database::default();
    let str = Type::new(&database, TypeKind::Str);
    let int = primitive(&database, Primitive::Integer(Integer::I64));
    let mut body = Body::new(str, span());
    let name = body.push_local(str, parameter("name", Mode::Borrow), span());
    let dot = Operand::Constant(Constant {
        ty: str,
        value: ConstantValue::Str(".".to_owned()),
    });
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::Text(TextMethod::PadEnd)),
        arguments: vec![
            Argument::Borrow(name.into()),
            Argument::Owned(Operand::Constant(Constant::integer(int, 8))),
            Argument::Owned(dot),
        ],
        destination: Local::RETURN.into(),
        target: BlockId::new(1),
        error: None,
    }));
    body.push_block(end(TerminatorKind::Return));
    let written = module(&database, &[("dots", body)]);
    for expected in [
        "  %t7 = call i64 @baryon_rt_str_length(ptr %t4, i64 %t6)\n  %t8 = icmp eq i64 %t7, 1\n",
        "@baryon_rt_str_pad(ptr %t1, i64 %t3, i64 8, ptr %t4, i64 %t6, i32 2)\n",
        "the fill character must be exactly one character long",
    ] {
        assert!(
            written.contains(expected),
            "{expected} missing from\n{written}"
        );
    }
}

/// `key, _, _ = line.partition("=")`: the separator is checked, then the runtime writes the
/// three texts straight into the destination tuple; the last argument before it says which end
/// the search starts from.
#[test]
fn partition_writes_the_tuple() {
    let database = Database::default();
    let str = Type::new(&database, TypeKind::Str);
    let parts = Type::new(&database, TypeKind::Tuple(vec![str; 3]));
    let mut body = Body::new(parts, span());
    let line = body.push_local(str, parameter("line", Mode::Borrow), span());
    let equals = Operand::Constant(Constant {
        ty: str,
        value: ConstantValue::Str("=".to_owned()),
    });
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::Text(TextMethod::PartitionEnd)),
        arguments: vec![Argument::Borrow(line.into()), Argument::Owned(equals)],
        destination: Local::RETURN.into(),
        target: BlockId::new(1),
        error: None,
    }));
    body.push_block(end(TerminatorKind::Return));
    let written = module(&database, &[("cut", body)]);
    for expected in [
        "call void @baryon_rt_str_partition(ptr %t1, i64 %t3, ptr %t4, i64 %t6, i1 zeroext true, ptr %_0)\n",
        "empty separator",
    ] {
        assert!(
            written.contains(expected),
            "{expected} missing from\n{written}"
        );
    }
}
