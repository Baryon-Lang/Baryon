//! Statements that store a view of an array from other elements of it (roadmap 2.23): which ones
//! are written in place, which through a new array, and which choose when the program runs.

use super::*;
use mir::{Projection, SliceIndex};

/// The body of `a[i, :] = read * 2.0` once expanded, where `read` gives the leaf's place from
/// `a` and from the dimensions of `a[k, :]`.
fn stored(database: &Database, read: impl FnOnce(Place, Vec<SliceIndex>) -> Place) -> String {
    let int = Type::new(
        database,
        TypeKind::Primitive(Primitive::Integer(Integer::I64)),
    );
    let f64 = Type::new(database, TypeKind::Primitive(Primitive::Float(Float::F64)));
    let grid = Type::new(
        database,
        TypeKind::Array {
            element: f64,
            rank: 2,
        },
    );
    let mut body = Body::new(int, span());
    let mut parameter = |name: &str, ty, mode| {
        let name = name.into();
        body.push_local(ty, LocalKind::Parameter { name, mode }, span())
    };
    let a = parameter("a", grid, Mode::InOut);
    let [i, k, start, length, step] =
        ["i", "k", "start", "length", "step"].map(|name| parameter(name, int, Mode::Borrow));
    let row = |index| {
        let columns = SliceIndex::Range {
            start,
            length,
            step,
        };
        vec![SliceIndex::Index(index), columns]
    };
    let entry = body.push_block(Terminator {
        kind: TerminatorKind::Return,
        span: span(),
    });
    let two = Operand::Constant(Constant::float(f64, 2.0));
    let value = Elementwise::Binary(
        BinaryOperator::Multiply,
        Box::new(leaf(Operand::Copy(read(a.into(), row(k))))),
        Box::new(leaf(two)),
    );
    body.blocks[entry.index()].statements = vec![Statement {
        kind: StatementKind::Assign(
            Place::from(a).project(Projection::Slice(row(i))),
            Rvalue::Elementwise(Box::new(value)),
        ),
        span: span(),
    }];
    expanded(database, body)
}

/// Row `k` is compared with row `i`. The result goes to a new array only on the way where they
/// could share elements in another order.
#[test]
fn a_row_stored_from_another_row_compares_them() {
    let database = Database::default();
    let text = stored(&database, |a, row| a.project(Projection::Slice(row)));
    assert!(text.contains("Equal(copy _3, copy _2)"), "{text}");
    assert!(text.contains("NotEqual(copy _3, copy _2)"), "{text}");
    assert_eq!(text.matches("new Array[").count(), 1, "{text}");
}

/// Column `k` crosses row `i`, so the result always goes to a new array.
#[test]
fn a_row_stored_from_a_column_is_built_first() {
    let database = Database::default();
    let text = stored(&database, |a, mut column| {
        column.reverse();
        a.project(Projection::Slice(column))
    });
    assert!(!text.contains("NotEqual("), "{text}");
    assert_eq!(text.matches("new Array[").count(), 1, "{text}");
}
