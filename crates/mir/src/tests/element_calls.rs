//! Tests of a function called once for each element (decision 0073): its text form, and that
//! the structural rules and [`StatementKind::locals`](crate::StatementKind::locals) see the
//! leaves of its arguments.

use super::{Database, assign, end, primitive, span};
use crate::{
    BinaryOperator, Body, Builtin, Callee, ElementCall, Elementwise, Invalid, Local, LocalKind,
    MathFunction, Operand, Rvalue, TerminatorKind,
};
use types::{Float, Mode, Primitive, Type, TypeKind};

/// `hypot(a, b + 1.0)` of two arrays is written `each math.hypot(...)` with its arguments as
/// trees, their leaves are the statement's locals, and a leaf the body does not have is
/// reported.
#[test]
fn element_calls_are_part_of_their_expression() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let vector = Type::new(
        &database,
        TypeKind::Array {
            element: f64,
            rank: 1,
        },
    );
    let mut body = Body::new(vector, span());
    let parameter = |name: &str| LocalKind::Parameter {
        name: name.into(),
        mode: Mode::Borrow,
    };
    let a = body.push_local(vector, parameter("a"), span());
    let b = body.push_local(vector, parameter("b"), span());
    let entry = body.push_block(end(TerminatorKind::Return));
    let leaf = |operand| Elementwise::Leaf(operand);
    let tree = |first: Local| {
        Rvalue::Elementwise(Box::new(Elementwise::Call(Box::new(ElementCall {
            callee: Callee::Builtin(Builtin::Math(MathFunction::Hypot)),
            arguments: vec![
                leaf(Operand::Copy(first.into())),
                Elementwise::Binary(
                    BinaryOperator::Add,
                    Box::new(leaf(Operand::Copy(b.into()))),
                    Box::new(leaf(Operand::Constant(crate::Constant::float(f64, 1.0)))),
                ),
            ],
            parameters: vec![f64, f64],
            returns: f64,
            result: f64,
        }))))
    };
    body.blocks[entry.index()].statements = vec![assign(Local::RETURN, tree(a))];

    assert_eq!(body.validate(&database), Vec::new());
    let shown = body.display(&database).to_string();
    assert!(
        shown.contains("_0 = elementwise each math.hypot(copy _1, Add(copy _2, 1.0_f64));"),
        "{shown}"
    );
    assert_eq!(
        body.blocks[entry.index()].statements[0].kind.locals(),
        vec![Local::RETURN, a, b]
    );

    let unknown = Local::new(9);
    body.blocks[entry.index()].statements = vec![assign(Local::RETURN, tree(unknown))];
    assert_eq!(
        body.validate(&database),
        vec![Invalid::UnknownLocal(entry, unknown)]
    );
}
