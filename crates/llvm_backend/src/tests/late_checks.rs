//! Conversions in loops: which loops report a lost value after themselves instead of leaving
//! from the middle (roadmap 2.14).

use super::{Database, assign, end, module, parameter, primitive, span};
use mir::{
    BinaryOperator, BlockId, Body, Check, Constant, Local, LocalKind, Operand, Rvalue,
    StatementKind, TerminatorKind,
};
use types::{Float, Integer, Mode, Primitive, Type, TypeKind};

/// The loop's block that converts, and that adds 1 to the counter.
const STEP: usize = 2;

/// `def last(n: i64) -> i32`: `i32(f64(i))` for each `i` below `n`, converted `times` times.
fn last(database: &Database, times: usize) -> Body<'_> {
    let i64 = primitive(database, Primitive::Integer(Integer::I64));
    let i32 = primitive(database, Primitive::Integer(Integer::I32));
    let f64 = primitive(database, Primitive::Float(Float::F64));
    let mut body = Body::new(i32, span());
    let n = body.push_local(i64, parameter("n", Mode::Borrow), span());
    let counter = body.push_local(i64, LocalKind::Temporary, span());
    let bool = primitive(database, Primitive::Bool);
    let more = body.push_local(bool, LocalKind::Temporary, span());
    let number = body.push_local(f64, LocalKind::Temporary, span());
    let copy = |local: Local| Operand::Copy(local.into());
    let whole = |value| Operand::Constant(Constant::integer(i64, value));

    let header = BlockId::new(1);
    body.push_block(end(TerminatorKind::Goto(header)));
    body.push_block(end(TerminatorKind::Branch {
        condition: copy(more),
        then: BlockId::new(STEP),
        otherwise: BlockId::new(3),
    }));
    body.push_block(end(TerminatorKind::Goto(header)));
    body.push_block(end(TerminatorKind::Return));
    body.blocks[0].statements = vec![
        assign(counter, Rvalue::Use(whole(0))),
        assign(Local::RETURN, Rvalue::Convert(whole(0), i32)),
    ];
    let less = Rvalue::Binary(BinaryOperator::Less, copy(counter), copy(n));
    body.blocks[1].statements = vec![assign(more, less)];
    let mut step = vec![assign(number, Rvalue::Convert(copy(counter), f64))];
    for _ in 0..times {
        step.push(assign(Local::RETURN, Rvalue::Convert(copy(number), i32)));
    }
    let next = Rvalue::Binary(BinaryOperator::Add, copy(counter), whole(1));
    step.push(assign(counter, next));
    body.blocks[STEP].statements = step;
    body
}

/// Whether the loop of `body` notes a lost value and reports it after its last pass.
fn is_late(database: &Database, body: Body<'_>) -> bool {
    let text = module(database, &[("last", body)]);
    let noted = text.contains("store i1 false, ptr ");
    // A value that did not fit goes on, so it must be frozen to be a number at all.
    assert_eq!(noted, text.contains("= freeze i32 "), "{text}");
    noted
}

/// A pass that converts once and does nothing else that shows.
#[test]
fn a_counted_loop_reports_after_its_last_pass() {
    let database = Database::default();
    assert!(is_late(&database, last(&database, 1)));
}

/// With two conversions, a second loop, which checks at once, finds the one to report. It starts
/// from the counter's first value, which a pass overwrote.
#[test]
fn a_loop_of_two_conversions_runs_again_to_report() {
    let database = Database::default();
    let text = module(&database, &[("last", last(&database, 2))]);
    assert_eq!(text.matches("= freeze i32 ").count(), 2, "{text}");
    assert_eq!(text.matches("= fptosi double ").count(), 4, "{text}");
    let saved = text.matches("store i1 false, ptr ").count();
    assert_eq!(saved, 1, "both conversions share one note: {text}");
}

/// `i8(i32(number))`, the first of which only a copy reads: the loop converts to the `i8` itself,
/// and the loop that runs again keeps both, to name the one that failed.
#[test]
fn a_float_converted_twice_is_converted_once() {
    let database = Database::default();
    let i8 = primitive(&database, Primitive::Integer(Integer::I8));
    let i32 = primitive(&database, Primitive::Integer(Integer::I32));
    let copy = |local: Local| Operand::Copy(local.into());
    for read_again in [false, true] {
        let mut body = last(&database, 1);
        let wide = body.push_local(i32, LocalKind::Temporary, span());
        let copied = body.push_local(i32, LocalKind::Temporary, span());
        let narrow = body.push_local(i8, LocalKind::Temporary, span());
        let number = copy(Local::new(4));
        let within = &mut body.blocks[STEP].statements;
        within[1] = assign(wide, Rvalue::Convert(number, i32));
        within.insert(2, assign(copied, Rvalue::Use(copy(wide))));
        within.insert(3, assign(narrow, Rvalue::Convert(copy(copied), i8)));
        if read_again {
            within.insert(4, assign(Local::RETURN, Rvalue::Use(copy(copied))));
        }
        let text = module(&database, &[("last", body)]);
        let kept = text.matches("= fptosi double ").count();
        let joined = text.matches(" to i8").count() - text.matches("= trunc i32 ").count();
        let expected = if read_again { (2, 0) } else { (2, 1) };
        assert_eq!((kept, joined), expected, "{text}");
    }
}

/// `i + 1`, whose overflow check a copy of the loop no longer makes, is as good an index as `i`.
#[test]
fn a_loop_that_adds_with_an_overflow_flag_reports_after_its_last_pass() {
    let database = Database::default();
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let bool = primitive(&database, Primitive::Bool);
    let pair = Type::new(&database, TypeKind::Tuple(vec![i64, bool]));
    let mut body = last(&database, 1);
    let next = body.push_local(pair, LocalKind::Temporary, span());
    let one = Operand::Constant(Constant::integer(i64, 1));
    let add = Rvalue::CheckedBinary(
        BinaryOperator::Add,
        Operand::Copy(Local::new(2).into()),
        one,
    );
    let within = &mut body.blocks[STEP].statements;
    within.insert(0, assign(next, add));
    assert!(is_late(&database, body));
}

/// Three passes convert too little to be worth a second loop, unless each converts several times.
#[test]
fn a_loop_of_few_conversions_reports_at_once() {
    let database = Database::default();
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    for (passes, times, late) in [(3, 1, false), (7, 1, false), (8, 1, true), (3, 3, true)] {
        let mut body = last(&database, times);
        let stop = body.push_local(i64, LocalKind::Temporary, span());
        let passes = Operand::Constant(Constant::integer(i64, passes));
        let set = assign(stop, Rvalue::Use(passes));
        body.blocks[0].statements.push(set);
        let StatementKind::Assign(_, Rvalue::Binary(_, _, right)) =
            &mut body.blocks[1].statements[0].kind
        else {
            panic!("the header compares the counter");
        };
        *right = Operand::Copy(stop.into());
        assert_eq!(is_late(&database, body), late);
    }
}

/// Another check in the loop could stop the program first, for another reason.
#[test]
fn a_loop_with_another_check_reports_at_once() {
    let database = Database::default();
    let mut body = last(&database, 1);
    body.blocks[STEP].terminator = end(TerminatorKind::Assert {
        condition: Operand::Copy(Local::new(3).into()),
        check: Check::NonZeroDivisor,
        target: BlockId::new(1),
    });
    assert!(!is_late(&database, body));
}

/// A loop that changes its own stop might never end once a value is lost.
#[test]
fn a_loop_that_moves_its_stop_reports_at_once() {
    let database = Database::default();
    let mut body = last(&database, 1);
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let stop = Rvalue::Convert(Operand::Copy(Local::RETURN.into()), i64);
    let within = &mut body.blocks[STEP].statements;
    within.insert(2, assign(Local::new(1), stop));
    assert!(!is_late(&database, body));
}

/// The end of a loop that divides by the converted number would be undefined, not a panic.
#[test]
fn a_loop_that_divides_by_the_result_reports_at_once() {
    let database = Database::default();
    let mut body = last(&database, 1);
    let copy = |local: Local| Operand::Copy(local.into());
    let divide = Rvalue::Binary(
        BinaryOperator::Remainder,
        copy(Local::RETURN),
        copy(Local::RETURN),
    );
    let within = &mut body.blocks[STEP].statements;
    within.insert(2, assign(Local::RETURN, divide));
    assert!(!is_late(&database, body));
}

/// A branch on the converted number could go, after a lost one, where the program never would. One
/// on the number before its conversion goes where it would have gone.
#[test]
fn a_loop_that_branches_on_the_result_reports_at_once() {
    let database = Database::default();
    for tested in [Local::RETURN, Local::new(4)] {
        let mut body = last(&database, 1);
        let bool = primitive(&database, Primitive::Bool);
        let positive = body.push_local(bool, LocalKind::Temporary, span());
        let ty = body.locals[tested.index()].ty;
        let limit = match tested {
            Local::RETURN => Constant::integer(ty, 0),
            _ => Constant::float(ty, 0.0),
        };
        let test = Rvalue::Binary(
            BinaryOperator::Less,
            Operand::Constant(limit),
            Operand::Copy(tested.into()),
        );
        let latch = BlockId::new(5);
        let counts = body.blocks[STEP].statements.pop().unwrap();
        body.blocks[STEP].statements.push(assign(positive, test));
        body.blocks[STEP].terminator = end(TerminatorKind::Branch {
            condition: Operand::Copy(positive.into()),
            then: BlockId::new(4),
            otherwise: latch,
        });
        body.push_block(end(TerminatorKind::Goto(latch)));
        body.push_block(end(TerminatorKind::Goto(BlockId::new(1))));
        body.blocks[latch.index()].statements = vec![counts];
        assert_eq!(is_late(&database, body), tested != Local::RETURN);
    }
}
