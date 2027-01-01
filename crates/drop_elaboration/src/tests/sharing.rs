//! Tests of shared ways out: what is joined, and what must not be.

use super::*;
use crate::share_exits;

/// A call that returns `i64` into a new local, or raises one of `errors`, and goes on in the
/// next block; its error goes to the block after that.
struct Fallible<'db> {
    /// The local the error arrives in.
    error: mir::Local,
    /// The call.
    call: TerminatorKind<'db>,
}

/// A fallible call that goes to block `target`, with its error edge to the block after it.
fn fallible<'db>(
    database: &'db Database,
    body: &mut Body<'db>,
    error: Type<'db>,
    target: usize,
) -> Fallible<'db> {
    let types = Types::new(database);
    let (file, name) = named(database, "read");
    let ty = Type::new(
        database,
        TypeKind::Fallible {
            value: types.none,
            errors: vec![error],
        },
    );
    let value = body.push_local(types.i64, LocalKind::Temporary, span());
    let error = body.push_local(ty, LocalKind::Temporary, span());
    let call = TerminatorKind::Call {
        callee: Callee::Function {
            item: Item::new(database, Package::new(database, Vec::new()), file, name),
            type_arguments: Vec::new(),
        },
        arguments: Vec::new(),
        destination: value.into(),
        target: BlockId::new(target),
        error: Some(mir::ErrorEdge {
            error,
            target: BlockId::new(target + 1),
        }),
    };
    Fallible { error, call }
}

/// `raise move error.0`, the one error the call's local can hold.
fn raise<'db>(error: mir::Local) -> TerminatorKind<'db> {
    TerminatorKind::Raise(Operand::Move(
        Place::from(error).project(Projection::Error(0)),
    ))
}

/// The body after both steps of the pass, checked, as text.
fn shared<'db>(
    database: &'db Database,
    mut body: Body<'db>,
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
    destructor: &dyn Fn(&Nominal<'db>) -> bool,
) -> String {
    elaborate(database, &mut body, declared, destructor);
    share_exits(database, &mut body, declared, destructor);
    assert_eq!(body.validate(database), Vec::new());
    body.display(database).to_string()
}

/// Two calls that can fail, with one more value to drop once the first has succeeded: the
/// second call's exit drops it and goes on as the first's, and both raise from one local.
#[test]
fn exits_share_the_drops_they_end_with() {
    let database = Database::default();
    let types = Types::new(&database);
    let text = Type::new(&database, TypeKind::Str);
    let mut body = Body::new(types.none, span());
    let a = body.push_local(types.array, parameter("a", Mode::Owned), span());
    let b = body.push_local(types.array, parameter("b", Mode::Owned), span());
    let first = fallible(&database, &mut body, text, 1);
    let second = fallible(&database, &mut body, text, 3);
    let c = body.push_local(types.array, LocalKind::Temporary, span());
    body.push_block(end(first.call));
    let between = body.push_block(end(second.call));
    let first_exit = body.push_block(end(raise(first.error)));
    let done = body.push_block(end(TerminatorKind::Return));
    let second_exit = body.push_block(end(raise(second.error)));
    body.blocks[between.index()].statements = vec![move_into(c, b)];
    body.blocks[first_exit.index()].statements = vec![drop(b), drop(a)];
    body.blocks[done.index()].statements = vec![drop(c), drop(a)];
    body.blocks[second_exit.index()].statements = vec![drop(c), drop(a)];

    let text = shared(&database, body, &no_structs, &|_| false);
    assert_eq!(
        text,
        "\
fn(_1: Owned[Array[f64, 1]], _2: Owned[Array[f64, 1]]) -> None {
    let _0: None; // return
    let _1: Array[f64, 1]; // parameter a
    let _2: Array[f64, 1]; // parameter b
    let _3: i64;
    let _4: Raises[None, str];
    let _5: i64;
    let _6: Raises[None, str];
    let _7: Array[f64, 1];
    let _8: str;

    bb0: {
        _3 = call read() -> [return: bb1, error _4: bb2];
    }

    bb1: {
        _7 = move _2;
        _5 = call read() -> [return: bb3, error _6: bb4];
    }

    bb2: {
        _8 = move _4.error[0];
        drop(_2);
        goto -> bb5;
    }

    bb3: {
        drop(_7);
        drop(_1);
        return;
    }

    bb4: {
        _8 = move _6.error[0];
        drop(_7);
        goto -> bb5;
    }

    bb5: {
        drop(_1);
        raise move _8;
    }
}
"
    );
}

/// A loop on a device goes to its error edge as a call does: when the block there is joined with
/// another, both of the loop's ways out are sent to the one that stays.
#[test]
fn the_error_edge_of_a_device_loop_is_redirected() {
    let database = Database::default();
    let types = Types::new(&database);
    let error = Type::new(&database, TypeKind::Str);
    let fails = TypeKind::Fallible {
        value: types.none,
        errors: vec![error],
    };
    let mut body = Body::new(types.none, span());
    let a = body.push_local(types.array, parameter("a", Mode::Owned), span());
    let fails = Type::new(&database, fails);
    let error = body.push_local(fails, LocalKind::Temporary, span());
    let mut iteration = Body::new(types.none, span());
    iteration.push_local(types.i64, parameter("i", Mode::Owned), span());
    iteration.push_block(end(TerminatorKind::Return));
    body.outlined.push(iteration);
    body.push_block(end(TerminatorKind::ParallelFor {
        body: 0,
        count: Operand::Constant(mir::Constant::integer(types.i64, 3)),
        arguments: Vec::new(),
        reductions: Vec::new(),
        accumulations: Vec::new(),
        target: BlockId::new(1),
        device: Some(mir::ErrorEdge {
            error,
            target: BlockId::new(2),
        }),
    }));
    for _ in 0..2 {
        let exit = body.push_block(end(TerminatorKind::Return));
        body.blocks[exit.index()].statements = vec![drop(a)];
    }
    elaborate(&database, &mut body, &no_structs, &|_| false);
    share_exits(&database, &mut body, &no_structs, &|_| false);
    assert_eq!(body.validate(&database), Vec::new());
    let TerminatorKind::ParallelFor { target, device, .. } = &body.blocks[0].terminator.kind else {
        panic!("{}", body.display(&database));
    };
    let edge = device.as_ref().map(|edge| edge.target);
    assert_eq!((*target, edge), (BlockId::new(1), Some(BlockId::new(1))));
}

/// Two exits with the same guarded drop share the test of the flag and all that follows it.
#[test]
fn guarded_drops_are_shared_whole() {
    let database = Database::default();
    let types = Types::new(&database);
    let mut body = Body::new(types.none, span());
    let c = body.push_local(types.bool, parameter("c", Mode::Borrow), span());
    let a = body.push_local(types.array, parameter("a", Mode::Owned), span());
    let b = body.push_local(types.array, LocalKind::Temporary, span());
    let to = |then, otherwise| TerminatorKind::Branch {
        condition: Operand::Copy(c.into()),
        then: BlockId::new(then),
        otherwise: BlockId::new(otherwise),
    };
    body.push_block(end(to(1, 2)));
    let moved = body.push_block(end(TerminatorKind::Goto(BlockId::new(2))));
    body.push_block(end(to(3, 4)));
    let one = body.push_block(end(TerminatorKind::Return));
    let other = body.push_block(end(TerminatorKind::Return));
    body.blocks[moved.index()].statements = vec![move_into(b, a), drop(b)];
    body.blocks[one.index()].statements = vec![drop(a)];
    body.blocks[other.index()].statements = vec![drop(a)];

    let text = shared(&database, body, &no_structs, &|_| false);
    assert_eq!(
        text,
        "\
fn(_1: bool, _2: Owned[Array[f64, 1]]) -> None {
    let _0: None; // return
    let _1: bool; // parameter c
    let _2: Array[f64, 1]; // parameter a
    let _3: Array[f64, 1];
    let _4: bool;

    bb0: {
        _4 = True;
        branch copy _1 -> [true: bb1, false: bb2];
    }

    bb1: {
        _3 = move _2;
        _4 = False;
        drop(_3);
        goto -> bb2;
    }

    bb2: {
        branch copy _1 -> [true: bb3, false: bb3];
    }

    bb3: {
        branch copy _4 -> [true: bb5, false: bb6];
    }

    bb4: {
        goto -> bb3;
    }

    bb5: {
        drop(_2);
        goto -> bb6;
    }

    bb6: {
        _4 = False;
        return;
    }

    bb7: {
        goto -> bb5;
    }

    bb8: {
        goto -> bb6;
    }
}
"
    );
}

/// A drop that runs a `__del__` names its line when the `__del__` panics, so drops from two
/// places stay apart, and two from one place are joined.
#[test]
fn drops_that_can_panic_keep_their_lines() {
    let database = Database::default();
    let types = Types::new(&database);
    let (file, name) = named(&database, "Lock");
    let lock = Type::new(
        &database,
        TypeKind::Struct(Nominal {
            file,
            name,
            arguments: Vec::new(),
        }),
    );
    let exits = |second: Span| {
        let mut body = Body::new(types.none, span());
        let c = body.push_local(types.bool, parameter("c", Mode::Borrow), span());
        let a = body.push_local(lock, parameter("a", Mode::Owned), span());
        body.push_block(end(TerminatorKind::Branch {
            condition: Operand::Copy(c.into()),
            then: BlockId::new(1),
            otherwise: BlockId::new(2),
        }));
        for at in [span(), second] {
            let block = body.push_block(end(TerminatorKind::Return));
            let kind = StatementKind::Drop(a.into());
            body.blocks[block.index()].statements = vec![Statement { kind, span: at }];
        }
        let fields = |_: &Nominal<'_>| Declared::Struct(Vec::new());
        shared(&database, body, &fields, &|_| true)
    };
    let elsewhere = Span::new(FileId::from_index(0), 1, 2);
    assert_eq!(exits(elsewhere).matches("drop(_2)").count(), 2);
    assert_eq!(exits(span()).matches("drop(_2)").count(), 1);
}

/// Exits that free much before a drop that names its line free it in one place, and each then
/// goes to a drop of its own, which keeps its line.
#[test]
fn what_is_dropped_before_a_named_drop_is_shared() {
    let database = Database::default();
    let types = Types::new(&database);
    let (file, name) = named(&database, "Window");
    let window = Type::new(
        &database,
        TypeKind::Struct(Nominal {
            file,
            name,
            arguments: Vec::new(),
        }),
    );
    let exits = |held: usize| {
        let mut body = Body::new(types.none, span());
        let c = body.push_local(types.i64, parameter("c", Mode::Borrow), span());
        let ui = body.push_local(window, parameter("ui", Mode::Owned), span());
        let arrays: Vec<mir::Local> = (0..held)
            .map(|_| body.push_local(types.array, parameter("a", Mode::Owned), span()))
            .collect();
        body.push_block(end(TerminatorKind::Switch {
            value: Operand::Copy(c.into()),
            cases: vec![(0, BlockId::new(1)), (1, BlockId::new(2))],
            otherwise: BlockId::new(3),
        }));
        for line in 1..4 {
            let block = body.push_block(end(TerminatorKind::Return));
            let mut statements: Vec<Statement<'_>> = arrays.iter().map(|&it| drop(it)).collect();
            statements.push(Statement {
                kind: StatementKind::Drop(ui.into()),
                span: Span::new(FileId::from_index(0), line, line + 1),
            });
            body.blocks[block.index()].statements = statements;
        }
        let fields = |_: &Nominal<'_>| Declared::Struct(Vec::new());
        share_exits(&database, &mut body, &fields, &|_| true);
        assert_eq!(body.validate(&database), Vec::new());
        body
    };
    let body = exits(4);
    let text = body.display(&database).to_string();
    assert_eq!(text.matches("drop(_3)").count(), 1, "{text}");
    let drops = body.blocks.iter().flat_map(|block| &block.statements);
    let mut lines: Vec<u32> = drops
        .filter(|it| it.kind == StatementKind::Drop(Place::from(mir::Local::new(2))))
        .map(|it| it.span.start())
        .collect();
    lines.sort_unstable();
    assert_eq!(lines, [1, 2, 3]);
    assert_eq!(
        text.split_once("    bb1").map(|(_, rest)| rest),
        Some(
            "\
: {
        _7 = 0_i64;
        goto -> bb8;
    }

    bb2: {
        _7 = 1_i64;
        goto -> bb8;
    }

    bb3: {
        _7 = 2_i64;
        goto -> bb8;
    }

    bb4: {
        drop(_2);
        return;
    }

    bb5: {
        drop(_2);
        return;
    }

    bb6: {
        drop(_2);
        return;
    }

    bb7: {
        switch copy _7 -> [0: bb4, 1: bb5, otherwise: bb6];
    }

    bb8: {
        drop(_3);
        drop(_4);
        drop(_5);
        drop(_6);
        goto -> bb7;
    }
}
"
        )
    );

    // Three arrays at three exits are six drops too many, which cost less than the switch.
    let text = exits(3).display(&database).to_string();
    assert_eq!(text.matches("drop(_3)").count(), 3, "{text}");
}
