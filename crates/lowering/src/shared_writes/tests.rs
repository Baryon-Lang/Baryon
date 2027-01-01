//! Tests of the second lock on hand-built loop bodies. The checker refuses each of these races
//! first, from the program's text, so no whole program reaches them.

use super::{racing_write, refusal};
use crate::parallel_writes::lend_what_changes;
use diagnostics::render;
use mir::{
    Argument, BinaryOperator, BlockId, Body, Builtin, Callee, Constant, FileMethod, Local,
    LocalKind, Operand, Place, Projection, Rvalue, SliceIndex, Statement, StatementKind,
    Terminator, TerminatorKind,
};
use source::{FileId, SourceError, SourceMap, Span};
use types::{Integer, Mode, Primitive, Type, TypeKind};

/// A database with no files: the check never reads a name.
#[salsa::db]
#[derive(Clone, Default)]
struct Database {
    /// Salsa's inputs and caches.
    storage: salsa::Storage<Self>,
}

#[salsa::db]
impl salsa::Database for Database {}

#[salsa::db]
impl database::Db for Database {
    fn parse(&self, _: database::File) -> &database::ParsedFile {
        unreachable!("the check never reads a file")
    }

    fn resolve(&self, _: database::Package, _: database::File) -> &database::Resolution {
        unreachable!("the check never resolves names")
    }
}

/// The span every test statement carries.
fn span() -> Span {
    Span::new(FileId::from_index(0), 0, 1)
}

/// The shared value the loop writes, its second parameter.
fn a() -> Local {
    Local::new(2)
}

/// A whole number the loop reads, its third parameter.
fn k() -> Local {
    Local::new(3)
}

/// A value the loop sums into, its last parameter.
fn total() -> Local {
    Local::new(4)
}

/// The loop variable.
fn i() -> Local {
    Local::new(5)
}

/// The body of `for i in prange(n):` with the parameters `iteration`, `a`, `k` and `total`, where
/// `total` is a reduction. Every local is an `i64`, since the check never asks for a type.
struct Loop<'db> {
    /// The body, of one block.
    body: Body<'db>,
    /// `i64`.
    int: Type<'db>,
}

impl<'db> Loop<'db> {
    /// The body up to `i = iteration`.
    fn new(database: &'db Database) -> Self {
        let int = Type::new(
            database,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let mut body = Body::new(int, span());
        for (name, mode) in [
            ("iteration", Mode::Owned),
            ("a", Mode::InOut),
            ("k", Mode::Borrow),
            ("total", Mode::InOut),
        ] {
            let name = name.into();
            body.push_local(int, LocalKind::Parameter { name, mode }, span());
        }
        body.push_local(int, LocalKind::Variable { name: "i".into() }, span());
        body.push_block(Terminator {
            kind: TerminatorKind::Return,
            span: span(),
        });
        let mut made = Self { body, int };
        made.assign(i().into(), copy(Local::new(1)));
        made
    }

    /// Adds `place = value`.
    fn assign(&mut self, place: Place, value: Rvalue<'db>) {
        self.body.blocks[0].statements.push(Statement {
            kind: StatementKind::Assign(place, value),
            span: span(),
        });
    }

    /// A new temporary that holds `value`.
    fn temporary(&mut self, value: Rvalue<'db>) -> Local {
        let local = self.body.push_local(self.int, LocalKind::Temporary, span());
        self.assign(local.into(), value);
        local
    }

    /// A new temporary that holds the number `value`.
    fn number(&mut self, value: i128) -> Local {
        self.temporary(Rvalue::Use(self.constant(value)))
    }

    /// The constant `value`.
    fn constant(&self, value: i128) -> Operand<'db> {
        Operand::Constant(Constant::integer(self.int, value))
    }

    /// Adds `place = 1`.
    fn write(&mut self, place: Place) {
        self.assign(place, Rvalue::Use(self.constant(1)));
    }

    /// The range from `start` to the end of a dimension.
    fn range(&mut self, start: Local) -> SliceIndex {
        SliceIndex::Range {
            start,
            length: self.number(9),
            step: self.number(1),
        }
    }

    /// The parameter that two iterations could change in the same part, if there is one.
    fn refused(&self) -> Option<Local> {
        racing_write(&self.body, Some(i()), 3).map(|(local, _)| local)
    }
}

/// The value of `local`.
fn copy<'db>(local: Local) -> Rvalue<'db> {
    Rvalue::Use(Operand::Copy(local.into()))
}

/// The place reached from `a` by `steps`.
fn inside(steps: impl IntoIterator<Item = Projection>) -> Place {
    Place {
        local: a(),
        projections: steps.into_iter().collect(),
    }
}

/// The projection `[indices]`.
fn at(indices: &[Local]) -> Projection {
    Projection::Index(indices.to_vec())
}

#[test]
fn an_element_at_the_loop_variable_is_the_iterations_own() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    let same = body.temporary(copy(i()));
    body.write(inside([at(&[i()])]));
    body.write(inside([at(&[same]), Projection::Field(1)]));
    assert_eq!(body.refused(), None);
}

#[test]
fn an_element_at_another_index_is_refused() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    body.write(inside([at(&[k()])]));
    assert_eq!(body.refused(), Some(a()));

    let mut body = Loop::new(&database);
    let one = body.constant(1);
    let next = body.temporary(Rvalue::Binary(
        BinaryOperator::Add,
        Operand::Copy(i().into()),
        one,
    ));
    body.write(inside([at(&[next])]));
    assert_eq!(body.refused(), Some(a()));
}

#[test]
fn a_value_changed_whole_is_refused() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    body.write(a().into());
    assert_eq!(body.refused(), Some(a()));
}

#[test]
fn a_borrowed_value_is_never_changed() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    body.write(Place {
        local: k(),
        projections: vec![at(&[i()])],
    });
    assert_eq!(body.refused(), Some(k()));
}

/// A change that the program's text does not show makes its parameter `InOut`, and then it is held
/// to the same rule as any other (issue #3993).
#[test]
fn a_parameter_the_body_changes_is_lent_to_change() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    let element = Place {
        local: k(),
        projections: vec![at(&[i()])],
    };
    body.write(element);
    let (first, second) = (Place::from(Local::new(8)), Place::from(Local::new(9)));
    let mut arguments = [
        Argument::Borrow(first.clone()),
        Argument::Borrow(second.clone()),
    ];
    lend_what_changes(&mut body.body, &mut arguments);
    assert_eq!(
        arguments,
        [Argument::Borrow(first), Argument::InOut(second)]
    );
    assert_eq!(body.refused(), None);
    body.write(k().into());
    assert_eq!(body.refused(), Some(k()));
}

#[test]
fn a_reduction_is_the_chunks_own() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    body.write(total().into());
    assert_eq!(body.refused(), None);
}

#[test]
fn a_loop_variable_that_is_assigned_names_no_element() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    body.write(inside([at(&[i()])]));
    body.assign(i().into(), copy(k()));
    assert_eq!(body.refused(), Some(a()));
}

/// `a[i, k] = 1` and `a[k, i] = 1` meet where one iteration's row crosses another's column.
#[test]
fn changes_on_different_dimensions_are_refused() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    body.write(inside([at(&[i(), k()])]));
    assert_eq!(body.refused(), None);
    body.write(inside([at(&[k(), i()])]));
    assert_eq!(body.refused(), Some(a()));
}

#[test]
fn a_transpose_turns_the_dimensions() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    body.write(inside([at(&[i(), k()])]));
    let turned = Projection::Transpose(vec![1, 0]);
    body.write(inside([turned.clone(), at(&[k(), i()])]));
    assert_eq!(body.refused(), None);
    body.write(inside([turned, at(&[i(), k()])]));
    assert_eq!(body.refused(), Some(a()));
}

/// The lists of two fields never meet, whatever indexes them; those of one field do.
#[test]
fn fields_are_kept_apart() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    body.write(inside([Projection::Field(0), at(&[i(), k()])]));
    body.write(inside([Projection::Field(1), at(&[k(), i()])]));
    assert_eq!(body.refused(), None);
    body.write(inside([Projection::Field(0), at(&[k(), i()])]));
    assert_eq!(body.refused(), Some(a()));
}

/// `a[k:][i]` is at a place of its own in each iteration, since `k` is the same in all of them.
#[test]
fn a_slice_with_a_fixed_start_keeps_its_dimension() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    let range = body.range(k());
    body.write(inside([Projection::Slice(vec![range]), at(&[i()])]));
    assert_eq!(body.refused(), None);
    // `a[i]` and `a[k:][i]` are different elements of `a`, so two iterations can meet there.
    body.write(inside([at(&[i()])]));
    assert_eq!(body.refused(), Some(a()));
}

/// `a[-i:][i]` is one element in every iteration.
#[test]
fn a_slice_with_a_moving_start_is_refused() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    let zero = body.constant(0);
    let start = body.temporary(Rvalue::Binary(
        BinaryOperator::Subtract,
        zero,
        Operand::Copy(i().into()),
    ));
    let range = body.range(start);
    body.write(inside([Projection::Slice(vec![range]), at(&[i()])]));
    assert_eq!(body.refused(), Some(a()));
}

/// `a[i, k:]` changes a part of row `i` alone, wherever the range starts.
#[test]
fn a_row_at_the_loop_variable_is_the_iterations_own() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    let range = body.range(k());
    body.write(inside([Projection::Slice(vec![
        SliceIndex::Index(i()),
        range.clone(),
    ])]));
    assert_eq!(body.refused(), None);
    body.write(inside([Projection::Slice(vec![
        range,
        SliceIndex::Index(i()),
    ])]));
    assert_eq!(body.refused(), Some(a()));
}

/// The rows of two shapes of one array overlap; those of one shape do not.
#[test]
fn a_reshape_is_seen_by_its_lengths() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    let (three, four) = (body.number(3), body.number(4));
    let wide = Projection::Reshape(vec![three, four]);
    body.write(inside([wide.clone(), at(&[i(), k()])]));
    body.write(inside([wide, at(&[i(), three])]));
    assert_eq!(body.refused(), None);
    let tall = Projection::Reshape(vec![four, three]);
    body.write(inside([tall, at(&[i(), k()])]));
    assert_eq!(body.refused(), Some(a()));
}

/// A second handle on a shared value is the iteration's own, but not what lies behind it.
#[test]
fn a_change_through_a_second_handle_is_refused() {
    let database = Database::default();
    let mut body = Loop::new(&database);
    let handle = body.temporary(copy(a()));
    body.body.lent.insert(handle);
    assert_eq!(body.refused(), None);
    body.write(Place {
        local: handle,
        projections: vec![Projection::Field(0)],
    });
    assert_eq!(body.refused(), Some(handle));
}

/// Each call that reads or writes an open file changes what it has buffered, though it only
/// borrows the file.
#[test]
fn an_open_file_is_changed_by_its_calls() {
    let database = Database::default();
    for (steps, refused) in [(vec![at(&[i()])], None), (vec![], Some(k()))] {
        let mut body = Loop::new(&database);
        let text = body.number(0);
        let file = Place {
            local: k(),
            projections: steps,
        };
        body.body.blocks[0].terminator.kind = TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::File(FileMethod::Write)),
            arguments: vec![Argument::Borrow(file), Argument::Borrow(text.into())],
            destination: text.into(),
            target: BlockId::new(0),
            error: None,
        };
        assert_eq!(body.refused(), refused);
    }
}

#[test]
fn the_error_names_the_value_and_the_way_out() -> Result<(), SourceError> {
    let database = Database::default();
    let body = Loop::new(&database).body;
    let mut sources = SourceMap::new();
    let file = sources.add("main.byn", "a[0] = 1\n")?;
    let error = refusal(&body, a(), Span::new(file, 0, 4));
    assert_eq!(
        render(&error, &sources).to_string(),
        "error: iterations of this parallel loop may change the same part of `a`\n \
         --> main.byn:1:1\n  \
         |\n\
         1 | a[0] = 1\n  \
         | ^^^^ changed here\n  \
         = note: an iteration of `prange` may change only its own element, at the loop variable \
         on the same dimension everywhere; use `range` for a loop that changes anything else"
    );
    Ok(())
}
