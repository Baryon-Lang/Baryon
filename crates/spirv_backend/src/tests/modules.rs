//! What a kernel's module holds: its arguments' places, the decorations that keep a driver from
//! changing a result, and the parts a reduction and a loop add.

use super::{
    Database, Read, Types, axpy, block, compile, compile_with, copy, element, iteration, span,
    total,
};
use crate::opcode::Opcode;
use mir::{
    BinaryOperator, BlockId, Constant, ConstantValue, LocalKind, Operand, ReductionOperator,
    Rvalue, TerminatorKind,
};
use std::collections::HashSet;
use types::{Complex, Integer, Mode, Primitive, Type, TypeKind};

/// SPIR-V's number for the decoration `NoContraction`: a driver may not fuse this operation
/// with another.
const NO_CONTRACTION: u32 = 42;

/// A loop's arguments follow the iteration count and the failure record's address, each where a
/// value of its type may start: `a` in 8 bytes, then `x` and `y` in 32 each.
#[test]
fn arguments_follow_the_count_and_the_record() {
    let database = Database::default();
    let kernel = compile(&database, &axpy(&Types::new(&database)), &[]).unwrap();
    assert_eq!(kernel.arguments, [Some(16), Some(24), Some(56)]);
    assert_eq!(kernel.size, 88);
    assert_eq!(kernel.group, 64);
    assert_eq!(Read::new(&kernel.words).entries(), ["main"]);
}

/// A device may not fuse a product and a sum into one rounding, or the bits would differ from
/// the processor's: every float operation says so.
#[test]
fn no_float_operation_may_be_fused() {
    let database = Database::default();
    let kernel = compile(&database, &axpy(&Types::new(&database)), &[]).unwrap();
    let read = Read::new(&kernel.words);
    let kept: HashSet<u32> = read
        .all(Opcode::Decorate)
        .filter(|decoration| decoration[1] == NO_CONTRACTION)
        .map(|decoration| decoration[0])
        .collect();
    let mut operations = 0;
    for opcode in [Opcode::FAdd, Opcode::FMul] {
        for operation in read.all(opcode) {
            assert!(kept.contains(&operation[1]));
            operations += 1;
        }
    }
    assert_eq!(operations, 2);
}

/// The same loop gives the same words every time, which keeps a build reproducible.
#[test]
fn the_same_loop_gives_the_same_words() {
    let database = Database::default();
    let types = Types::new(&database);
    let words = || compile(&database, &axpy(&types), &[]).unwrap().words;
    assert_eq!(words(), words());
}

/// A reduction adds the entry point that joins blocks, makes a group one block of 256
/// iterations, and has a results address of its own before the arguments.
#[test]
fn a_reduction_adds_the_joining_entry_point() {
    let database = Database::default();
    let body = total(&Types::new(&database), BinaryOperator::Add);
    let kernel = compile(&database, &body, &[ReductionOperator::Add]).unwrap();
    assert_eq!(kernel.group, 256);
    assert_eq!(kernel.arguments, [Some(24)]);
    assert_eq!(Read::new(&kernel.words).entries(), ["main", "combine"]);
}

/// Division is computed by a function of whole-number steps, written once however often it is
/// used. The device's own instruction, which Vulkan lets be off in the last bits, gives only a
/// first guess, in `f32`.
#[test]
fn division_is_exact_and_written_once() {
    let database = Database::default();
    let types = Types::new(&database);
    let functions = |divisions: usize| {
        let mut body = iteration(&types, &[("x", types.array, Mode::InOut)]);
        let divide = || {
            let x = || Operand::Copy(element(2));
            (element(2), Rvalue::Binary(BinaryOperator::Divide, x(), x()))
        };
        let statements = (0..divisions).map(|_| divide()).collect();
        body.blocks.push(block(statements, TerminatorKind::Return));
        let kernel = compile_with(&database, &body, &[], true).unwrap();
        let read = Read::new(&kernel.words);
        let double = read
            .all(Opcode::TypeFloat)
            .find(|ty| ty[1] == 64)
            .map(|ty| ty[0]);
        assert!(
            read.all(Opcode::FDiv)
                .all(|division| Some(division[0]) != double)
        );
        read.count(Opcode::Function)
    };
    assert_eq!(functions(1), functions(3));
    assert_eq!(functions(1), functions(0) + 1);
}

/// `%` and `//` of floats share one remainder, found by long division in a loop on whole numbers.
#[test]
fn a_float_remainder_is_long_division_written_once() {
    let database = Database::default();
    let types = Types::new(&database);
    let loops = |operators: &[BinaryOperator]| {
        let mut body = iteration(&types, &[("x", types.array, Mode::InOut)]);
        let x = || Operand::Copy(element(2));
        let statements = operators
            .iter()
            .map(|&operator| (element(2), Rvalue::Binary(operator, x(), x())))
            .collect();
        body.blocks.push(block(statements, TerminatorKind::Return));
        let kernel = compile_with(&database, &body, &[], true).unwrap();
        Read::new(&kernel.words).count(Opcode::LoopMerge)
    };
    let (floor, remainder) = (BinaryOperator::FloorDivide, BinaryOperator::Remainder);
    assert_eq!(loops(&[BinaryOperator::Divide]), 0);
    assert_eq!(loops(&[remainder]), 1);
    assert_eq!(loops(&[floor, remainder, floor]), 1);
}

/// A complex number is a pair of floats in memory and in a value: `x[i] = x[i] * x[i]` loads and
/// stores each part, and its four products, difference and sum may not be fused.
#[test]
fn a_complex_product_is_six_exact_operations_on_parts() {
    let database = Database::default();
    let types = Types::new(&database);
    let element_type = TypeKind::Primitive(Primitive::Complex(Complex::C128));
    let array = TypeKind::DeviceArray {
        element: Type::new(&database, element_type),
        rank: 1,
    };
    let array = Type::new(&database, array);
    let mut body = iteration(&types, &[("x", array, Mode::InOut)]);
    let x = || Operand::Copy(element(2));
    let square = Rvalue::Binary(BinaryOperator::Multiply, x(), x());
    body.blocks
        .push(block(vec![(element(2), square)], TerminatorKind::Return));
    let kernel = compile_with(&database, &body, &[], true).unwrap();
    let read = Read::new(&kernel.words);
    let counts = [Opcode::FMul, Opcode::FSub, Opcode::FAdd].map(|opcode| read.count(opcode));
    assert_eq!(counts, [4, 1, 1]);
    let kept = read
        .all(Opcode::Decorate)
        .filter(|decoration| decoration[1] == NO_CONTRACTION)
        .count();
    assert_eq!(kept, 6);
}

/// A loop inside an iteration becomes one of SPIR-V's structured loops, whose header names the
/// block after it and the block that goes round again.
#[test]
fn an_inner_loop_is_structured() {
    let database = Database::default();
    let types = Types::new(&database);
    let mut body = iteration(&types, &[("n", types.i64, Mode::Borrow)]);
    let j = body.push_local(types.i64, LocalKind::Temporary, span(0));
    let more = body.push_local(types.bool, LocalKind::Temporary, span(0));
    let whole = |value| {
        Operand::Constant(Constant {
            ty: types.i64,
            value: ConstantValue::Integer(value),
        })
    };
    let goto = || TerminatorKind::Goto(BlockId::new(1));
    body.blocks
        .push(block(vec![(j.into(), Rvalue::Use(whole(0)))], goto()));
    body.blocks.push(block(
        vec![(
            more.into(),
            Rvalue::Binary(BinaryOperator::Less, copy(j.index()), copy(2)),
        )],
        TerminatorKind::Branch {
            condition: copy(more.index()),
            then: BlockId::new(2),
            otherwise: BlockId::new(3),
        },
    ));
    body.blocks.push(block(
        vec![(
            j.into(),
            Rvalue::Binary(BinaryOperator::Add, copy(j.index()), whole(1)),
        )],
        goto(),
    ));
    body.blocks.push(block(Vec::new(), TerminatorKind::Return));
    let kernel = compile_with(&database, &body, &[], true).unwrap();
    assert_eq!(Read::new(&kernel.words).count(Opcode::LoopMerge), 1);
}

/// Reading a float's bits as an integer and back is one `OpBitcast` each way, and between two
/// integer types, which SPIR-V holds alike, none.
#[test]
fn reading_bits_is_a_bitcast() {
    let database = Database::default();
    let types = Types::new(&database);
    let bits = Type::new(
        &database,
        TypeKind::Primitive(Primitive::Integer(Integer::U64)),
    );
    let mut body = iteration(&types, &[("x", types.f64, Mode::Borrow)]);
    let unsigned = body.push_local(bits, LocalKind::Temporary, span(0));
    let signed = body.push_local(types.i64, LocalKind::Temporary, span(0));
    let back = body.push_local(types.f64, LocalKind::Temporary, span(0));
    body.blocks.push(block(
        vec![
            (unsigned.into(), Rvalue::Reinterpret(copy(2), bits)),
            (
                signed.into(),
                Rvalue::Reinterpret(copy(unsigned.index()), types.i64),
            ),
            (
                back.into(),
                Rvalue::Reinterpret(copy(signed.index()), types.f64),
            ),
        ],
        TerminatorKind::Return,
    ));
    let kernel = compile(&database, &body, &[]).unwrap();
    assert_eq!(Read::new(&kernel.words).count(Opcode::Bitcast), 2);
}
