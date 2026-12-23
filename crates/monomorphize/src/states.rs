//! Reading a generic state in an instance (card 60, an amendment to decision 0065 point 1).
//!
//! Inside a body generic in `S: VectorSpace`, lowering writes `len(y)` as
//! [`Rvalue::Length`] and `y[i]` as a copy of `y` projected by one index, the forms it writes
//! for an `Array`. Once substitution has given `S` its instance's type, [`read_states`]
//! rewrites the two forms an `Array` instance does not already take:
//!
//! - For a `Fixed` state, `len(y)` becomes the constant length of its first dimension, as
//!   lowering writes `len` of a `Fixed` vector. Its elements are indexed as they are.
//! - For an `f64` state, `len(y)` becomes 1 and `y[i]` the number itself. The bounds check
//!   lowering wrote before the read stays, so `y[1]` on an `f64` panics as it would on an
//!   `Array` of length 1. The standard library's `y[i] = x` becomes `y = x` the same way.

use mir::{Body, Constant, Operand, Place, Projection, Rvalue, StatementKind};
use types::{Declared, Nominal, Type, TypeKind};

/// Rewrites every `len(y)` and `y[i]` in `body`, an instance [`instantiate`](crate::instantiate)
/// made, and its outlined bodies whose `y` this instance makes a `Fixed` vector or a number.
/// Lowering copies each element into a temporary and each length into a local at once, so only
/// those two assignments name a state that way. The state may be a local, or reached from one
/// through items of tuples, elements of lists, entries of dicts, the value of a `T | None` and
/// fields of structs, as `states[j][i]` reads element `i` of the `j`th state a `list[S]` holds and
/// `h.state[i]` element `i` of a `Holder[S]`'s field. `declared` gives a struct's field types, with
/// its type arguments substituted.
///
/// Cost: one pass over the body's statements.
///
/// # Example
///
/// A body that reads no state is left as it is.
///
/// ```
/// use mir::Body;
/// use source::{FileId, Span};
/// use types::{Declared, Float, Primitive, Type, TypeKind};
///
/// let database = salsa::DatabaseImpl::default();
/// let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
/// let mut body = Body::new(f64, Span::new(FileId::from_index(0), 0, 0));
/// monomorphize::read_states(&database, &mut body, &|_| Declared::Struct(Vec::new()));
/// assert!(body.blocks.is_empty());
/// ```
pub fn read_states<'db>(
    db: &'db dyn salsa::Database,
    body: &mut Body<'db>,
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
) {
    for outlined in &mut body.outlined {
        read_states(db, outlined, declared);
    }
    let types: Vec<Type<'db>> = body.locals.iter().map(|local| local.ty).collect();
    for block in &mut body.blocks {
        for statement in &mut block.statements {
            let StatementKind::Assign(destination, rvalue) = &mut statement.kind else {
                continue;
            };
            if number_element(db, &types, destination, declared) {
                destination.projections.pop();
            }
            match rvalue {
                Rvalue::Length(place, 0) => {
                    let ty = types[place.local.index()];
                    let Some(state) = projected(db, ty, &place.projections, declared) else {
                        continue;
                    };
                    let length = match state.kind(db) {
                        TypeKind::Primitive(_) => 1,
                        TypeKind::Fixed { shape, .. } => i128::from(shape.lengths()[0]),
                        _ => continue,
                    };
                    let ty = types[destination.local.index()];
                    *rvalue = Rvalue::Use(Operand::Constant(Constant::integer(ty, length)));
                }
                Rvalue::Use(Operand::Copy(place) | Operand::Move(place))
                    if number_element(db, &types, place, declared) =>
                {
                    place.projections.pop();
                }
                _ => {}
            }
        }
    }
}

/// Whether `place` is one element of a number: `y[i]` on an `f64` state.
fn number_element<'db>(
    db: &'db dyn salsa::Database,
    types: &[Type<'db>],
    place: &Place,
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
) -> bool {
    let Some((Projection::Index(indices), outer)) = place.projections.split_last() else {
        return false;
    };
    indices.len() == 1
        && projected(db, types[place.local.index()], outer, declared)
            .is_some_and(|ty| matches!(ty.kind(db), TypeKind::Primitive(_)))
}

/// The type of the part `projections` reach from a value of type `ty`, when every step is an
/// item of a tuple, an element of a list, an entry of a `dict`, the value of a `T | None` or a
/// field of a struct.
/// `None` for any other step, which never reaches a state's element read. Before the last
/// three were followed, `opt[0]` after `if opt is not None:` on a `Fixed` state built an
/// invalid LLVM address (roadmap 1.9.1034, Neon's issue #1429).
fn projected<'db>(
    db: &'db dyn salsa::Database,
    ty: Type<'db>,
    projections: &[Projection],
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
) -> Option<Type<'db>> {
    projections
        .iter()
        .try_fold(ty, |ty, projection| match (projection, ty.kind(db)) {
            (Projection::Field(field), TypeKind::Tuple(items)) => {
                items.get(usize::try_from(*field).ok()?).copied()
            }
            (Projection::Field(field), TypeKind::Struct(nominal)) => match declared(nominal) {
                Declared::Struct(fields) => fields.get(usize::try_from(*field).ok()?).copied(),
                Declared::Enum { .. } => None,
            },
            (Projection::Index(_), TypeKind::List(item)) => Some(*item),
            // A `dict` position names its entry, a `(key, value)` tuple.
            (Projection::Index(_), TypeKind::Dict { key, value }) => {
                Some(Type::new(db, TypeKind::Tuple(vec![*key, *value])))
            }
            (Projection::Value, TypeKind::Optional(value)) => Some(*value),
            _ => None,
        })
}
