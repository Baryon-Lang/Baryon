//! List literals: one of constants copies its elements from a table of them, so a long literal
//! does not make a basic block as long as itself (roadmap 1.9.74); any other stores each one. A
//! literal of constants that is only read is read in place, with no buffer (roadmap 2.10).
//! The driver's build tests run both kinds.

use super::{Database, assign, end, parameter, primitive, span};
use mir::{
    Body, Constant, Local, LocalKind, Operand, Place, Projection, Rvalue, StatementKind,
    TerminatorKind,
};
use types::{Integer, Mode, Primitive, Type, TypeKind};

/// What a test body does with its list after making it.
#[derive(Clone, Copy, PartialEq)]
enum After {
    /// Reads `xs[x]` into the result, then drops it.
    Read,
    /// Moves it to a variable, whose element `x` it reads before dropping it, as lowering
    /// writes `xs = [...]; return xs[x]`.
    MoveThenRead,
    /// Stores `x` in `xs[x]`, then drops it.
    Store,
    /// Moves it into the parameter `ys`, whose own list was dropped, then drops `ys`.
    Replace,
}

/// `def f(x: i64, ys: Owned[list[i64]]) -> i64`, which makes `xs = [<elements>]`, each element a
/// constant, or `x` itself where `elements` holds `None`, then does `after` with it.
fn listed_then<'db>(database: &'db Database, elements: &[Option<i128>], after: After) -> Body<'db> {
    let int = primitive(database, Primitive::Integer(Integer::I64));
    let list = Type::new(database, TypeKind::List(int));
    let mut body = Body::new(int, span());
    let x = body.push_local(int, parameter("x", Mode::Borrow), span());
    let ys = body.push_local(list, parameter("ys", Mode::Owned), span());
    let xs = body.push_local(list, LocalKind::Temporary, span());
    let variable = LocalKind::Variable { name: "zs".into() };
    let zs = body.push_local(list, variable, span());
    let operands = elements
        .iter()
        .map(|element| match element {
            Some(value) => Operand::Constant(Constant::integer(int, *value)),
            None => Operand::Copy(x.into()),
        })
        .collect();
    let drop = |local: Local| mir::Statement {
        kind: StatementKind::Drop(local.into()),
        span: span(),
    };
    let at = |local: Local| Place::from(local).project(Projection::Index(vec![x]));
    let read = |local: Local| assign(Local::RETURN, Rvalue::Use(Operand::Copy(at(local))));
    let hand = |to: Local| assign(to, Rvalue::Use(Operand::Move(xs.into())));
    let make = assign(xs, Rvalue::Aggregate(list, operands));
    let block = body.push_block(end(TerminatorKind::Return));
    body.blocks[block.index()].statements = match after {
        After::Read => vec![drop(ys), make, read(xs), drop(xs)],
        After::MoveThenRead => vec![drop(ys), make, hand(zs), read(zs), drop(zs)],
        After::Store => vec![
            drop(ys),
            make,
            assign(at(xs), Rvalue::Use(Operand::Copy(x.into()))),
            read(xs),
            drop(xs),
        ],
        After::Replace => vec![drop(ys), make, hand(ys), read(ys), drop(ys)],
    };
    body
}

/// [`listed_then`] with a store after the literal, so the list needs a buffer of its own.
fn listed<'db>(database: &'db Database, elements: &[Option<i128>]) -> Body<'db> {
    listed_then(database, elements, After::Store)
}

/// A literal of constants that is only read, itself or through the variable it moves to, is a
/// header over its table: nothing is allocated for it, copied or freed. The one buffer freed is
/// the parameter's.
#[test]
fn a_literal_only_read_is_read_in_place() {
    let database = Database::default();
    let elements = [Some(3), Some(-1), Some(4)];
    for after in [After::Read, After::MoveThenRead] {
        let body = listed_then(&database, &elements, after);
        let text = super::module(&database, &[("read", body)]);
        assert!(
            text.contains("store { ptr, i64, i64 } { ptr @baryon.table."),
            "{text}"
        );
        assert!(
            !text.contains("call ptr @baryon_rt_allocate_array"),
            "{text}"
        );
        assert!(!text.contains("memcpy"), "{text}");
        let freed = text.matches("call void @baryon_rt_deallocate").count();
        assert_eq!(freed, 1, "{text}");
    }
}

/// A literal that is written to, or that replaces a parameter's list, has a buffer: the write
/// must not reach the constant data, and the parameter's drop frees whichever list it holds.
#[test]
fn a_literal_changed_or_given_to_a_parameter_has_a_buffer() {
    let database = Database::default();
    let elements = [Some(3), Some(-1), Some(4)];
    for after in [After::Store, After::Replace] {
        let body = listed_then(&database, &elements, after);
        let text = super::module(&database, &[("changed", body)]);
        assert!(
            text.contains("call ptr @baryon_rt_allocate_array"),
            "{text}"
        );
        let freed = text.matches("call void @baryon_rt_deallocate").count();
        assert_eq!(freed, 2, "{text}");
    }
}

/// A literal of constants in a list that owns its buffer is one table, written once however
/// many literals hold the same elements, and one copy of its 24 bytes; no element is stored on
/// its own.
#[test]
fn a_literal_of_constants_copies_a_table() {
    let database = Database::default();
    let elements = [Some(3), Some(-1), Some(4)];
    let text = super::module(
        &database,
        &[
            ("first", listed(&database, &elements)),
            ("second", listed(&database, &elements)),
        ],
    );
    assert_eq!(
        text.matches("= private unnamed_addr constant [3 x i64] [i64 3, i64 -1, i64 4]\n")
            .count(),
        1,
        "{text}"
    );
    assert_eq!(text.matches(", i64 24, i1 false)\n").count(), 2, "{text}");
    assert!(!text.contains("store i64 3,"), "{text}");
}

/// A literal with an element that is not a constant stores each element, and makes no table.
#[test]
fn a_literal_with_a_variable_stores_each_element() {
    let database = Database::default();
    let text = super::module(&database, &[("mixed", listed(&database, &[Some(3), None]))]);
    assert!(text.contains("store i64 3, ptr "), "{text}");
    assert!(text.contains("store i64 %a1, ptr "), "{text}");
    assert!(!text.contains("@baryon.table."), "{text}");
}

/// Two definitions whose literals differ each get a table of their own, under different names
/// in the module that holds both: each definition numbers its tables from the start, and the
/// module numbers them again, as it does every other constant.
#[test]
fn literals_in_two_definitions_get_tables_of_their_own() {
    let database = Database::default();
    let text = super::module(
        &database,
        &[
            ("first", listed(&database, &[Some(1), Some(2)])),
            ("second", listed(&database, &[Some(3), Some(4)])),
        ],
    );
    let names: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("@baryon.table."))
        .filter_map(|line| line.split_once(" = ").map(|(name, _)| name))
        .collect();
    assert_eq!(names.len(), 2, "{text}");
    assert_ne!(names[0], names[1], "{text}");
}
