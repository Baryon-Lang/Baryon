//! Tests of the backend over loop bodies built by hand, as lowering builds them. They read the
//! module back one instruction at a time ([`Read`]), so they check its rules without a GPU. What
//! a kernel computes is checked by the driver's tests, which run whole programs on a device.

mod failures;
mod modules;
mod read;
mod tables;

use crate::{Kernel, Loop, Program, Unsupported, kernel};
use database::{Db, File, Package, ParsedFile, Resolution};
use mir::{
    BasicBlock, BinaryOperator, BlockId, Body, Check, Local, LocalKind, Operand, Place, Projection,
    ReductionOperator, Rvalue, Statement, StatementKind, Terminator, TerminatorKind,
};
use read::Read;
use source::{FileId, Span};
use types::{Float, Integer, Mode, Primitive, Type, TypeKind};

/// A database with nothing in it: the types of these tests need no source.
#[salsa::db]
#[derive(Clone, Default)]
struct Database {
    /// Salsa's inputs and caches.
    storage: salsa::Storage<Self>,
}

#[salsa::db]
impl salsa::Database for Database {}

#[salsa::db]
impl Db for Database {
    fn parse(&self, _: File) -> &ParsedFile {
        unreachable!("the bodies are built by hand")
    }

    fn resolve(&self, _: Package, _: File) -> &Resolution {
        unreachable!("the bodies name nothing")
    }
}

/// The types the tests use.
struct Types<'db> {
    /// `i64`.
    i64: Type<'db>,
    /// `f64`.
    f64: Type<'db>,
    /// `bool`.
    bool: Type<'db>,
    /// `str`.
    str: Type<'db>,
    /// `None`.
    none: Type<'db>,
    /// `DeviceArray[f64, 1]`.
    array: Type<'db>,
}

impl<'db> Types<'db> {
    /// The types, in `database`.
    fn new(database: &'db Database) -> Self {
        let primitive = |primitive| Type::new(database, TypeKind::Primitive(primitive));
        let f64 = primitive(Primitive::Float(Float::F64));
        Self {
            i64: primitive(Primitive::Integer(Integer::I64)),
            f64,
            bool: primitive(Primitive::Bool),
            str: Type::new(database, TypeKind::Str),
            none: Type::new(database, TypeKind::None),
            array: Type::new(
                database,
                TypeKind::DeviceArray {
                    element: f64,
                    rank: 1,
                },
            ),
        }
    }
}

/// The place `line` of the file every test body is in.
fn span(line: u32) -> Span {
    Span::new(FileId::from_index(0), line, line + 1)
}

/// A parameter named `name` passed in `mode`.
fn parameter(name: &str, mode: Mode) -> LocalKind {
    LocalKind::Parameter {
        name: name.into(),
        mode,
    }
}

/// A loop body with its iteration number, local 1, then `parameters`, each a name, a type and
/// how it is passed.
fn iteration<'db>(types: &Types<'db>, parameters: &[(&str, Type<'db>, Mode)]) -> Body<'db> {
    let mut body = Body::new(types.none, span(0));
    body.push_local(types.i64, parameter("i", Mode::Owned), span(0));
    for &(name, ty, mode) in parameters {
        body.push_local(ty, parameter(name, mode), span(0));
    }
    body
}

/// A block of `statements`, on lines 10, 11 and so on, that ends with `kind`, on line 20.
fn block<'db>(statements: Vec<(Place, Rvalue<'db>)>, kind: TerminatorKind<'db>) -> BasicBlock<'db> {
    BasicBlock {
        statements: (10..)
            .zip(statements)
            .map(|(line, (place, rvalue))| Statement {
                kind: StatementKind::Assign(place, rvalue),
                span: span(line),
            })
            .collect(),
        terminator: Terminator {
            kind,
            span: span(20),
        },
    }
}

/// The value of local `number`.
fn copy<'db>(number: usize) -> Operand<'db> {
    Operand::Copy(Local::new(number).into())
}

/// `array[i]`, with `array` the local `number` and `i` the iteration.
fn element(number: usize) -> Place {
    Place::from(Local::new(number)).project(Projection::Index(vec![Local::new(1)]))
}

/// Compiles `body`, whose reductions combine by `reductions`, as a debug build does.
fn compile<'db>(
    database: &'db Database,
    body: &Body<'db>,
    reductions: &[ReductionOperator],
) -> Result<Kernel<'db>, Unsupported> {
    compile_with(database, body, reductions, false)
}

/// Compiles `body` as [`compile`] does, with overflow wrapping if `wraps`.
fn compile_with<'db>(
    database: &'db Database,
    body: &Body<'db>,
    reductions: &[ReductionOperator],
    wraps: bool,
) -> Result<Kernel<'db>, Unsupported> {
    let program = Program {
        declared: &|_| unreachable!("no test names a struct"),
        destructor: &|_| false,
        function: &|_, _| None,
        math: &|_| None,
        wraps,
    };
    kernel(database, &Loop { body, reductions }, &program)
}

/// `y[i] = a * x[i] + y[i]`, with a check of the index.
fn axpy<'db>(types: &Types<'db>) -> Body<'db> {
    let mut body = iteration(
        types,
        &[
            ("a", types.f64, Mode::Borrow),
            ("x", types.array, Mode::Borrow),
            ("y", types.array, Mode::InOut),
        ],
    );
    let length = body.push_local(types.i64, LocalKind::Temporary, span(0));
    let inside = body.push_local(types.bool, LocalKind::Temporary, span(0));
    let product = body.push_local(types.f64, LocalKind::Temporary, span(0));
    body.blocks.push(block(
        vec![
            (length.into(), Rvalue::Length(Local::new(3).into(), 0)),
            (
                inside.into(),
                Rvalue::Binary(BinaryOperator::Less, copy(1), copy(length.index())),
            ),
        ],
        TerminatorKind::Assert {
            condition: copy(inside.index()),
            check: Check::IndexInBounds {
                dimension: 0,
                index: copy(1),
                length: copy(length.index()),
            },
            target: BlockId::new(1),
        },
    ));
    body.blocks.push(block(
        vec![
            (
                product.into(),
                Rvalue::Binary(BinaryOperator::Multiply, copy(2), Operand::Copy(element(3))),
            ),
            (
                element(4),
                Rvalue::Binary(
                    BinaryOperator::Add,
                    copy(product.index()),
                    Operand::Copy(element(4)),
                ),
            ),
        ],
        TerminatorKind::Return,
    ));
    body
}

/// `total += x[i]`, or another `operator`.
fn total<'db>(types: &Types<'db>, operator: BinaryOperator) -> Body<'db> {
    let mut body = iteration(
        types,
        &[
            ("x", types.array, Mode::Borrow),
            ("total", types.f64, Mode::InOut),
        ],
    );
    body.blocks.push(block(
        vec![(
            Local::new(3).into(),
            Rvalue::Binary(operator, copy(3), Operand::Copy(element(2))),
        )],
        TerminatorKind::Return,
    ));
    body
}
