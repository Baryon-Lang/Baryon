//! `math.exp`, `math.sin`, `math.cos`, arcsines, arctangents, hypotenuses and powers in loops:
//! the marks that let LLVM compute eight iterations at once, the loops that get them, and that
//! `clang` acts on them (roadmap 1.13.26).

use super::{Database, end, module, parameter, primitive, span};
use mir::{
    Argument, BinaryOperator, BlockId, Body, Builtin, Callee, Check, Constant, Local, LocalKind,
    MathFunction, Operand, Place, Projection, Rvalue, Statement, StatementKind, TerminatorKind,
};
use std::process::Command;
use types::{Float, Integer, Mode, Primitive, Type, TypeKind};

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
            arguments: vec![Argument::Owned(Operand::Copy(x.into())); function.arity()],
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
                     <2 x double> %y2, <2 x double> %y3, i32 255)";
    assert!(text.contains(registers), "{text}");
}

/// The call of a logarithm, an arcsine or an arctangent names a function of one vector, and those of
/// a point and of two sides functions of two.
#[test]
fn a_loop_of_logarithms_arctangents_and_hypotenuses_asks_for_eight_iterations() {
    let database = Database::default();
    for (function, name, vectors) in [
        (MathFunction::Log, "log", "v"),
        (MathFunction::Log2, "log2", "v"),
        (MathFunction::Log10, "log10", "v"),
        (MathFunction::Asin, "asin", "v"),
        (MathFunction::Atan, "atan", "v"),
        (MathFunction::Atan2, "atan2", "vv"),
        (MathFunction::Hypot, "hypot", "vv"),
    ] {
        let body = total(&database, Float::F64, &[function]);
        let text = module(&database, &[("total", body)]);
        let mark = format!("\"_ZGV_LLVM_N8{vectors}_baryon_rt_{name}_f64(baryon_{name}_f64x8)\"");
        assert!(text.contains(&mark), "{text}");
        assert!(
            text.contains(&format!("@baryon_rt_{name}_f64x8(")),
            "{text}"
        );
        assert!(
            text.contains("!\"llvm.loop.vectorize.width\", i32 8"),
            "{text}"
        );
    }
}

/// A sine and a cosine of one angle are one call that gives both, which has a form for eight
/// angles in a loop LLVM can vectorize.
#[test]
fn a_sine_and_a_cosine_of_one_angle_are_one_call() {
    let database = Database::default();
    let functions = [MathFunction::Sin, MathFunction::Cos];
    let mut body = total(&database, Float::F64, &functions);
    let text = module(&database, &[("total", body.clone())]);
    let packed = "_ZGV_LLVM_N8v_baryon_sin_and_cos_f64_packed(baryon_sin_and_cos_f64x8)";
    assert_eq!(text.matches(packed).count(), 2, "{text}");
    assert!(!text.contains("@baryon_rt_sin_f64("), "{text}");
    let one = with_cosine(total(&database, Float::F64, &[MathFunction::Exp]));
    let code = optimized("eight-pairs", &module(&database, &[("total", one)]));
    let calls = code.matches("call <8 x fp128> @baryon_sin_and_cos_f64x8(");
    assert_eq!(calls.count(), 1, "{code}");

    // A check that can stop the program keeps LLVM from vectorizing the loop.
    let mut checked = body.clone();
    checked.blocks[2].terminator = end(TerminatorKind::Assert {
        condition: Operand::Copy(Local::new(3).into()),
        check: Check::NonZeroDivisor,
        target: BlockId::new(1),
    });
    let text = module(&database, &[("checked", checked)]);
    assert!(text.contains("@baryon_rt_sin_and_cos_f64("), "{text}");
    assert!(!text.contains("f64x8"), "{text}");

    // The step returns instead of going round again.
    body.blocks[2].terminator = end(TerminatorKind::Return);
    let text = module(&database, &[("once", body)]);
    assert!(text.contains("@baryon_rt_sin_and_cos_f64("), "{text}");
    assert!(!text.contains("f64x8"), "{text}");
    assert!(!text.contains("!llvm.loop"), "{text}");
}

/// [`total`] of an exponential that only even passes take, `if i & 1 == 0: total += exp(x)`.
fn sometimes(database: &Database) -> Body<'_> {
    sometimes_of(database, MathFunction::Exp)
}

/// [`sometimes`] with `function` in place of the exponential.
fn sometimes_of(database: &Database, function: MathFunction) -> Body<'_> {
    let i64 = primitive(database, Primitive::Integer(Integer::I64));
    let bool = primitive(database, Primitive::Bool);
    let mut body = total(database, Float::F64, &[function]);
    let bit = body.push_local(i64, LocalKind::Temporary, span());
    let even = body.push_local(bool, LocalKind::Temporary, span());
    let integer = |value| Operand::Constant(Constant::integer(i64, value));
    let copy = |local: Local| Operand::Copy(local.into());
    let test = body.push_block(end(TerminatorKind::Branch {
        condition: copy(even),
        then: BlockId::new(4),
        otherwise: BlockId::new(2),
    }));
    let and = Rvalue::Binary(BinaryOperator::BitAnd, copy(Local::new(2)), integer(1));
    let equal = Rvalue::Binary(BinaryOperator::Equal, copy(bit), integer(0));
    // `x` is ready before the test, so the exponential alone is behind it.
    let mut before = std::mem::take(&mut body.blocks[4].statements);
    before.extend([super::assign(bit, and), super::assign(even, equal)]);
    body.blocks[test.index()].statements = before;
    let TerminatorKind::Branch { then, .. } = &mut body.blocks[1].terminator.kind else {
        unreachable!("the header tests the counter");
    };
    *then = test;
    body
}

/// [`sometimes`] with a check after the test that can stop the program, which LLVM cannot
/// vectorize.
fn checked(database: &Database) -> Body<'_> {
    let mut body = sometimes(database);
    body.blocks[5].terminator = end(TerminatorKind::Assert {
        condition: Operand::Copy(Local::new(3).into()),
        check: Check::NonZeroDivisor,
        target: BlockId::new(2),
    });
    body
}

/// A loop that takes an exponential in some passes only, and that LLVM cannot vectorize or that
/// may end in the middle of a pass, does not ask for eight at a time.
#[test]
fn a_loop_that_may_skip_its_exponential_and_stop_asks_for_nothing() {
    let database = Database::default();
    let mut leaves = sometimes(&database);
    let TerminatorKind::Branch { otherwise, .. } = &mut leaves.blocks[6].terminator.kind else {
        unreachable!("the last block tests for an even pass");
    };
    *otherwise = BlockId::new(3);
    for body in [checked(&database), leaves] {
        assert_eq!(body.validate(&database), Vec::new());
        let text = module(&database, &[("total", body)]);
        assert!(text.contains("call double @baryon_rt_exp_f64("), "{text}");
        assert!(text.contains("call void @llvm.sideeffect()"), "{text}");
        assert!(!text.contains("f64x8"), "{text}");
        assert!(!text.contains("!llvm.loop"), "{text}");
    }
}

/// `clang` leaves such an exponential behind its test, so the passes that skip it do not pay for
/// it (issue #2358). Were the call made first and its result then dropped or kept, its block would
/// also make the test, whose `and` finds the even passes.
#[test]
fn clang_keeps_an_exponential_behind_its_test() {
    let database = Database::default();
    let text = module(&database, &[("total", checked(&database))]);
    let code = optimized("eight-checked", &text);
    let blocks = code.split("\n\n");
    let calling: Vec<&str> = blocks
        .filter(|block| block.contains("call double @baryon_rt_exp_f64("))
        .collect();
    assert_eq!(calling.len(), 1, "{code}");
    assert!(!calling[0].contains(" = and i64 "), "{code}");
}

/// In a loop LLVM can vectorize, an exponential that some passes skip calls the function that
/// stays behind the test, and names the one of eight that takes which of them need it. The passes
/// that skip it add -0.0 to the sum, so that every pass adds.
#[test]
fn a_loop_that_may_skip_its_exponential_shares_it_with_a_mask() {
    let database = Database::default();
    let body = sometimes(&database);
    assert_eq!(body.validate(&database), Vec::new());
    let text = module(&database, &[("total", body)]);
    let call = "call double @baryon_exp_f64_tested(double %t3) \"vector-function-abi-variant\"=\
                \"_ZGV_LLVM_M8v_baryon_exp_f64_tested(baryon_exp_f64x8_tested)\"";
    assert_eq!(
        text.matches("@baryon_exp_f64_tested(double %t").count(),
        1,
        "{text}"
    );
    assert!(
        text.contains(&call.replace("%t3", &argument(&text))),
        "{text}"
    );
    assert!(!text.contains("llvm.sideeffect"), "{text}");
    assert!(text.contains("[ 0x8000000000000000, "), "{text}");
    assert_eq!(text.matches("!llvm.loop").count(), 1, "{text}");

    let older = crate::without_masks(&text);
    assert!(!older.contains("_ZGV_LLVM_M8v"), "{older}");
    assert_eq!(older.lines().count(), text.lines().count());
}

/// A power behind a test names the function of eight that takes two vectors and which of the eight
/// need it, and that one calls the function of one pair when only one does.
#[test]
fn a_loop_that_may_skip_its_power_shares_it_with_a_mask() {
    let database = Database::default();
    let body = sometimes_of(&database, MathFunction::Power);
    let text = module(&database, &[("total", body)]);
    let name = "\"_ZGV_LLVM_M8vv_baryon_pow_f64_tested(baryon_pow_f64x8_tested)\"";
    assert!(text.contains(name), "{text}");
    let eight = "@baryon_pow_f64x8_tested(<8 x double> %x, <8 x double> %y, <8 x i1> %needed)";
    assert!(text.contains(eight), "{text}");
    let one = "call double @baryon_rt_pow_f64(double %x.one, double %y.one)";
    assert!(text.contains(one), "{text}");
    assert!(!crate::without_masks(&text).contains("_ZGV_LLVM_M8v"));
}

/// [`sometimes`] with an array `a`, whose element `a[i]` the exponential takes, behind the test, and
/// which every pass reads too when `always`; and which is then set `stores` times.
fn sometimes_of_an_element<'db>(database: &'db Database, always: bool, stores: usize) -> Body<'db> {
    let mut body = sometimes(database);
    let i64 = primitive(database, Primitive::Integer(Integer::I64));
    let element = primitive(database, Primitive::Float(Float::F64));
    let array = Type::new(database, TypeKind::Array { element, rank: 1 });
    let a = body.push_local(array, LocalKind::Temporary, span());
    // Each `a[i]` has a copy of the counter of its own, as lowering writes it.
    let read = |body: &mut Body<'db>, block: usize, into: Local| {
        let index = body.push_local(i64, LocalKind::Temporary, span());
        let place = Place::from(a).project(Projection::Index(vec![index]));
        let counter = Rvalue::Use(Operand::Copy(Local::new(2).into()));
        body.blocks[block].statements.extend([
            super::assign(index, counter),
            super::assign(into, Rvalue::Use(Operand::Copy(place.clone()))),
        ]);
        place
    };
    if always {
        let first = body.push_local(element, LocalKind::Temporary, span());
        read(&mut body, 6, first);
    }
    let place = read(&mut body, 4, Local::new(5));
    for _ in 0..stores {
        let place = place.clone();
        let result = Rvalue::Use(Operand::Copy(Local::new(6).into()));
        body.blocks[5].statements.push(Statement {
            kind: StatementKind::Assign(place, result),
            span: span(),
        });
    }
    body
}

/// Eight passes share an exponential of an element behind a test only when every pass reads that
/// element, and at most one is stored behind the test: LLVM would write a jump for each load and
/// store, which took up to five times as long as one pass at a time.
#[test]
fn an_element_only_some_passes_reach_keeps_them_apart() {
    let database = Database::default();
    for (always, stores, shared) in [
        (true, 0, true),
        (true, 1, true),
        (true, 2, false),
        (false, 0, false),
    ] {
        let body = sometimes_of_an_element(&database, always, stores);
        let text = module(&database, &[("total", body)]);
        assert_eq!(text.contains("_ZGV_LLVM_M8v"), shared, "{text}");
        assert_eq!(text.contains("!llvm.loop"), shared, "{text}");
        assert_eq!(
            text.contains("call double @baryon_rt_exp_f64(double %t"),
            !shared,
            "{text}"
        );
    }
}

/// An element read right before the test for the call behind it, as the `bounds_hoisting` crate
/// writes it, lets eight passes share the call. A call of `llvm.sideeffect` before the jump keeps
/// LLVM from moving the read back behind the test.
#[test]
fn an_element_read_before_the_test_is_kept_there() {
    let database = Database::default();
    let mut body = sometimes_of_an_element(&database, false, 0);
    let [index, read] = std::mem::take(&mut body.blocks[4].statements)
        .try_into()
        .expect("the copy of the counter and the read");
    body.blocks[6].statements.extend([index, read]);
    let text = module(&database, &[("total", body)]);
    assert!(text.contains("_ZGV_LLVM_M8v"), "{text}");
    let kept = "call void @llvm.sideeffect()\n  br i1 ";
    assert_eq!(text.matches(kept).count(), 1, "{text}");
}

/// A call behind a test whose argument no pass changes has no mark that would keep LLVM from
/// making it once before the loop, and the loop asks for nothing; one that changes does not
/// become such a call for being set in one place only.
#[test]
fn a_constant_exponential_behind_a_test_leaves_the_loop() {
    let database = Database::default();
    let constant = |set_before: bool| {
        let mut body = sometimes(&database);
        let ty = primitive(&database, Primitive::Float(Float::F64));
        let angle = body.push_local(ty, LocalKind::Temporary, span());
        let half = |value| Rvalue::Use(Operand::Constant(Constant::float(ty, value)));
        if set_before {
            body.blocks[0]
                .statements
                .push(super::assign(angle, half(0.25)));
        }
        body.blocks[2]
            .statements
            .push(super::assign(angle, half(0.5)));
        let TerminatorKind::Call { arguments, .. } = &mut body.blocks[4].terminator.kind else {
            unreachable!("the block calls the exponential");
        };
        *arguments = vec![Argument::Owned(Operand::Copy(angle.into()))];
        body
    };
    let text = module(&database, &[("total", constant(false))]);
    assert!(text.contains("call double @baryon_rt_exp_f64("), "{text}");
    assert!(!text.contains("llvm.sideeffect"), "{text}");
    assert!(!text.contains("!llvm.loop"), "{text}");
    let text = module(&database, &[("total", constant(true))]);
    assert!(
        text.contains("call double @baryon_exp_f64_tested("),
        "{text}"
    );
}

/// The value the first call behind a test in `text` takes.
fn argument(text: &str) -> String {
    let (_, rest) = text
        .split_once("call double @baryon_exp_f64_tested(double ")
        .unwrap();
    rest.split_once(')').unwrap().0.to_owned()
}

/// `body`, whose block 4 calls a function, with a call of the sine there and then of the cosine of
/// the same number, which takes the place of the sine.
fn with_cosine(mut body: Body<'_>) -> Body<'_> {
    let mut second = body.blocks[4].clone();
    let TerminatorKind::Call { callee, .. } = &mut second.terminator.kind else {
        unreachable!("the block calls a function");
    };
    *callee = Callee::Builtin(Builtin::Math(MathFunction::Cos));
    let next = body.push_block(second.terminator);
    let TerminatorKind::Call { callee, target, .. } = &mut body.blocks[4].terminator.kind else {
        unreachable!("the block calls a function");
    };
    *callee = Callee::Builtin(Builtin::Math(MathFunction::Sin));
    *target = next;
    body
}

/// `clang` computes that loop eight at a time, and one at a time where the names of the functions
/// with a mask are taken out for an older one. A sine and a cosine behind one test are
/// one such call.
#[test]
fn clang_vectorizes_a_loop_that_may_skip_its_exponential() {
    let database = Database::default();
    let text = module(&database, &[("total", sometimes(&database))]);
    let shared = "call <8 x double> @baryon_exp_f64x8_tested(";
    let code = optimized("eight-tested", &text);
    assert!(code.contains(shared), "{code}");
    let older = optimized("eight-older", &crate::without_masks(&text));
    assert!(!older.contains(shared), "{older}");

    let both = module(&database, &[("total", with_cosine(sometimes(&database)))]);
    let code = optimized("eight-pairs-tested", &both);
    let calls = code.matches("call <8 x fp128> @baryon_sin_and_cos_f64x8_tested(");
    assert_eq!(calls.count(), 1, "{code}");
    let older = optimized("eight-pairs-older", &crate::without_masks(&both));
    assert!(!older.contains("call <8 x fp128>"), "{older}");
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
        (Float::F64, MathFunction::Sinh),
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

/// The LLVM text `clang` makes of `text` with the options the driver gives it, in the scratch
/// directory `name`.
fn optimized(name: &str, text: &str) -> String {
    let directory = super::scratch(name);
    std::fs::write(directory.join("module.ll"), text).unwrap();
    let output = Command::new("clang")
        .current_dir(&directory)
        .args(["-O2", "-mllvm", "-force-ordered-reductions=true"])
        .args(["-mllvm", "-hints-allow-reordering=false"])
        .args(["-Wno-override-module", "-S", "-emit-llvm", "module.ll"])
        .args(["-o", "-"])
        .output()
        .unwrap();
    let problems = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{problems}");
    String::from_utf8(output.stdout).unwrap()
}

/// `clang` computes the loop eight at a time, and still adds the results one by one in order.
#[test]
fn clang_vectorizes_the_marked_loops() {
    let database = Database::default();
    let functions = [MathFunction::Exp, MathFunction::Sin, MathFunction::Cos];
    for function in functions {
        let body = total(&database, Float::F64, &[function]);
        let text = module(&database, &[("total", body)]);
        let code = optimized(&format!("eight-{}", function.name()), &text);
        let total = code.split("\n}").next().unwrap();
        assert!(total.contains("call <8 x double> @baryon_"), "{code}");
        assert!(total.contains("@llvm.vector.reduce.fadd.v8f64("), "{code}");
        assert!(!total.contains("reassoc"), "{code}");
    }
}
