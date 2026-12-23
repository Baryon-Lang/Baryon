//! `math.exp`, `math.sin`, `math.cos` and `math.pow` in loops: the marks that let LLVM compute
//! eight iterations at once, the loops that get them, and that `clang` acts on them (roadmap
//! 1.13.26 and 1.13.28).

use super::{Database, end, module, parameter, primitive, span};
use mir::{
    Argument, BinaryOperator, BlockId, Body, Builtin, Callee, Check, Constant, Local, LocalKind,
    MathFunction, Operand, Rvalue, TerminatorKind,
};
use std::process::Command;
use types::{Float, Integer, Mode, Primitive, Type};

/// `def total(n: i64) -> T`: the sum over `i` below `n`,
/// of each of `functions` of `T(i)`, which is a power's base and exponent both.
///
/// The blocks are in lowering's order: the header, the step, the exit, then the loop's body, so
/// the body's jump to the step goes back in the order too but closes no loop.
fn total<'db>(database: &'db Database, float: Float, functions: &[MathFunction]) -> Body<'db> {
    let i64 = primitive(database, Primitive::Integer(Integer::I64));
    let bool = primitive(database, Primitive::Bool);
    let ty = primitive(database, Primitive::Float(float));
    let mut body = Body::new(ty, span());
    let n = body.push_local(i64, parameter("n", Mode::Borrow), span());
    let mut temporary = |ty: Type<'db>| body.push_local(ty, LocalKind::Temporary, span());
    let (i, more, sum, x) = (
        temporary(i64),
        temporary(bool),
        temporary(ty),
        temporary(ty),
    );
    let results: Vec<Local> = functions.iter().map(|_| temporary(ty)).collect();

    let (header, step, exit) = (BlockId::new(1), BlockId::new(2), BlockId::new(3));
    let first = 4;
    body.push_block(end(TerminatorKind::Goto(header)));
    body.push_block(end(TerminatorKind::Branch {
        condition: Operand::Copy(more.into()),
        then: BlockId::new(first),
        otherwise: exit,
    }));
    body.push_block(end(TerminatorKind::Goto(header)));
    body.push_block(end(TerminatorKind::Return));
    for (index, (&function, &result)) in functions.iter().zip(&results).enumerate() {
        body.push_block(end(TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Math(function)),
            arguments: vec![
                Argument::Owned(Operand::Copy(x.into()));
                if function == MathFunction::Power {
                    2
                } else {
                    1
                }
            ],
            destination: result.into(),
            target: BlockId::new(first + index + 1),
            error: None,
        }));
    }
    body.push_block(end(TerminatorKind::Goto(step)));

    let copy = |local: Local| Operand::Copy(local.into());
    let zero = Operand::Constant(Constant::integer(i64, 0));
    let one = Operand::Constant(Constant::integer(i64, 1));
    let add = BinaryOperator::Add;
    body.blocks[0].statements = vec![
        super::assign(i, Rvalue::Use(zero.clone())),
        super::assign(sum, Rvalue::Convert(zero, ty)),
    ];
    let less = Rvalue::Binary(BinaryOperator::Less, copy(i), copy(n));
    body.blocks[1].statements = vec![super::assign(more, less)];
    body.blocks[2].statements = vec![super::assign(i, Rvalue::Binary(add, copy(i), one))];
    body.blocks[3].statements = vec![super::assign(Local::RETURN, Rvalue::Use(copy(sum)))];
    body.blocks[first].statements = vec![super::assign(x, Rvalue::Convert(copy(i), ty))];
    body.blocks[first + functions.len()].statements = results
        .iter()
        .map(|&result| super::assign(sum, Rvalue::Binary(add, copy(sum), copy(result))))
        .collect();
    body
}

/// The call names the function of eight, written once for the module, and only the jump from the
/// step to the header asks for eight iterations.
#[test]
fn a_loop_of_an_exponential_asks_for_eight_iterations() {
    let database = Database::default();
    let body = || total(&database, Float::F64, &[MathFunction::Exp]);
    let text = module(&database, &[("first", body()), ("second", body())]);
    let call = "call double @baryon_rt_exp_f64(double %t3) \
                \"vector-function-abi-variant\"=\"_ZGV_LLVM_N8v_baryon_rt_exp_f64(baryon_exp_f64x8)\"";
    assert_eq!(text.matches(call).count(), 2, "{text}");
    let written = text.matches("define weak_odr hidden <8 x double> @baryon_exp_f64x8(");
    assert_eq!(written.count(), 1, "{text}");
    assert!(text.contains("br label %bb1, !llvm.loop !0\n"), "{text}");
    assert!(text.contains("br label %bb1, !llvm.loop !1\n"), "{text}");
    assert_eq!(text.matches("!llvm.loop").count(), 2, "{text}");
    let node = "!0 = distinct !{!0, !{!\"llvm.loop.vectorize.width\", i32 8}}\n";
    assert!(text.contains(node), "{text}");
}

/// A power's call names a function of two vectors, whose eight registers hold the bases, then the
/// exponents.
#[test]
fn a_loop_of_a_power_passes_two_vectors() {
    let database = Database::default();
    let body = total(&database, Float::F64, &[MathFunction::Power]);
    let text = module(&database, &[("total", body)]);
    let call = "call double @baryon_rt_pow_f64(double %t3, double %t3) \
                \"vector-function-abi-variant\"=\
                \"_ZGV_LLVM_N8vv_baryon_rt_pow_f64(baryon_pow_f64x8)\"";
    assert!(text.contains(call), "{text}");
    let written = "@baryon_pow_f64x8(<8 x double> %x, <8 x double> %y)";
    assert!(text.contains(written), "{text}");
    let last = "%y3 = shufflevector <8 x double> %y, <8 x double> poison, <2 x i32> <i32 6, i32 7>";
    assert!(text.contains(last), "{text}");
    let registers = "@baryon_rt_pow_f64x8(ptr %results, <2 x double> %x0, <2 x double> %x1, \
                     <2 x double> %x2, <2 x double> %x3, <2 x double> %y0, <2 x double> %y1, \
                     <2 x double> %y2, <2 x double> %y3)";
    assert!(text.contains(registers), "{text}");
}

/// A sine and a cosine of one angle are two calls in a loop, which LLVM can vectorize, and one
/// call that gives both outside of one.
#[test]
fn a_sine_and_a_cosine_are_apart_only_in_a_loop() {
    let database = Database::default();
    let functions = [MathFunction::Sin, MathFunction::Cos];
    let mut body = total(&database, Float::F64, &functions);
    let text = module(&database, &[("total", body.clone())]);
    assert!(text.contains("@baryon_rt_sin_f64("), "{text}");
    assert!(text.contains("@baryon_rt_cos_f64("), "{text}");
    assert!(!text.contains("sin_and_cos"), "{text}");

    // A check that can stop the program keeps LLVM from vectorizing the loop.
    let mut checked = body.clone();
    checked.blocks[2].terminator = end(TerminatorKind::Assert {
        condition: Operand::Copy(Local::new(3).into()),
        check: Check::NonZeroDivisor,
        target: BlockId::new(1),
    });
    let text = module(&database, &[("checked", checked)]);
    assert!(text.contains("@baryon_rt_sin_and_cos_f64("), "{text}");

    // The step returns instead of going round again.
    body.blocks[2].terminator = end(TerminatorKind::Return);
    let text = module(&database, &[("once", body)]);
    assert!(text.contains("@baryon_rt_sin_and_cos_f64("), "{text}");
    assert!(!text.contains("f64x8"), "{text}");
    assert!(!text.contains("!llvm.loop"), "{text}");
}

/// A sine in a loop and a cosine of the same local after it cannot be one call, so neither pays
/// for both.
#[test]
fn a_sine_and_a_cosine_of_different_loops_stay_apart() {
    let database = Database::default();
    let mut body = total(&database, Float::F64, &[MathFunction::Sin]);
    let (x, result) = (Local::new(5), Local::new(6));
    let after = body.push_block(end(TerminatorKind::Return));
    body.blocks[3].terminator = end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::Math(MathFunction::Cos)),
        arguments: vec![Argument::Owned(Operand::Copy(x.into()))],
        destination: result.into(),
        target: after,
        error: None,
    });
    let text = module(&database, &[("total", body)]);
    assert!(text.contains("@baryon_rt_sin_f64("), "{text}");
    assert!(text.contains("@baryon_rt_cos_f64("), "{text}");
    assert!(!text.contains("sin_and_cos"), "{text}");
}

/// A function with no form for eight numbers, or at `f32`, leaves its loop to LLVM.
#[test]
fn other_loops_ask_for_nothing() {
    let database = Database::default();
    let cases = [
        (Float::F64, MathFunction::Log),
        (Float::F64, MathFunction::Tan),
        (Float::F32, MathFunction::Exp),
    ];
    for (float, function) in cases {
        let text = module(
            &database,
            &[("total", total(&database, float, &[function]))],
        );
        assert!(!text.contains("!llvm.loop"), "{text}");
        assert!(!text.contains("x8"), "{text}");
    }
}

/// `clang` computes the loop eight at a time, and still adds the results one by one in order.
#[test]
fn clang_vectorizes_the_marked_loops() {
    let database = Database::default();
    let functions = [
        MathFunction::Exp,
        MathFunction::Sin,
        MathFunction::Cos,
        MathFunction::Power,
    ];
    for function in functions {
        let body = total(&database, Float::F64, &[function]);
        let text = module(&database, &[("total", body)]);
        let directory = super::scratch(&format!("eight-{}", function.name()));
        std::fs::write(directory.join("module.ll"), text).unwrap();
        // The options are the driver's.
        let output = Command::new("clang")
            .current_dir(&directory)
            .args(["-O2", "-mllvm", "-force-ordered-reductions=true"])
            .args(["-mllvm", "-hints-allow-reordering=false"])
            .args(["-Wno-override-module", "-S", "-emit-llvm", "module.ll"])
            .args(["-o", "-"])
            .output()
            .unwrap();
        let code = String::from_utf8(output.stdout).unwrap();
        let problems = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{problems}");
        let total = code.split("\n}").next().unwrap();
        assert!(total.contains("call <8 x double> @baryon_"), "{code}");
        assert!(total.contains("@llvm.vector.reduce.fadd.v8f64("), "{code}");
        assert!(!total.contains("reassoc"), "{code}");
    }
}
