//! The call that loads one array of a `.npz` archive (decision 0043).

use super::super::{Database, end, module, primitive, span};
use mir::{
    Argument, ArrayFile, BlockId, Body, Builtin, Callee, Constant, ConstantValue, ErrorEdge,
};
use mir::{LocalKind, Operand, TerminatorKind};
use types::{Float, Integer, Primitive, Type, TypeKind};

/// `grid = Array.load("grid.npz")["x"]` of an `Array[f32, 2]`, the member's bytes in an
/// `Array[u8, 1]`: the call of a `.npy` load with the member's name and the bytes' header.
#[test]
fn a_member_of_an_archive_is_loaded_from_its_bytes() {
    let database = Database::default();
    let none = Type::new(&database, TypeKind::None);
    let str = Type::new(&database, TypeKind::Str);
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let element = primitive(&database, Primitive::Float(Float::F32));
    let array = Type::new(&database, TypeKind::Array { element, rank: 2 });
    let element = primitive(&database, Primitive::Integer(Integer::U8));
    let bytes = Type::new(&database, TypeKind::Array { element, rank: 1 });
    let raised = Type::new(
        &database,
        TypeKind::Fallible {
            value: none,
            errors: vec![i64],
        },
    );
    let mut body = Body::new(none, span());
    let grid = body.push_local(array, LocalKind::Temporary, span());
    let held = body.push_local(bytes, LocalKind::Temporary, span());
    let error = body.push_local(raised, LocalKind::Temporary, span());
    let text = |text: &str| {
        Argument::Owned(Operand::Constant(Constant {
            ty: str,
            value: ConstantValue::Str(text.to_owned()),
        }))
    };
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::ArrayFile(ArrayFile::LoadMember)),
        arguments: vec![text("grid.npz"), text("x"), Argument::Borrow(held.into())],
        destination: grid.into(),
        target: BlockId::new(1),
        error: Some(ErrorEdge {
            error,
            target: BlockId::new(1),
        }),
    }));
    body.push_block(end(TerminatorKind::Return));
    let module = module(&database, &[("member", body)]);
    let call = module
        .lines()
        .find(|line| line.contains("call zeroext i1"))
        .unwrap();
    assert_eq!(
        call,
        "  %t8 = call zeroext i1 @baryon_rt_array_load_member(ptr %t0, i64 %t2, ptr %t3, \
         i64 %t5, ptr %_2, ptr %t7, ptr @baryon.str.2, i64 3, i64 2, ptr %_1, ptr %_3)"
    );
}
