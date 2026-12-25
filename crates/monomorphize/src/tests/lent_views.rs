//! `lend_views`: a view passed `InOut` as a copy is passed itself where that is safe.

use super::{Database, named, span};
use crate::{ParameterUse, lend_views, parameter_use};
use database::Package;
use mir::{
    Argument, BlockId, Body, Callee, Constant, Elementwise, Local, LocalKind, Operand, Place,
    Projection, Rvalue, SliceIndex, Statement, StatementKind, Terminator, TerminatorKind,
};
use types::{Float, Integer, Item, Mode, Primitive, Type, TypeKind};

/// An array type of `f64`, of rank 1.
fn array(database: &Database) -> Type<'_> {
    let element = Type::new(database, TypeKind::Primitive(Primitive::Float(Float::F64)));
    Type::new(database, TypeKind::Array { element, rank: 1 })
}

/// A function to call, named `write`.
fn write(database: &Database) -> Item<'_> {
    let (file, name) = named(database, "write");
    Item::new(database, Package::new(database, vec![file]), file, name)
}

/// `statement` at the tests' span.
fn at(kind: StatementKind<'_>) -> Statement<'_> {
    Statement { kind, span: span() }
}

/// `value` read whole, one element at a time.
fn elements<'db>(value: &Place) -> Rvalue<'db> {
    Rvalue::Elementwise(Box::new(Elementwise::Leaf(Operand::Copy(value.clone()))))
}

/// `write(a[::step])` as lowering writes it, for an `InOut` parameter `a`: a copy, the call, the
/// copy written back and dropped. Gives the body and the view.
fn passes_view(database: &Database, step: i128) -> (Body<'_>, Place) {
    let int = Type::new(
        database,
        TypeKind::Primitive(Primitive::Integer(Integer::I64)),
    );
    let none = Type::new(database, TypeKind::None);
    let mut body = Body::new(none, span());
    let parameter = LocalKind::Parameter {
        name: "a".into(),
        mode: Mode::InOut,
    };
    let a = body.push_local(array(database), parameter, span());
    let [start, length, taken] =
        [(); 3].map(|()| body.push_local(int, LocalKind::Temporary, span()));
    let copy = body.push_local(array(database), LocalKind::Temporary, span());
    let result = body.push_local(none, LocalKind::Temporary, span());
    let view = Place::from(a).project(Projection::Slice(vec![SliceIndex::Range {
        start,
        length,
        step: taken,
    }]));
    let set = |local: Local, value| {
        let constant = Operand::Constant(Constant::integer(int, value));
        at(StatementKind::Assign(local.into(), Rvalue::Use(constant)))
    };
    let call = TerminatorKind::Call {
        callee: Callee::Function {
            item: write(database),
            type_arguments: Vec::new(),
        },
        arguments: vec![Argument::InOut(copy.into())],
        destination: result.into(),
        target: BlockId::new(1),
        error: None,
    };
    let first = body.push_block(Terminator {
        kind: call,
        span: span(),
    });
    body.blocks[first.index()].statements = vec![
        set(start, 0),
        set(length, 2),
        set(taken, step),
        at(StatementKind::Assign(copy.into(), elements(&view))),
    ];
    let next = body.push_block(Terminator {
        kind: TerminatorKind::Return,
        span: span(),
    });
    body.blocks[next.index()].statements = vec![
        at(StatementKind::Assign(view.clone(), elements(&copy.into()))),
        at(StatementKind::Drop(copy.into())),
    ];
    (body, view)
}

/// The function only writes elements, so it gets the view, and the copy, its writing back and its
/// drop are gone.
#[test]
fn a_view_is_lent_where_the_function_keeps_its_array() {
    let database = Database::default();
    let (mut body, view) = passes_view(&database, 1);
    lend_views(&mut body, &|(_, _, position)| {
        assert_eq!(*position, 0);
        false
    });
    let TerminatorKind::Call { arguments, .. } = &body.blocks[0].terminator.kind else {
        panic!("the call stays");
    };
    assert_eq!(arguments, &[Argument::InOut(view)]);
    assert_eq!(body.blocks[0].statements.len(), 3);
    assert_eq!(body.blocks[1].statements, []);
    assert!(body.validate(&database).is_empty());
}

/// The function may give its parameter another array, or the view skips elements: the copy stays.
#[test]
fn a_copy_stays_where_the_array_is_replaced_or_elements_are_skipped() {
    let database = Database::default();
    for (step, replaced) in [(1, true), (2, false), (-1, false)] {
        let (mut body, _) = passes_view(&database, step);
        let before = body.clone();
        lend_views(&mut body, &|_| replaced);
        assert_eq!(body, before, "step {step}");
    }
}

/// Once the view is lent, the body that lends it still only writes elements of its own parameter;
/// a body that drops the parameter does not.
#[test]
fn passing_a_part_of_a_parameter_keeps_it() {
    let database = Database::default();
    let (mut body, _) = passes_view(&database, 1);
    assert_eq!(
        parameter_use(&body, 0),
        ParameterUse::PassedTo(Vec::new()),
        "with the copy"
    );
    lend_views(&mut body, &|_| false);
    assert_eq!(parameter_use(&body, 0), ParameterUse::PassedTo(Vec::new()));
    let a = Place::from(Local::new(1));
    body.blocks[1].statements.push(at(StatementKind::Drop(a)));
    assert_eq!(parameter_use(&body, 0), ParameterUse::Replaced);
}
