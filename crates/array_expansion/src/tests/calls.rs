//! Tests of expanding a function called once for each element (decision 0073): the call
//! becomes a call in the loop, on elements converted to its parameter types, with no array
//! built for it.

use super::{Database, body_with, expanded, leaf};
use mir::{Builtin, Callee, Constant, ElementCall, Elementwise, MathFunction, Operand};
use types::{Float, Integer, Mode, Primitive, Type, TypeKind};

/// `function` of `arguments`, each converted to `parameter`, giving a `result`.
fn each<'db>(
    function: MathFunction,
    arguments: Vec<Elementwise<'db>>,
    parameter: Type<'db>,
) -> Elementwise<'db> {
    let parameters = vec![parameter; arguments.len()];
    Elementwise::Call(Box::new(ElementCall {
        callee: Callee::Builtin(Builtin::Math(function)),
        arguments,
        parameters,
        returns: parameter,
        result: parameter,
    }))
}

/// The text form of `sin(a)` over a vector once expanded, for the test below.
const SINE_EXPANDED: &str = "\
fn(_1: Array[f64, 1]) -> Array[f64, 1] {
    let _0: Array[f64, 1]; // return
    let _1: Array[f64, 1]; // parameter a
    let _2: i64;
    let _3: Array[f64, 1];
    let _4: i64;
    let _5: bool;
    let _6: f64;

    bb0: {
        _2 = len(_1, 0);
        _3 = new Array[f64, 1](copy _2);
        _4 = 0_i64;
        goto -> bb1;
    }

    bb1: {
        _5 = Less(copy _4, copy _2);
        branch copy _5 -> [true: bb2, false: bb3];
    }

    bb2: {
        _6 = call math.sin(owned copy _1[_4]) -> [return: bb4];
    }

    bb3: {
        _0 = move _3;
        return;
    }

    bb4: {
        _3[_4] = copy _6;
        _4 = Add(copy _4, 1_i64);
        goto -> bb1;
    }
}
";

/// The text form of `hypot(n, 2)` over an integer vector once expanded, for the test below.
const HYPOT_EXPANDED: &str = "\
fn(_1: Array[i64, 1]) -> Array[f64, 1] {
    let _0: Array[f64, 1]; // return
    let _1: Array[i64, 1]; // parameter n
    let _2: i64;
    let _3: Array[f64, 1];
    let _4: i64;
    let _5: bool;
    let _6: f64;
    let _7: f64;
    let _8: f64;

    bb0: {
        _2 = len(_1, 0);
        _3 = new Array[f64, 1](copy _2);
        _4 = 0_i64;
        goto -> bb1;
    }

    bb1: {
        _5 = Less(copy _4, copy _2);
        branch copy _5 -> [true: bb2, false: bb3];
    }

    bb2: {
        _6 = f64(copy _1[_4]);
        _7 = f64(2_i64);
        _8 = call math.hypot(owned copy _6, owned copy _7) -> [return: bb4];
    }

    bb3: {
        _0 = move _3;
        return;
    }

    bb4: {
        _3[_4] = copy _8;
        _4 = Add(copy _4, 1_i64);
        goto -> bb1;
    }
}
";

/// `sin(a)` is one loop over `a` that calls `sin` on each element and writes the result
/// straight into the new array.
#[test]
fn a_math_function_becomes_a_call_in_the_loop() {
    let database = Database::default();
    let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
    let vector = Type::new(
        &database,
        TypeKind::Array {
            element: f64,
            rank: 1,
        },
    );
    let body = body_with(vector, &[("a", vector, Mode::Borrow)], |locals| {
        each(
            MathFunction::Sin,
            vec![leaf(Operand::Copy(locals[0].into()))],
            f64,
        )
    });

    assert_eq!(expanded(&database, body), SINE_EXPANDED);
}

/// `hypot(n, 2)` with `n` an integer vector converts each element and the constant to `f64`
/// before the call, as `hypot` on two numbers does, and gives an `f64` vector.
#[test]
fn integer_elements_are_converted_to_the_parameter_type() {
    let database = Database::default();
    let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
    let i64 = Type::new(
        &database,
        TypeKind::Primitive(Primitive::Integer(Integer::I64)),
    );
    let array = |element| Type::new(&database, TypeKind::Array { element, rank: 1 });
    let body = body_with(array(f64), &[("n", array(i64), Mode::Borrow)], |locals| {
        each(
            MathFunction::Hypot,
            vec![
                leaf(Operand::Copy(locals[0].into())),
                leaf(Operand::Constant(Constant::integer(i64, 2))),
            ],
            f64,
        )
    });

    assert_eq!(expanded(&database, body), HYPOT_EXPANDED);
}

/// `floor(a)` calls `floor` on each `f64` and converts what it gives to `int`, as `floor(x)` on
/// a number gives an `int`: the node's result type differs from what its callee returns.
#[test]
fn what_the_callee_returns_converts_to_the_result_type() {
    let database = Database::default();
    let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
    let i64 = Type::new(
        &database,
        TypeKind::Primitive(Primitive::Integer(Integer::I64)),
    );
    let array = |element| Type::new(&database, TypeKind::Array { element, rank: 1 });
    let body = body_with(array(i64), &[("a", array(f64), Mode::Borrow)], |locals| {
        Elementwise::Call(Box::new(ElementCall {
            callee: Callee::Builtin(Builtin::Math(MathFunction::Floor)),
            arguments: vec![leaf(Operand::Copy(locals[0].into()))],
            parameters: vec![f64],
            returns: f64,
            result: i64,
        }))
    });

    let text = expanded(&database, body);
    assert!(
        text.contains("        _6 = call math.floor(owned copy _1[_4]) -> [return: bb4];\n"),
        "{text}"
    );
    assert!(
        text.contains("        _7 = i64(copy _6);\n        _3[_4] = copy _7;\n"),
        "{text}"
    );
}
