//! Checks in a loop inside the loop, made before the outer one (roadmap 2.22): `a[i * k + j]` for
//! `j` in `range(0, stop)`, and checks behind a test that goes the same way on every pass.

use super::*;

/// The body of
///
/// ```python
/// for i in range(0, n):
///     for j in range(0, stop):
///         a[i * k + j]
/// ```
///
/// after hoisting. The outer loop is blocks 1 to 6, the inner one blocks 3 to 5.
fn nested<'db>(database: &'db Database, stop: Operand<'db>) -> Body<'db> {
    let mut builder = Builder::new(database);
    let [inner, row, index, length] = [(); 4].map(|()| builder.temporary(builder.int));
    let test = builder.temporary(builder.boolean);
    let (check, assert) = builder.check(index, copy(length), 5);
    let mut computed = vec![
        assign(
            row,
            Rvalue::Binary(BinaryOperator::Multiply, copy(counter()), copy(k())),
        ),
        assign(
            index,
            Rvalue::Binary(BinaryOperator::Add, copy(row), copy(inner)),
        ),
        assign(length, Rvalue::Length(Place::from(a()), 0)),
    ];
    computed.extend(check);
    let blocks = vec![
        (
            vec![assign(inner, Rvalue::Use(builder.integer(0)))],
            TerminatorKind::Goto(BlockId::new(3)),
        ),
        (
            vec![assign(
                test,
                Rvalue::Binary(BinaryOperator::Less, copy(inner), stop),
            )],
            TerminatorKind::Branch {
                condition: copy(test),
                then: BlockId::new(4),
                otherwise: BlockId::new(6),
            },
        ),
        (computed, assert),
        (
            vec![assign(
                inner,
                Rvalue::Binary(BinaryOperator::Add, copy(inner), builder.integer(1)),
            )],
            TerminatorKind::Goto(BlockId::new(3)),
        ),
    ];
    hoisted(database, builder.finish(blocks))
}

/// `body` after hoisting, which must be valid.
fn hoisted<'db>(database: &'db Database, mut body: Body<'db>) -> Body<'db> {
    assert_eq!(body.validate(database), Vec::new());
    hoist(
        database,
        &mut body,
        &|_| types::Declared::Struct(Vec::new()),
    );
    assert_eq!(body.validate(database), Vec::new());
    body
}

/// The block before the outer loop compares the index with both counters at their first values and
/// with both at their last, and asks for a `k` that is not negative. The outer loop as it was still
/// has the inner loop in two copies.
#[test]
fn hoists_the_check_of_an_inner_loop_before_the_outer_one() {
    let database = Database::default();
    let body = nested(&database, copy(k()));
    assert_eq!(asserts(&body), 1);
    assert_eq!(body.blocks.len(), 8 + (6 + 1) + (3 + 1));
    let text = body.display(&database).to_string();
    // The last value of `j`, `k - 1`, and of `i`, `n - 1`, and the least `k`.
    for part in [
        "Subtract(copy _2, 1_i64)",
        "Subtract(copy _1, 1_i64)",
        "GreaterEqual(copy _2, 0_i64)",
    ] {
        assert!(text.contains(part), "{part} in {text}");
    }
}

/// The inner loop of a triangle, `for j in range(0, i)`, stops at another number on every pass, so
/// its checks are made before the inner loop only.
#[test]
fn an_inner_loop_that_changes_its_stop_keeps_its_checks() {
    let database = Database::default();
    let body = nested(&database, copy(counter()));
    assert_eq!(asserts(&body), 1);
    assert_eq!(body.blocks.len(), 8 + (3 + 1));
}

/// `if k < 3: a[k]` in a loop: the check is made before the loop, which then runs without it when
/// it passes or `k < 3` does not hold.
#[test]
fn a_check_behind_an_unchanging_test_may_fail_where_it_is_not_made() {
    let database = Database::default();
    let mut builder = Builder::new(&database);
    let length = builder.temporary(builder.int);
    let test = builder.temporary(builder.boolean);
    let less = Rvalue::Binary(BinaryOperator::Less, copy(k()), builder.integer(3));
    let (check, assert) = builder.check(k(), copy(length), 4);
    let mut statements = vec![assign(length, Rvalue::Length(Place::from(a()), 0))];
    statements.extend(check);
    let blocks = vec![
        (
            vec![assign(test, less)],
            TerminatorKind::Branch {
                condition: copy(test),
                then: BlockId::new(3),
                otherwise: BlockId::new(4),
            },
        ),
        (statements, assert),
    ];
    let body = hoisted(&database, builder.finish(blocks));
    assert_eq!(asserts(&body), 1);
    let shown = body.display(&database).to_string();
    assert!(shown.contains("Not(copy "), "{shown}");
    assert!(shown.contains("BitOr(copy "), "{shown}");
}
