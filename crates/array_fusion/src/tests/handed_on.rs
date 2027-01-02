//! Tests of arrays handed on instead of copied, and of parts of tuples freed after their last
//! read (roadmap 3.13.48).

use super::{Builder, Database, drop, local, statement};
use mir::{
    Argument, BlockId, Builtin, Callee, Elementwise, LocalKind, Operand, Place, Projection, Rvalue,
    Statement, StatementKind, TerminatorKind, UnaryOperator,
};
use types::{Integer, Primitive, Type, TypeKind};

/// `into = elementwise copy from`, as lowering writes the copy of an array.
fn copy(into: usize, from: Place) -> Statement<'static> {
    statement(StatementKind::Assign(
        local(into).into(),
        Rvalue::Elementwise(Box::new(Elementwise::Leaf(Operand::Copy(from)))),
    ))
}

/// Column `position` of the frame in local 7.
fn column(position: u32) -> Place {
    Place::from(local(7)).project(Projection::Field(position))
}

/// A body of arrays of whole numbers, which fusion leaves alone, with a frame of two columns as
/// local 7.
fn body(database: &Database) -> Builder<'_> {
    let mut builder = Builder::new(database, Primitive::Integer(Integer::I64));
    let array = builder.body.locals[1].ty;
    let frame = Type::new(database, TypeKind::Tuple(vec![array, array]));
    let kind = LocalKind::Variable { name: "df".into() };
    builder.body.push_local(frame, kind, super::span());
    builder
}

/// A column that is dropped with its frame after the copy moves.
#[test]
fn a_copy_of_what_is_not_read_again_is_a_move() {
    let database = Database::default();
    let text = body(&database)
        .block(vec![copy(5, column(1)), drop(7)], false)
        .fused();
    assert!(text.contains("_5 = move _7.1;"), "{text}");
}

/// Read again in a later block, in the next pass of a loop or by another name, and in an array that
/// the caller keeps, the copy stays.
#[test]
fn a_copy_of_what_is_read_again_stays() {
    let database = Database::default();
    let later = body(&database)
        .block(vec![copy(5, column(1))], true)
        .block(vec![copy(6, column(1)), drop(7)], false)
        .fused();
    assert!(later.contains("_5 = elementwise copy _7.1;"), "{later}");
    assert!(later.contains("_6 = move _7.1;"), "{later}");

    let mut again = body(&database).block(vec![copy(5, column(1))], true);
    again.body.blocks[0].terminator.kind = TerminatorKind::Goto(BlockId::new(0));
    let again = again.fused();
    assert!(again.contains("_5 = elementwise copy _7.1;"), "{again}");

    let mut lent = body(&database).block(vec![copy(5, column(1))], false);
    lent.body.lent.insert(local(7));
    let lent = lent.fused();
    assert!(lent.contains("_5 = elementwise copy _7.1;"), "{lent}");

    // What is never dropped belongs to another place.
    let handle = body(&database)
        .block(vec![copy(5, column(1))], false)
        .fused();
    assert!(handle.contains("_5 = elementwise copy _7.1;"), "{handle}");

    let borrowed = body(&database)
        .block(vec![copy(5, local(1).into())], false)
        .fused();
    assert!(borrowed.contains("_5 = elementwise copy _1;"), "{borrowed}");
}

/// A frame that a statement replaces before it is read is not read again, and the other column
/// does not count.
#[test]
fn a_new_value_ends_the_old_one() {
    let database = Database::default();
    let whole = vec![
        Operand::Move(local(5).into()),
        Operand::Move(local(6).into()),
    ];
    let mut builder = body(&database);
    let frame = builder.body.locals[7].ty;
    let replaced = statement(StatementKind::Assign(
        local(7).into(),
        Rvalue::Aggregate(frame, whole),
    ));
    builder = builder.block(
        vec![
            copy(5, column(0)),
            copy(6, column(1)),
            drop(7),
            replaced,
            copy(3, column(0)),
            copy(4, column(0)),
        ],
        false,
    );
    let text = builder.fused();
    for line in [
        "_5 = move _7.0;",
        "_6 = move _7.1;",
        "_3 = elementwise copy _7.0;",
        "_4 = move _7.0;",
    ] {
        assert!(text.contains(line), "{line} in {text}");
    }
}

/// A call that borrows a column for the last time is followed by its drop, in the block it goes to;
/// one whose result may lie in the column is not.
#[test]
fn a_column_is_freed_after_its_last_read() {
    let database = Database::default();
    let text = |result: Option<Type<'_>>| {
        let mut builder = body(&database)
            .block(vec![], true)
            .block(vec![copy(3, local(1).into()), drop(7)], false);
        if let Some(result) = result {
            builder.body.locals[5].ty = result;
        }
        builder.body.blocks[0].terminator.kind = TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Copy),
            arguments: vec![Argument::Borrow(column(0)), Argument::Borrow(column(1))],
            destination: local(5).into(),
            target: BlockId::new(1),
            error: None,
        };
        let database = builder.database;
        super::fuse(database, &mut builder.body);
        builder.body.display(database).to_string()
    };
    let array = text(None);
    assert!(
        array.contains("bb1: {\n        drop(_7.0);\n        drop(_7.1);\n"),
        "{array}"
    );
    let lent = text(Some(Type::new(&database, TypeKind::Str)));
    assert!(!lent.contains("drop(_7."), "{lent}");
}

/// Nothing comes between a whole-array expression and the call that takes its sum or its largest
/// element, which array expansion finds by their standing next to each other: the column is freed
/// after the call, and a plain copy stays a copy, which is never stored.
#[test]
fn an_expression_stays_next_to_the_call_that_reads_it() {
    let database = Database::default();
    let text = |call: Builtin, negated: bool| {
        let leaf = Elementwise::Leaf(Operand::Copy(column(0)));
        let tree = if negated {
            Elementwise::Unary(UnaryOperator::Negate, Box::new(leaf))
        } else {
            leaf
        };
        let stored = StatementKind::Assign(local(5).into(), Rvalue::Elementwise(Box::new(tree)));
        let mut builder = body(&database)
            .block(vec![statement(stored)], true)
            .block(vec![drop(5), copy(3, local(1).into()), drop(7)], false);
        builder.body.blocks[0].terminator.kind = TerminatorKind::Call {
            callee: Callee::Builtin(call),
            arguments: vec![Argument::Borrow(local(5).into())],
            destination: local(6).into(),
            target: BlockId::new(1),
            error: None,
        };
        builder.fused()
    };
    let sum = text(Builtin::Sum, true);
    assert!(
        sum.contains("elementwise Negate(copy _7.0);\n        _6 = "),
        "{sum}"
    );
    assert!(sum.contains("bb1: {\n        drop(_7.0);\n"), "{sum}");
    let largest = text(Builtin::Max, false);
    assert!(
        largest.contains("_5 = elementwise copy _7.0;\n        _6 = "),
        "{largest}"
    );
}
