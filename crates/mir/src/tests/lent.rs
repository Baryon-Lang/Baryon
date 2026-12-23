//! Tests of lent locals, second handles on a value another place owns: the text form, and the
//! validator, which refuses to free one.

use super::{Database, end, primitive, span};
use crate::{
    BlockId, Body, Invalid, Local, LocalKind, Operand, Place, Rvalue, Statement, StatementKind,
    TerminatorKind,
};
use types::{Float, Primitive, Type, TypeKind};

/// A body with an array `a` and a local that lends it, copied bit for bit, then `last`.
fn lending<'db>(
    database: &'db Database,
    last: impl FnOnce(Place) -> StatementKind<'db>,
) -> Body<'db> {
    let element = primitive(database, Primitive::Float(Float::F64));
    let array = Type::new(database, TypeKind::Array { element, rank: 1 });
    let mut body = Body::new(Type::new(database, TypeKind::None), span());
    let a = body.push_local(array, LocalKind::Variable { name: "a".into() }, span());
    let lent = body.push_local(array, LocalKind::Temporary, span());
    body.lent.insert(lent);
    let block = body.push_block(end(TerminatorKind::Return));
    let copied = Rvalue::Use(Operand::Copy(a.into()));
    body.blocks[block.index()].statements = [
        StatementKind::Assign(lent.into(), copied),
        last(lent.into()),
    ]
    .map(|kind| Statement { kind, span: span() })
    .into();
    body
}

/// Dropping the owner is allowed, and the text form marks the lent local.
#[test]
fn a_lent_local_is_marked_and_its_owner_is_dropped() {
    let database = Database::default();
    let body = lending(&database, |_| StatementKind::Drop(Local::new(1).into()));
    assert_eq!(body.validate(&database), []);
    let text = body.display(&database).to_string();
    assert!(text.contains("let _2: Array[f64, 1]; // lent\n"), "{text}");
}

/// Dropping or moving the lent local would free the value twice.
#[test]
fn a_lent_local_is_never_dropped_or_moved() {
    let database = Database::default();
    let dropped = lending(&database, StatementKind::Drop);
    let moved = lending(&database, |lent| {
        StatementKind::Assign(Local::new(1).into(), Rvalue::Use(Operand::Move(lent)))
    });
    for body in [dropped, moved] {
        let problems = body.validate(&database);
        assert_eq!(
            problems,
            [Invalid::TakenWhileLent(BlockId::ENTRY, Local::new(2))]
        );
        assert_eq!(problems[0].to_string(), "bb0 takes _2, which is only lent");
    }
}
