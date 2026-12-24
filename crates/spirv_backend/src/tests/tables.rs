//! Which arrays of constants a kernel looks up in device memory, and how they are laid out there.

use super::{Database, Types, block, compile, element, iteration};
use crate::Kernel;
use mir::{
    BinaryOperator, Constant, ConstantValue, LocalKind, Operand, Place, Projection, Rvalue,
    TerminatorKind,
};
use types::{Mode, Shape, Type, TypeKind};

/// The kernel of a loop whose body assigns each of `tables` to a `Fixed` array of its own and
/// adds up element `i` of each into `out[i]`. With `whole` it also copies the first one whole.
fn looked_up<'db>(database: &'db Database, tables: &[Vec<f64>], whole: bool) -> Kernel<'db> {
    let types = Types::new(database);
    let mut body = iteration(&types, &[("out", types.array, Mode::InOut)]);
    let mut statements = Vec::new();
    for table in tables {
        let fixed = Type::new(
            database,
            TypeKind::Fixed {
                element: types.f64,
                shape: Shape::new(vec![table.len() as u64]).unwrap(),
            },
        );
        let local = body.push_local(fixed, LocalKind::Temporary, super::span(0));
        let constants = table.iter().map(|value| {
            Operand::Constant(Constant {
                ty: types.f64,
                value: ConstantValue::Float(value.to_bits()),
            })
        });
        statements.push((
            Place::from(local),
            Rvalue::Aggregate(fixed, constants.collect()),
        ));
        statements.push((
            element(2),
            Rvalue::Binary(
                BinaryOperator::Add,
                Operand::Copy(element(2)),
                Operand::Copy(
                    Place::from(local).project(Projection::Index(vec![mir::Local::new(1)])),
                ),
            ),
        ));
        if whole && body.locals.len() == 4 {
            let copy = body.push_local(fixed, LocalKind::Temporary, super::span(0));
            statements.push((copy.into(), Rvalue::Use(Operand::Copy(Place::from(local)))));
        }
    }
    body.blocks.push(block(statements, TerminatorKind::Return));
    compile(database, &body, &[]).unwrap()
}

/// The bits of each of `values`.
fn bits(values: &[f64]) -> Vec<u64> {
    values.iter().map(|value| value.to_bits()).collect()
}

/// `count` different floats, starting at `first`.
fn floats(first: u32, count: u32) -> Vec<f64> {
    (first..first + count).map(f64::from).collect()
}

/// A long array of constants that is only read by element goes after the arguments, once for
/// arrays that hold the same.
#[test]
fn long_arrays_that_are_only_looked_up_are_tables() {
    let database = Database::default();
    let (first, second) = (floats(0, 16), floats(5, 20));
    let without = looked_up(&database, &[], false);
    assert_eq!(without.tables, []);
    let kernel = looked_up(
        &database,
        &[first.clone(), second.clone(), first.clone()],
        false,
    );
    assert_eq!(kernel.tables, [bits(&first), bits(&second)].concat());
    assert_eq!(kernel.arguments, without.arguments);
    assert_eq!(kernel.size, without.size + 36 * 8);
}

/// A short array, and one that is copied whole, stay in the thread's own variables.
#[test]
fn other_arrays_of_constants_are_variables() {
    let database = Database::default();
    assert_eq!(looked_up(&database, &[floats(0, 15)], false).tables, []);
    assert_eq!(looked_up(&database, &[floats(0, 16)], true).tables, []);
}
