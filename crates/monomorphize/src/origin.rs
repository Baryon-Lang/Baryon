//! Whether what the standard library was given is the library's own (roadmap 4.2.9.21).
//!
//! `photutils.centroids.centroid_sources` divides its sources among the cores, and
//! `astrobaryon.convolution.Model2DKernel` gives a model the points of one row at a time. Neither
//! is safe with a function or a model of a program's own, which may print, read a file, end the
//! program or look at all of its points together: those are called as the program was written to
//! expect. Each library function is compiled once for the types and the functions it is given
//! (decision 0026), so the question has its answer when compiling and costs nothing when running.

use mir::{
    Argument, Body, Builtin, Callee, Constant, ConstantValue, Operand, Rvalue, Statement,
    StatementKind, TerminatorKind,
};
use types::{Primitive, Type, TypeKind};

use crate::callables;
use database::File;

/// Puts the answer in place of each `sys._from_library(given)` of `body` and its outlined `prange`
/// bodies, `True` or `False`. `in_library` says whether a file is one of the library's. Run it once
/// the body's `Callable` parameters have the types of the functions they received.
///
/// Cost: one look at each block's terminator.
///
/// ```
/// use mir::{Body, Terminator, TerminatorKind};
/// use source::{FileId, Span};
/// use types::{Type, TypeKind};
///
/// # #[salsa::db]
/// # #[derive(Clone, Default)]
/// # struct Database { storage: salsa::Storage<Self> }
/// # #[salsa::db]
/// # impl salsa::Database for Database {}
/// let database = Database::default();
/// let span = Span::new(FileId::from_index(0), 0, 1);
/// let mut body = Body::new(Type::new(&database, TypeKind::None), span);
/// body.push_block(Terminator { kind: TerminatorKind::Return, span });
///
/// // A body that does not ask is left as it is.
/// let before = body.clone();
/// monomorphize::origins(&database, &mut body, &|_| false);
/// assert_eq!(body, before);
/// ```
pub fn origins<'db>(
    db: &'db dyn salsa::Database,
    body: &mut Body<'db>,
    in_library: &dyn Fn(File) -> bool,
) {
    for outlined in &mut body.outlined {
        origins(db, outlined, in_library);
    }
    for block in &mut body.blocks {
        let TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::FromLibrary),
            arguments,
            destination,
            target,
            ..
        } = &block.terminator.kind
        else {
            continue;
        };
        let given = match arguments.first() {
            Some(Argument::Borrow(place)) => callables::place_type(db, &body.locals, place),
            _ => None,
        };
        let answer = Constant {
            ty: Type::new(db, TypeKind::Primitive(Primitive::Bool)),
            value: ConstantValue::Bool(given.is_some_and(|ty| is_library_s(db, ty, in_library))),
        };
        block.statements.push(Statement {
            kind: StatementKind::Assign(
                destination.clone(),
                Rvalue::Use(Operand::Constant(answer)),
            ),
            span: block.terminator.span,
        });
        block.terminator.kind = TerminatorKind::Goto(*target);
    }
}

/// Whether calling a function of type `ty`, or the methods of a struct of that type, runs the
/// standard library's code alone.
///
/// A struct or function of the library's that is given a type, such as `CompoundModel2D[M]`, is
/// the library's only when that type is too, and a lambda only when what it reads is. What the type
/// does not tell counts as a program's: a [`Callable`](TypeKind::Callable) chosen when running, and
/// a struct that a lambda reads, which may hold one.
fn is_library_s<'db>(
    db: &'db dyn salsa::Database,
    ty: Type<'db>,
    in_library: &dyn Fn(File) -> bool,
) -> bool {
    let library_s = |ty: &Type<'db>| is_library_s(db, *ty, in_library);
    match ty.kind(db) {
        TypeKind::Function {
            item,
            type_arguments,
            captures,
            ..
        } => {
            in_library(item.file(db))
                && type_arguments.iter().all(library_s)
                && captures
                    .iter()
                    .all(|held| !matches!(held.kind(db), TypeKind::Struct(_)) && library_s(held))
        }
        TypeKind::Struct(nominal) => {
            in_library(nominal.file) && nominal.arguments.iter().all(library_s)
        }
        TypeKind::Tuple(parts) | TypeKind::Union(parts) => parts.iter().all(library_s),
        TypeKind::Array { element: part, .. } | TypeKind::Optional(part) => library_s(part),
        TypeKind::Primitive(_) | TypeKind::Str | TypeKind::None => true,
        _ => false,
    }
}
