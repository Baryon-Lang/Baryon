//! The full product of two `u64`s with a carry added: one 128-bit multiplication and addition,
//! whose halves are stored high first.

use super::{Database, end, module, parameter, primitive, span};
use mir::{Argument, BlockId, Body, Builtin, Callee, Constant, Local, Operand};
use mir::{Place, TerminatorKind};
use types::{Integer, Mode, Primitive, Type, TypeKind};

/// `def wide(a: u64, b: u64) -> tuple[u64, u64]`, which gives the halves of `a * b + 1`.
#[test]
fn a_carrying_product_is_one_128_bit_step() {
    let database = Database::default();
    let word = primitive(&database, Primitive::Integer(Integer::U64));
    let pair = Type::new(&database, TypeKind::Tuple(vec![word, word]));
    let mut body = Body::new(pair, span());
    let a = body.push_local(word, parameter("a", Mode::Owned), span());
    let b = body.push_local(word, parameter("b", Mode::Owned), span());
    let read = |local: Local| Argument::Owned(Operand::Copy(Place::from(local)));
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::CarryingProduct),
        arguments: vec![
            read(a),
            read(b),
            Argument::Owned(Operand::Constant(Constant::integer(word, 1))),
        ],
        destination: Local::RETURN.into(),
        target: BlockId::new(1),
        error: None,
    }));
    body.push_block(end(TerminatorKind::Return));
    assert_eq!(
        module(&database, &[("wide", body)]),
        "\
define { i64, i64 } @wide(i64 %a1, i64 %a2) {
start:
  %_0 = alloca { i64, i64 }
  br label %bb0
bb0:
  %t0 = zext i64 %a1 to i128
  %t1 = zext i64 %a2 to i128
  %t2 = zext i64 1 to i128
  %t3 = mul nuw i128 %t0, %t1
  %t4 = add nuw i128 %t3, %t2
  %t5 = lshr i128 %t4, 64
  %t6 = trunc i128 %t5 to i64
  %t7 = getelementptr inbounds { i64, i64 }, ptr %_0, i32 0, i32 0
  store i64 %t6, ptr %t7
  %t8 = trunc i128 %t4 to i64
  %t9 = getelementptr inbounds { i64, i64 }, ptr %_0, i32 0, i32 1
  store i64 %t8, ptr %t9
  br label %bb1
bb1:
  %t10 = load { i64, i64 }, ptr %_0
  ret { i64, i64 } %t10
}
"
    );
}
