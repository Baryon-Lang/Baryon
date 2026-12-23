//! Tests of the loop versions for pixels (roadmap 2.16): what the block before the copy tests.

use super::{Builder, Database, assign, counter};
use crate::hoist;
use mir::{BlockId, Body, Operand, Place, Projection, Rvalue, TerminatorKind};
use types::{Declared, Type, TypeKind};

/// A loop that reads `x = image[i, c]` for each `c` of `channels`, with no checks.
fn reading<'db>(database: &'db Database, channels: &[i128]) -> Body<'db> {
    let mut builder = Builder::new(database);
    let float = builder.body.locals[super::a().index()].ty;
    let TypeKind::Array { element, .. } = *float.kind(database) else {
        panic!("`a` is an array");
    };
    let image = Type::new(database, TypeKind::Array { element, rank: 2 });
    let image = builder.temporary(image);
    let mut statements = Vec::new();
    for &channel in channels {
        let index = builder.temporary(builder.int);
        statements.push(assign(index, Rvalue::Use(builder.integer(channel))));
        let read = Place::from(image).project(Projection::Index(vec![counter(), index]));
        let x = builder.temporary(element);
        statements.push(assign(x, Rvalue::Use(Operand::Copy(read))));
    }
    builder.finish(vec![(statements, TerminatorKind::Goto(BlockId::new(3)))])
}

/// The text of `reading` after the crate's work, which must be valid.
fn hoisted(channels: &[i128]) -> String {
    let database = Database::default();
    let mut body = reading(&database, channels);
    hoist(&database, &mut body, &|_| Declared::Struct(Vec::new()));
    assert!(body.validate(&database).is_empty());
    body.display(&database).to_string()
}

/// Three channels: a copy where the pixels lie 3 apart, then one where only the last stride is
/// known, then the loop as it was.
#[test]
fn pixels_of_three_channels_get_a_copy_of_their_own() {
    let text = hoisted(&[0, 2, 1]);
    assert_eq!(text.matches("= stride(_5, 0);").count(), 1, "{text}");
    assert_eq!(text.matches("= stride(_5, 1);").count(), 2, "{text}");
    assert_eq!(text.matches(", 3_i64);").count(), 1, "{text}");
}

/// One channel says nothing about how many there are, and five are too many to gain from.
#[test]
fn other_loops_get_the_unit_stride_copy_alone() {
    for channels in [&[0][..], &[0, 4][..]] {
        let text = hoisted(channels);
        assert!(!text.contains("= stride(_5, 0);"), "{text}");
        assert_eq!(text.matches("= stride(_5, 1);").count(), 1, "{text}");
    }
}
