//! Substitution inside a function called on each element of an array (decision 0073).

use super::{Database, named, span};
use crate::instantiate;
use mir::{
    Builtin, Callee, ElementCall, Elementwise, Local, LocalKind, MathFunction, Operand, Rvalue,
    Statement, StatementKind, Terminator, TerminatorKind,
};
use types::{Float, Mode, Primitive, Type, TypeKind};

/// `sqrt(a)` of an `Array[T, 1]` inside `def f[T: Float]` calls `sqrt` at `T` on each element.
/// Its parameter, return and result types all become `f32` in the `f32` instance.
#[test]
fn the_types_of_a_call_on_each_element_are_substituted() {
    let database = Database::default();
    let (file, name) = named(&database, "T");
    let t = Type::new(&database, TypeKind::Parameter { file, name });
    let f32 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F32)));
    let array = |element| Type::new(&database, TypeKind::Array { element, rank: 1 });
    let mut body = mir::Body::new(array(t), span());
    let a = body.push_local(
        array(t),
        LocalKind::Parameter {
            name: "a".into(),
            mode: Mode::Borrow,
        },
        span(),
    );
    let entry = body.push_block(Terminator {
        kind: TerminatorKind::Return,
        span: span(),
    });
    let root = Elementwise::Call(Box::new(ElementCall {
        callee: Callee::Builtin(Builtin::Math(MathFunction::Sqrt)),
        arguments: vec![Elementwise::Leaf(Operand::Copy(a.into()))],
        parameters: vec![t],
        returns: t,
        result: t,
    }));
    body.blocks[entry.index()].statements = vec![Statement {
        kind: StatementKind::Assign(Local::RETURN.into(), Rvalue::Elementwise(Box::new(root))),
        span: span(),
    }];

    let instance = instantiate(&database, &body, &[t], &[f32]);
    let StatementKind::Assign(_, Rvalue::Elementwise(tree)) =
        &instance.blocks[0].statements[0].kind
    else {
        panic!("the statement is no longer a whole-array expression");
    };
    let Elementwise::Call(call) = &**tree else {
        panic!("the tree is no longer a call on each element");
    };
    assert_eq!(
        (call.parameters.as_slice(), call.returns, call.result),
        ([f32].as_slice(), f32, f32)
    );
    assert_eq!(instance.locals[0].ty, array(f32));
}
