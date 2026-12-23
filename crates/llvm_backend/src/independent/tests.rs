//! What the sums of array indices prove, one pair at a time.

use super::index::Sum;
use mir::BinaryOperator::{Add, FloorDivide, Multiply, Subtract};

/// `left operator right`, which must be known.
fn combined(operator: mir::BinaryOperator, left: &Sum, right: &Sum) -> Sum {
    Sum::combine(operator, left.clone(), right.clone()).unwrap()
}

/// `j` and `j` in two iterations differ, and are the same in one; `j` and `j - 1` the other way
/// round; and `3` and `4` always differ.
#[test]
fn an_index_with_the_counter_differs_between_iterations() {
    let j = Sum::counter();
    let before = combined(Subtract, &j, &Sum::constant(1));
    assert!(j.is_apart(&j) && !j.differs(&j));
    assert!(!j.is_apart(&before) && j.differs(&before));
    let (three, four) = (Sum::constant(3), Sum::constant(4));
    assert!(three.is_apart(&four) && three.differs(&four));
    assert!(!three.is_apart(&three) && !three.differs(&three));
}

/// `3 * j + 1` is one sum however it is written, and `3 * j` with `2 * j` says nothing.
#[test]
fn a_multiple_of_the_counter_is_compared_as_a_whole() {
    let (one, three) = (Sum::constant(1), Sum::constant(3));
    let first = combined(Add, &combined(Multiply, &three, &Sum::counter()), &one);
    let second = combined(Add, &one, &combined(Multiply, &Sum::counter(), &three));
    assert!(first.is_apart(&second) && !first.differs(&second));
    let triple = combined(Multiply, &Sum::counter(), &three);
    let double = combined(Multiply, &Sum::counter(), &Sum::constant(2));
    assert!(!triple.is_apart(&double) && !triple.differs(&double));
    // Nothing is known of an operation other than a sum or a multiple of the counter.
    assert_eq!(Sum::combine(FloorDivide, Sum::counter(), three), None);
}

/// Numbers that 64-bit arithmetic could wrap to one another prove nothing.
#[test]
fn numbers_that_could_wrap_prove_nothing() {
    let far = Sum::constant(1 << 64);
    assert!(!far.is_apart(&Sum::default()) && !far.differs(&Sum::default()));
    let wide = combined(Multiply, &Sum::counter(), &Sum::constant(1 << 40));
    assert!(!wide.is_apart(&wide));
    let huge = Sum::constant(i128::MAX);
    assert_eq!(Sum::combine(Add, huge.clone(), huge), None);
}
