//! The second level of `None` taken out of a `T | None` (roadmap 1.7.20).

use super::{Database, named, span};
use crate::{flatten_optionals, instantiate};
use mir::{
    Body, Constant, ConstantValue, Local, LocalKind, Operand, Place, Projection, Rvalue, Statement,
    StatementKind, Terminator, TerminatorKind,
};
use types::{Declared, Integer, Mode, Primitive, Type, TypeKind};

/// The body `_0 = None; _0 = (T | None)(copy _1.0.value)` of a function that
/// takes a `tuple[T | None]` and gives a `T | None`, instantiated for `argument`: the text of its
/// two statements.
fn statements(argument: impl Fn(&Database) -> Type<'_>) -> Vec<String> {
    let database = Database::default();
    let (file, name) = named(&database, "T");
    let t = Type::new(&database, TypeKind::Parameter { file, name });
    let optional = Type::new(&database, TypeKind::Optional(t));
    let pair = Type::new(&database, TypeKind::Tuple(vec![optional]));
    let mut body = Body::new(optional, span());
    let kind = LocalKind::Parameter {
        name: "pair".into(),
        mode: Mode::Borrow,
    };
    let parameter = body.push_local(pair, kind, span());
    let entry = body.push_block(Terminator {
        kind: TerminatorKind::Return,
        span: span(),
    });
    let value = Place::from(parameter)
        .project(Projection::Field(0))
        .project(Projection::Value);
    let none = Constant {
        ty: optional,
        value: ConstantValue::None,
    };
    body.blocks[entry.index()].statements = [
        Rvalue::Use(Operand::Constant(none)),
        Rvalue::Aggregate(optional, vec![Operand::Copy(value)]),
    ]
    .map(|rvalue| Statement {
        kind: StatementKind::Assign(Local::RETURN.into(), rvalue),
        span: span(),
    })
    .to_vec();
    let argument = argument(&database);
    let declared = |_: &_| Declared::Struct(Vec::new());
    flatten_optionals(&database, &mut body, (&[t], &[argument]), &declared);
    instantiate(&database, &body, &[t], &[argument])
        .display(&database)
        .to_string()
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("_0 = "))
        .map(str::to_owned)
        .collect()
}

/// The type `i64`.
fn i64_type(database: &Database) -> Type<'_> {
    Type::new(
        database,
        TypeKind::Primitive(Primitive::Integer(Integer::I64)),
    )
}

/// For `T` an `i64`, both levels are the generic body's: the value is read and wrapped again.
#[test]
fn a_plain_argument_keeps_the_wrap_and_the_read() {
    assert_eq!(
        statements(i64_type),
        ["_0 = None;", "_0 = i64 | None(copy _1.0.value);"]
    );
}

/// For `T` an `i64 | None`, `T | None` is `i64 | None`: the read and the wrap are gone.
#[test]
fn an_optional_argument_has_one_level() {
    let found = statements(|database| types::optional(database, i64_type(database)));
    assert_eq!(found, ["_0 = None;", "_0 = copy _1.0;"]);
}

/// For `T` a union with `None`, the absent value is written as the union's member `None`.
#[test]
fn a_union_with_none_holds_none_as_its_member() {
    let found = statements(|database| {
        let str = Type::new(database, TypeKind::Str);
        let none = Type::new(database, TypeKind::None);
        types::union(database, [i64_type(database), str, none])
    });
    assert_eq!(found, ["_0 = i64 | str | None(None);", "_0 = copy _1.0;"]);
}

/// For `T` a union, `T | None` is the union with `None`, which holds the value as `T` does.
#[test]
fn a_union_reads_and_writes_the_union_with_none_in_place() {
    let found = statements(|database| {
        let str = Type::new(database, TypeKind::Str);
        types::union(database, [i64_type(database), str])
    });
    assert_eq!(found, ["_0 = i64 | str | None(None);", "_0 = copy _1.0;"]);
}
