//! Tests of `sys._from_library` (roadmap 4.2.9.21): the answer put in place of the question.

use super::{Database, named, span};
use database::{File, Package};
use mir::{Argument, BlockId, Body, Builtin, Callee, Local, LocalKind, Terminator, TerminatorKind};
use types::{Float, Item, Nominal, Primitive, Type, TypeKind};

/// The answer to `sys._from_library(given)` for a `given` of type `ty`, where `library` is the one
/// file of the library: the body's text form shows the constant and no call.
fn answer<'db>(database: &'db Database, ty: Type<'db>, library: File) -> bool {
    let truth = Type::new(database, TypeKind::Primitive(Primitive::Bool));
    let mut body = Body::new(truth, span());
    let given = body.push_local(ty, LocalKind::Temporary, span());
    body.push_block(Terminator {
        kind: TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::FromLibrary),
            arguments: vec![Argument::Borrow(given.into())],
            destination: Local::RETURN.into(),
            target: BlockId::new(1),
            error: None,
        },
        span: span(),
    });
    body.push_block(Terminator {
        kind: TerminatorKind::Return,
        span: span(),
    });
    crate::origins(database, &mut body, &|file| file == library);
    let shown = body.display(database).to_string();
    assert!(!shown.contains("_from_library"), "{shown}");
    let yes = shown.contains("_0 = True");
    assert!(yes || shown.contains("_0 = False"), "{shown}");
    yes
}

/// A function and a struct of the library's are its own, unless they are given a type or a lambda
/// reads a value that is not; a program's are not, nor is a `Callable` chosen when running, nor a
/// struct that a lambda reads, which may hold one.
#[test]
fn only_what_runs_the_library_s_code_alone_is_the_library_s() {
    let database = Database::default();
    let (library, ours) = named(&database, "centroid_com");
    let (program, theirs) = named(&database, "centre");
    let package = Package::new(&database, vec![library, program]);
    let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
    let callable = Type::new(&database, types::borrowing_callable(vec![f64], f64));
    let function = |(file, name), type_arguments, captures| {
        Type::new(
            &database,
            TypeKind::Function {
                item: Item::new(&database, package, file, name),
                type_arguments,
                callable,
                captures,
            },
        )
    };
    let model = |(file, name), arguments| {
        Type::new(
            &database,
            TypeKind::Struct(Nominal {
                file,
                name,
                arguments,
            }),
        )
    };
    let (ours, theirs) = ((library, ours), (program, theirs));
    let our_function = function(ours, vec![], vec![]);
    let their_function = function(theirs, vec![], vec![]);
    let (our_model, their_model) = (model(ours, vec![]), model(theirs, vec![]));
    for (ty, expected) in [
        (our_function, true),
        (their_function, false),
        (callable, false),
        (our_model, true),
        (their_model, false),
        (model(ours, vec![f64, our_model]), true),
        (model(ours, vec![f64, their_model]), false),
        (function(ours, vec![our_model], vec![]), true),
        (function(ours, vec![their_model], vec![]), false),
        (function(ours, vec![], vec![f64, our_function]), true),
        (function(ours, vec![], vec![f64, their_function]), false),
        (function(ours, vec![], vec![our_model]), false),
    ] {
        assert_eq!(answer(&database, ty, library), expected, "{ty:?}");
    }
}
