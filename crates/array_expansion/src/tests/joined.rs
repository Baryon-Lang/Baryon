//! Tests of the one loop over arrays in one piece (roadmap 2.76): which expressions ask, when
//! the program runs, whether their arrays lie so.

use super::{Database, body_with, expanded, leaf};
use mir::{BinaryOperator, Elementwise, Operand};
use types::{Float, Mode, Primitive, Shape, Type, TypeKind};

/// The text form of `a + b`, of the types `a`, `b` and `result`, once expanded.
fn sum<'db>(database: &'db Database, a: Type<'db>, b: Type<'db>, result: Type<'db>) -> String {
    let parameters = [("a", a, Mode::Borrow), ("b", b, Mode::Borrow)];
    let body = body_with(result, &parameters, |locals| {
        Elementwise::Binary(
            BinaryOperator::Add,
            Box::new(leaf(Operand::Copy(locals[0].into()))),
            Box::new(leaf(Operand::Copy(locals[1].into()))),
        )
    });
    expanded(database, body)
}

/// Every dimension of both arrays and of the result is asked for its stride, in three
/// dimensions as in two, before the plain nest and not before the broadcasting one.
#[test]
fn arrays_of_the_results_rank_are_asked() {
    let database = Database::default();
    let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
    let array = |rank| Type::new(&database, TypeKind::Array { element: f64, rank });
    for rank in [2, 3] {
        let text = sum(&database, array(rank), array(rank), array(rank));
        assert_eq!(
            text.matches("= stride(").count(),
            3 * rank as usize,
            "{text}"
        );
    }
}

/// One dimension is one loop already, a vector that lines up with a matrix's rows repeats, and
/// the lengths of a `Fixed` are known when compiling: none is asked.
#[test]
fn other_expressions_are_not_asked() {
    let database = Database::default();
    let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
    let array = |rank| Type::new(&database, TypeKind::Array { element: f64, rank });
    let fixed = Type::new(
        &database,
        TypeKind::Fixed {
            element: f64,
            shape: Shape::new(vec![2, 3]).unwrap(),
        },
    );
    for (a, b, result) in [
        (array(1), array(1), array(1)),
        (array(2), array(1), array(2)),
        (array(2), fixed, array(2)),
        (fixed, fixed, fixed),
    ] {
        let text = sum(&database, a, b, result);
        assert!(!text.contains("= stride("), "{text}");
    }
}
