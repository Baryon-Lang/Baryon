//! Tests of the [`Transpose`](crate::Projection::Transpose) and
//! [`Reshape`](crate::Projection::Reshape) views (decision 0074): their text form, the rule
//! that they are only borrowed, as a slice is, the [`ReshapeSize`](crate::Check::ReshapeSize)
//! check, and the [`Reshaped`](crate::Rvalue::Reshaped) value that moves an array into a new shape.

use super::{Database, assign, end, primitive, span};
use crate::{
    BinaryOperator, BlockId, Body, Check, Constant, Elementwise, Invalid, Local, LocalKind,
    Operand, Place, Projection, Rvalue, Statement, StatementKind, TerminatorKind,
};
use types::{Float, Integer, Mode, Primitive, Type, TypeKind};

/// A body of `None` with one `InOut[Array[f64, 2]]` parameter `grid` (local 1) and two `i64`
/// locals, 2 and 3, for lengths.
fn grid(database: &Database) -> Body<'_> {
    let none = Type::new(database, TypeKind::None);
    let f64 = primitive(database, Primitive::Float(Float::F64));
    let i64 = primitive(database, Primitive::Integer(Integer::I64));
    let matrix = Type::new(
        database,
        TypeKind::Array {
            element: f64,
            rank: 2,
        },
    );
    let mut body = Body::new(none, span());
    body.push_local(
        matrix,
        LocalKind::Parameter {
            name: "grid".into(),
            mode: Mode::InOut,
        },
        span(),
    );
    for _ in 0..2 {
        body.push_local(i64, LocalKind::Temporary, span());
    }
    body
}

/// `grid.T` and `grid.reshape(n, m)` are views: each may be the destination and a leaf of a
/// whole-array expression, and the text form writes them as the program does.
#[test]
fn transposes_and_reshapes_are_views() {
    let database = Database::default();
    let mut body = grid(&database);
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let transpose = Place::from(Local::new(1)).project(Projection::Transpose(vec![1, 0]));
    let reshape =
        Place::from(Local::new(1)).project(Projection::Reshape(vec![Local::new(2), Local::new(3)]));
    assert!(transpose.is_view());
    assert!(reshape.is_view());
    let entry = body.push_block(end(TerminatorKind::Return));
    body.blocks[entry.index()].statements = vec![assign(
        transpose.clone(),
        Rvalue::Elementwise(Box::new(Elementwise::Binary(
            BinaryOperator::Add,
            Box::new(Elementwise::Leaf(Operand::Copy(reshape))),
            Box::new(Elementwise::Leaf(Operand::Constant(Constant::float(
                f64, 1.0,
            )))),
        ))),
    )];

    assert_eq!(body.validate(&database), Vec::new());
    let text = body.display(&database).to_string();
    assert!(text.contains("_1.T = elementwise Add(copy _1.reshape(_2, _3), 1.0_f64);"));
}

/// A transpose that turns every dimension round is written `.T`, whatever the rank, and any
/// other order with its dimensions, so the text form tells them apart.
#[test]
fn a_transpose_is_written_with_its_order() {
    let database = Database::default();
    let text = |order: Vec<u32>| {
        let mut body = grid(&database);
        let entry = body.push_block(end(TerminatorKind::Return));
        let transpose = Place::from(Local::new(1)).project(Projection::Transpose(order));
        body.blocks[entry.index()].statements =
            vec![assign(Local::new(2), Rvalue::Length(transpose, 0))];
        body.display(&database).to_string()
    };
    assert!(text(vec![1, 0]).contains("_1.T"));
    assert!(text(vec![2, 1, 0]).contains("_1.T"));
    assert!(text(vec![1, 2, 0]).contains("_1.transpose(1, 2, 0)"));
}

/// Copying a transpose whole, or naming a length local that does not exist, is reported.
#[test]
fn a_transpose_is_never_a_whole_value() {
    let database = Database::default();
    let mut body = grid(&database);
    let matrix = body.locals[1].ty;
    let copy = body.push_local(matrix, LocalKind::Temporary, span());
    let missing = Local::new(9);
    let entry = body.push_block(end(TerminatorKind::Return));
    body.blocks[entry.index()].statements = vec![
        Statement {
            kind: StatementKind::Assign(
                copy.into(),
                Rvalue::Use(Operand::Copy(
                    Place::from(Local::new(1)).project(Projection::Transpose(vec![1, 0])),
                )),
            ),
            span: span(),
        },
        assign(
            Place::from(Local::new(1)).project(Projection::Reshape(vec![missing])),
            Rvalue::Elementwise(Box::new(Elementwise::Leaf(Operand::Copy(Place::from(
                Local::new(1),
            ))))),
        ),
    ];
    assert_eq!(
        body.validate(&database),
        [
            Invalid::UnknownLocal(entry, missing),
            Invalid::WholeView(entry)
        ]
    );
}

/// The size check reports the array's size and the shape's number of elements.
#[test]
fn the_reshape_check_reports_both_sizes() {
    let database = Database::default();
    let mut body = grid(&database);
    let bool = primitive(&database, Primitive::Bool);
    let same = body.push_local(bool, LocalKind::Temporary, span());
    let check = Check::ReshapeSize {
        size: Operand::Copy(Local::new(2).into()),
        elements: Operand::Copy(Local::new(3).into()),
    };
    assert_eq!(check.operands().len(), 2);
    body.push_block(end(TerminatorKind::Assert {
        condition: Operand::Copy(same.into()),
        check,
        target: BlockId::new(1),
    }));
    body.push_block(end(TerminatorKind::Return));

    assert_eq!(body.validate(&database), Vec::new());
    let text = body.display(&database).to_string();
    assert!(text.contains("assert(copy _4, same size: copy _3 == copy _2) -> bb1;"));
}

/// A reshaped array is a value: its text form names the array it moves, and moving one that is
/// lent is reported, as any other move of it is.
#[test]
fn a_reshaped_array_moves_the_one_it_is_made_from() {
    let database = Database::default();
    let mut body = grid(&database);
    let matrix = body.locals[1].ty;
    let kept = body.push_local(matrix, LocalKind::Temporary, span());
    let entry = body.push_block(end(TerminatorKind::Return));
    body.blocks[entry.index()].statements = vec![assign(
        Place::from(kept),
        Rvalue::Reshaped(
            matrix,
            vec![
                Operand::Move(Local::new(1).into()),
                Operand::Copy(Local::new(2).into()),
                Operand::Copy(Local::new(3).into()),
            ],
        ),
    )];

    assert_eq!(body.validate(&database), Vec::new());
    let text = body.display(&database).to_string();
    assert!(
        text.contains("_4 = reshaped Array[f64, 2](move _1, copy _2, copy _3);"),
        "{text}"
    );
    body.lent.insert(Local::new(1));
    assert_eq!(
        body.validate(&database),
        [Invalid::TakenWhileLent(entry, Local::new(1))]
    );
}
