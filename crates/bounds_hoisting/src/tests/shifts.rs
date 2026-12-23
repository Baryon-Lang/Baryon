//! Indices that add or take away a value the loop does not change, `a[i + k]` (roadmap 2.15), or
//! multiply by one, `a[i * k]` (roadmap 2.17): what the block before the loop compares, and which
//! sums are left as they were.

use super::*;

/// The body of `for i in range(0, n): a[index]`, where the loop computes `index` from the
/// counter through `steps`, one operation after another: each takes the operation, whether the
/// value so far is its left operand, and its other operand.
fn indexed<'db>(
    database: &'db Database,
    steps: &[(BinaryOperator, bool, Operand<'db>)],
) -> Body<'db> {
    let mut builder = Builder::new(database);
    let mut computed = Vec::new();
    let mut index = counter();
    for (operator, on_the_left, other) in steps {
        let next = builder.temporary(builder.int);
        let (left, right) = if *on_the_left {
            (copy(index), other.clone())
        } else {
            (other.clone(), copy(index))
        };
        computed.push(assign(next, Rvalue::Binary(*operator, left, right)));
        index = next;
    }
    let length = builder.temporary(builder.int);
    computed.push(assign(length, Rvalue::Length(Place::from(a()), 0)));
    let (check, terminator) = builder.check(index, copy(length), 3);
    computed.extend(check);
    let mut body = builder.finish(vec![(computed, terminator)]);
    hoist(
        database,
        &mut body,
        &|_| types::Declared::Struct(Vec::new()),
    );
    assert!(body.validate(database).is_empty());
    body
}

/// `a[i + k]`: the block before the loop compares the counter's ends with `-k` and `len(a) - k`,
/// and `k` with the largest shift, so that neither difference can overflow.
#[test]
fn hoists_the_counter_plus_an_unchanging_value() {
    let database = Database::default();
    for on_the_left in [true, false] {
        let body = indexed(&database, &[(BinaryOperator::Add, on_the_left, copy(k()))]);
        assert_eq!(asserts(&body), 1);
        assert_eq!(body.blocks.len(), 5 + 3 + 1);
        let text = body.display(&database).to_string();
        assert!(text.contains("Subtract(0_i64, copy _2)"), "{text}");
        assert!(text.contains("LessEqual(copy _1, copy "), "{text}");
        let largest = 1_i64 << 59;
        for bound in [
            format!("GreaterEqual(copy _2, -{largest}_i64)"),
            format!("LessEqual(copy _2, {largest}_i64)"),
        ] {
            assert!(text.contains(&bound), "{text}");
        }
    }
}

/// `a[i - k + 1]`: a value taken away is added to both ends.
#[test]
fn hoists_the_counter_minus_an_unchanging_value() {
    let database = Database::default();
    let one = Operand::Constant(Constant::integer(
        Type::new(
            &database,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        ),
        1,
    ));
    let steps = [
        (BinaryOperator::Subtract, true, copy(k())),
        (BinaryOperator::Add, true, one),
    ];
    let text = indexed(&database, &steps).display(&database).to_string();
    assert!(text.contains("Add(-1_i64, copy _2)"), "{text}");
}

/// `a[i * k]`: the block before the loop computes the index on the first pass and on the last,
/// and keeps the counter and `k` small enough for the product to stay inside `i64`.
#[test]
fn hoists_the_counter_times_an_unchanging_value() {
    let database = Database::default();
    let body = indexed(&database, &[(BinaryOperator::Multiply, true, copy(k()))]);
    assert_eq!(asserts(&body), 1);
    let text = body.display(&database).to_string();
    let (counter, step) = (1_i64 << 34, 1_i64 << 25);
    for part in [
        "Subtract(copy _1, 1_i64)".to_owned(),
        "Multiply(copy _4, copy _2)".to_owned(),
        format!("GreaterEqual(copy _4, -{counter}_i64)"),
        format!(", {counter}_i64)"),
        format!("GreaterEqual(copy _2, -{step}_i64)"),
        format!("LessEqual(copy _2, {step}_i64)"),
    ] {
        assert!(text.contains(&part), "{part}: {text}");
    }
}

/// Which sums and products are hoisted: a loop left as it was keeps its 5 blocks. `a[k - i]`
/// falls as the counter rises and `a[i + i]` rises by 2, one step a pass each. Left alone: a
/// fifth term, past which the sums before the loop could overflow; the counter's square, whose
/// step changes; a product of three values; and a product with 0, which would lose the overflow
/// check of what it multiplies.
#[test]
fn hoists_sums_of_few_terms_with_a_fixed_step() {
    let database = Database::default();
    let int = Type::new(
        &database,
        TypeKind::Primitive(Primitive::Integer(Integer::I64)),
    );
    let add = |local| (BinaryOperator::Add, true, copy(local));
    let times = |local| (BinaryOperator::Multiply, true, copy(local));
    let zero = Operand::Constant(Constant::integer(int, 0));
    let cases = [
        (vec![(BinaryOperator::Subtract, false, copy(k()))], true),
        (vec![add(counter())], true),
        (vec![add(k()), times(n()), add(k())], true),
        (vec![add(k()), add(n()), add(k())], true),
        (vec![add(k()), add(n()), add(k()), add(n())], false),
        (vec![times(counter())], false),
        (vec![times(k()), times(n())], false),
        (vec![(BinaryOperator::Multiply, true, zero)], false),
    ];
    for (case, (steps, hoisted)) in cases.into_iter().enumerate() {
        let body = indexed(&database, &steps);
        let blocks = if hoisted { 5 + 3 + 1 } else { 5 };
        assert_eq!(body.blocks.len(), blocks, "case {case}");
    }
}
