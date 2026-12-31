//! Monomorphization: an instance of a generic function body at concrete types.
//!
//! Lowering builds one mid-level IR body per function, generic or not. Inside a generic body,
//! types may contain type parameters, such as `T` in `def scale[T: Number](x: T, k: T) -> T`.
//! An *instance* is a function and the types it is called with; this crate turns the generic body
//! into the instance's body by substituting each type parameter with its argument everywhere a
//! type appears: in every local, constant, conversion, aggregate, and the type arguments of every
//! call (decision 0018). Arithmetic on `T` needs little rewriting: once `T` is `f64`, `Multiply` on
//! two `f64` locals is primitive arithmetic. Once `T` is an integer, `+`, `-`, `*` and `-x` on it
//! gain the overflow check lowering writes for integers (decision 0030), and once it is an array
//! they become whole-array expressions. A call of a user trait's method, `body.energy()` on a
//! `T: Body`, becomes a direct call of the receiver type's own method in [`trait_calls`]
//! (decision 0031), so no trait call reaches the backend. Likewise `x.copy()` on a `T` that an
//! instance makes a struct with its own `copy` becomes a direct call of that method in
//! [`own_copies`] (roadmap 1.9.60).
//!
//! `sys._from_library(given)`, which only the standard library's files can ask, becomes `True` or
//! `False` in [`origins`]: whether calling what the instance received runs the library's code
//! alone (roadmap 4.2.9.21).
//!
//! The instance query runs [`instantiate`] and [`read_states`], which rewrites how a body generic
//! in `S: VectorSpace` reads its state once `S` is known, then drop elaboration and array
//! expansion, and marks the result [`Phase::Ready`](mir::Phase). The driver collects which
//! instances a program needs (roadmap 1.9.5): it starts from the functions that are not generic and
//! follows each call of a generic function at concrete types, since that needs both lowering and
//! this crate, and only an application crate may depend on two implementations.
//!
//! A method of a generic class, such as `Pair[T]`'s, is generic in the class's type parameters,
//! which come first in its instance's type arguments, then the method's own (roadmap 1.9.18).
//!
//! A `Callable` parameter is an implicit type parameter (decision 0026). When two of one
//! signature receive different functions, their shared `Callable` type names neither, so
//! [`instantiate`] gives each parameter's local, and each local copied from it, its function's
//! own type, and [`forward_callables`] gives each call that passes such a local on the type
//! argument of that function.
//!
//! A number literal in a generic body, `2` in `x * 2` for `T: Number`, keeps the value written
//! until substitution gives `T` a number type, then is written at that type: `2.0` for `f64`.
//!
//! A quantity given for a type parameter is its number in the instance, but each value of that
//! parameter the body prints is followed by its unit (the `units` module, roadmap 1.9.453).
//!
//! # Example
//!
//! ```
//! use mir::{BinaryOperator, Body, Local, LocalKind, Operand, Place, Rvalue, Statement,
//!     StatementKind, Terminator, TerminatorKind};
//! use source::{FileId, Span};
//! use types::{Float, Mode, Primitive, Type, TypeKind};
//!
//! # #[salsa::db]
//! # #[derive(Clone, Default)]
//! # struct Database { storage: salsa::Storage<Self> }
//! # #[salsa::db]
//! # impl salsa::Database for Database {}
//! # #[salsa::db]
//! # impl database::Db for Database {
//! #     fn parse(&self, _: database::File) -> &database::ParsedFile { unreachable!() }
//! #     fn resolve(&self, _: database::Package, _: database::File) -> &database::Resolution {
//! #         unreachable!()
//! #     }
//! # }
//! # fn type_parameter(database: &Database) -> Type<'_> {
//! #     let file = database::File::new(
//! #         database,
//! #         FileId::from_index(0),
//! #         source::SourceFile::new("a.byn", "T").unwrap(),
//! #     );
//! #     let mut builder = syntax::TreeBuilder::new(FileId::from_index(0));
//! #     builder.leaf(syntax::SyntaxKind::Name, syntax::Role::Root, 0, 1);
//! #     let name = builder.finish().root();
//! #     Type::new(database, TypeKind::Parameter { file, name })
//! # }
//! let database = Database::default();
//! let span = Span::new(FileId::from_index(0), 0, 1);
//! let t = type_parameter(&database); // `T` in `def square[T: Number](x: T) -> T`
//! let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
//!
//! // def square[T: Number](x: T) -> T: return x * x
//! let mut generic = Body::new(t, span);
//! let x = generic.push_local(t, LocalKind::Parameter { name: "x".into(), mode: Mode::Borrow }, span);
//! let entry = generic.push_block(Terminator { kind: TerminatorKind::Return, span });
//! generic.blocks[entry.index()].statements.push(Statement {
//!     kind: StatementKind::Assign(
//!         Local::RETURN.into(),
//!         Rvalue::Binary(BinaryOperator::Multiply, Operand::Copy(x.into()), Operand::Copy(x.into())),
//!     ),
//!     span,
//! });
//!
//! let instance = monomorphize::instantiate(&database, &generic, &[t], &[f64]);
//! assert!(instance.display(&database).to_string().starts_with("fn(_1: f64) -> f64 {"));
//! ```

mod callables;
mod copies;
mod defaults;
mod optionals;
mod origin;
mod overflow;
mod spread;
mod states;
mod substitution;
mod unions;
mod units;

pub use callables::forward_callables;
pub use copies::{CopyMethod, own_copies};
pub use defaults::{Defaulted, extra_defaults};
use mir::{
    Body, Callee, Elementwise, LocalKind, Operand, Projection, Rvalue, StatementKind,
    TerminatorKind,
};
pub use optionals::flatten_optionals;
pub use origin::origins;
use overflow::checked_arithmetic;
pub use states::read_states;
use substitution::Substitution;
use types::{Integer, Item, Primitive, Type, TypeKind};

/// The body of `generic` at concrete types: each of `parameters`, the function's type parameters
/// in order as its signature lists them, replaced by the argument at the same position in
/// `arguments`, in every type the body and its outlined `prange` bodies mention. The phase is
/// unchanged; drop elaboration and array expansion still follow.
///
/// A `Callable` parameter is an implicit type parameter (decision 0026): `parameters` may end
/// with one `Callable` type per `Callable` parameter, in the order the signature lists them, and
/// `arguments` with the function's own type that the instance received for each. A call of the
/// parameter then becomes a direct call of that function. Two `Callable` parameters of one
/// signature have the same type, so each parameter's local takes its own function's type
/// directly; the `Callable` type itself is replaced elsewhere in the body only when every
/// parameter of that type received the same function.
///
/// Cost: one visit of every type in the body. Types are interned, so a type that mentions no
/// parameter is returned as it is, and rebuilding one that does costs one intern per node.
///
/// # Panics
///
/// If `parameters` and `arguments` differ in length. The type checker infers one argument per
/// type parameter at every call, so a mismatch is a compiler bug.
#[must_use]
pub fn instantiate<'db>(
    db: &'db dyn salsa::Database,
    generic: &Body<'db>,
    parameters: &[Type<'db>],
    arguments: &[Type<'db>],
) -> Body<'db> {
    assert_eq!(
        parameters.len(),
        arguments.len(),
        "one type argument per type parameter"
    );
    // A `Callable` type that received two different functions names neither; it stays as it
    // is, and only the parameters' own locals learn which function each one holds.
    let (listed, replacing): (Vec<Type<'db>>, Vec<Type<'db>>) = parameters
        .iter()
        .zip(arguments)
        .filter(|&(&parameter, &argument)| {
            !matches!(parameter.kind(db), TypeKind::Callable { .. })
                || parameters
                    .iter()
                    .zip(arguments)
                    .all(|(&other, &received)| other != parameter || received == argument)
        })
        .map(|(&parameter, &argument)| (parameter, argument))
        .unzip();
    // A quantity type argument is kept whole for the calls this body makes, so their
    // instances can print its unit too; every other type holds its number (the `units` module).
    let erased: Vec<Type<'db>> = replacing
        .iter()
        .map(|&argument| units::erased(db, argument))
        .collect();
    let substitution = Substitution {
        db,
        parameters: &listed,
        arguments: &erased,
        kept: &replacing,
    };
    let mut body = generic.clone();
    let integers: Vec<(Type<'db>, Integer)> = parameters
        .iter()
        .zip(arguments)
        .filter_map(|(&parameter, argument)| match argument.kind(db) {
            TypeKind::Primitive(Primitive::Integer(integer)) => Some((parameter, *integer)),
            _ => None,
        })
        .collect();
    checked_arithmetic(db, &mut body, &integers);
    units::unit_texts(db, &mut body, &listed, &replacing);
    substitution.body(&mut body);
    callables::reopen(&substitution, generic, &mut body, true);
    spread::expand(db, &mut body);
    let received = parameters
        .iter()
        .zip(arguments)
        .filter(|(parameter, _)| matches!(parameter.kind(db), TypeKind::Callable { .. }))
        .map(|(_, &argument)| argument);
    callable_parameters(db, generic, &mut body, received);
    callables::copied(db, &mut body);
    callables::shared(db, &mut body);
    callables::displayed(db, &mut body);
    callables::read_by_lambdas(db, generic, &mut body);
    direct_calls(db, &mut body);
    whole_array_arithmetic(db, &mut body);
    body
}

/// Finds the method that implements a trait's method for a type (decision 0031): given the
/// trait's method and the receiver's type, the implementing method, the positions of the
/// embedded fields the receiver is reached through, outermost first, and the type arguments the
/// method is compiled at. `None` when the method is not a trait's. The application builds it
/// from the type checker, which knows which struct defines what.
pub type Implementation<'a, 'db> =
    dyn Fn(Item<'db>, Type<'db>) -> Option<(Item<'db>, Vec<u32>, Vec<Type<'db>>)> + 'a;

/// Turns each call of a trait's method in `body`, an instance's body after [`instantiate`],
/// into a direct call of the method that implements it for the receiver's type (decision
/// 0031), in `body` and its outlined `prange` bodies.
///
/// The type checker records a call `body.energy()` on a `T: Body` as calling `Body.energy` with
/// one type argument, `T`. Once `T` is `Particle`, `implementation` names `Particle.energy`,
/// and the call goes there directly, so the backend can inline it: a trait costs nothing at run
/// time. When the method comes from an embedded struct, the receiver steps into the embedded
/// fields, so `Ion` passes its `particle` as `self`. When `T` is a union of types that each
/// implement the trait (decision 0032), the call becomes a switch on the member the union
/// holds and one direct call per member, a branch rather than an indirect call.
///
/// Cost: one call of `implementation` per call in the body with one type argument, one per
/// member for a union receiver. `db` interns the `i64` type of a union's tag.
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
/// let none = Type::new(&database, TypeKind::None);
/// let mut body = Body::new(none, span);
/// body.push_block(Terminator { kind: TerminatorKind::Return, span });
///
/// // A body without trait calls is left as it is.
/// let before = body.clone();
/// monomorphize::trait_calls(&database, &mut body, &|_, _| None);
/// assert_eq!(body, before);
/// ```
pub fn trait_calls<'db>(
    db: &'db dyn salsa::Database,
    body: &mut Body<'db>,
    implementation: &Implementation<'_, 'db>,
) {
    for outlined in &mut body.outlined {
        trait_calls(db, outlined, implementation);
    }
    for index in 0..body.blocks.len() {
        let TerminatorKind::Call {
            callee:
                Callee::Function {
                    item,
                    type_arguments,
                },
            ..
        } = &body.blocks[index].terminator.kind
        else {
            continue;
        };
        // The receiver's type comes first; any after it are the method's own, such as the
        // function a `Callable` parameter is given, which the implementation's method takes
        // after its class's (roadmap 1.9.866: a call with them was left on the trait's stub).
        let (item, Some((receiver_type, own))) = (*item, type_arguments.split_first()) else {
            continue;
        };
        let own = own.to_vec();
        if let TypeKind::Union(members) = receiver_type.kind(db) {
            // Each member's method takes the method's own type arguments after its class's,
            // as a call on one struct does (roadmap 1.9.1210).
            unions::member_calls(db, body, index, (item, members, &own), implementation);
            continue;
        }
        let Some((method, path, method_arguments)) = implementation(item, *receiver_type) else {
            continue;
        };
        let TerminatorKind::Call {
            callee, arguments, ..
        } = &mut body.blocks[index].terminator.kind
        else {
            continue;
        };
        *callee = Callee::Function {
            item: method,
            type_arguments: method_arguments.into_iter().chain(own).collect(),
        };
        if let Some(receiver) = arguments.first_mut().and_then(unions::argument_place) {
            receiver
                .projections
                .extend(path.into_iter().map(Projection::Field));
        }
    }
}

/// The name lowering gives the hidden last parameter of a lambda, a tuple of the variables it
/// reads. No program can write it.
const READ_BY_LAMBDA: &str = "captured variables";

/// Gives each `Callable` parameter's local of `body`, in order, the type of the function it
/// `received`, so a call of it becomes a direct call of that function even when another
/// `Callable` parameter shares its signature. The `Callable` variables a lambda reads, which
/// `generic` declares in the tuple of its hidden parameter, take theirs in the same way.
fn callable_parameters<'db>(
    db: &'db dyn salsa::Database,
    generic: &Body<'db>,
    body: &mut Body<'db>,
    mut received: impl Iterator<Item = Type<'db>>,
) {
    for (declared, local) in generic.locals.iter().zip(&mut body.locals) {
        let LocalKind::Parameter { name, .. } = &local.kind else {
            continue;
        };
        match (declared.ty.kind(db), local.ty.kind(db)) {
            (TypeKind::Tuple(open), TypeKind::Tuple(items)) if name == READ_BY_LAMBDA => {
                let mut items = items.clone();
                for (position, ty) in open.iter().enumerate() {
                    if matches!(ty.kind(db), TypeKind::Callable { .. })
                        && let (Some(item), Some(function)) =
                            (items.get_mut(position), received.next())
                    {
                        *item = function;
                    }
                }
                local.ty = Type::new(db, TypeKind::Tuple(items));
            }
            (_, TypeKind::Callable { .. } | TypeKind::Function { .. }) => {
                if let Some(function) = received.next() {
                    local.ty = function;
                }
            }
            _ => {}
        }
    }
}

/// Turns arithmetic whose result is now an array into a whole-array expression, in `body` and
/// its outlined `prange` bodies. Under a `VectorSpace` bound, `state + h * k` on a type
/// parameter lowers to scalar operators; once `S` is `Fixed[f64, (3,)]` or an `Array`, array
/// expansion must loop over the elements, as it does for the same expression written on
/// arrays. A scalar operand, such as `h`, is a leaf that every element uses.
fn whole_array_arithmetic<'db>(db: &'db dyn salsa::Database, body: &mut Body<'db>) {
    for outlined in &mut body.outlined {
        whole_array_arithmetic(db, outlined);
    }
    for block in &mut body.blocks {
        for statement in &mut block.statements {
            let StatementKind::Assign(place, rvalue) = &mut statement.kind else {
                continue;
            };
            if !place.projections.is_empty() {
                continue;
            }
            let ty = body.locals[place.local.index()].ty;
            if !matches!(ty.kind(db), TypeKind::Fixed { .. } | TypeKind::Array { .. }) {
                continue;
            }
            let leaf = |operand: &Operand<'db>| Box::new(Elementwise::Leaf(operand.clone()));
            let tree = match rvalue {
                Rvalue::Binary(operator, left, right) => {
                    Elementwise::Binary(*operator, leaf(left), leaf(right))
                }
                Rvalue::Unary(operator, operand) => Elementwise::Unary(*operator, leaf(operand)),
                _ => continue,
            };
            *rvalue = Rvalue::Elementwise(Box::new(tree));
        }
    }
}

/// Turns each call of a local whose type is one function's own type into a direct call of that
/// function, in `body` and its outlined `prange` bodies. After substitution, a `Callable`
/// parameter holds the function this instance received (decision 0026); in any body, a local
/// written `f = sq` holds `sq`. Either way the call needs no function value and the backend can
/// inline it. [`instantiate`] calls this for generic instances; the driver calls it for every
/// other body, so `f = sq; f(2.0)` builds in `main` too (roadmap 1.9.43). A lambda that reads
/// variables is passed its own value, which holds them, as one more borrowed argument.
pub fn direct_calls<'db>(db: &'db dyn salsa::Database, body: &mut Body<'db>) {
    for outlined in &mut body.outlined {
        direct_calls(db, outlined);
    }
    for block in &mut body.blocks {
        let TerminatorKind::Call {
            callee, arguments, ..
        } = &mut block.terminator.kind
        else {
            continue;
        };
        let ty = match callee {
            Callee::Value(Operand::Copy(place) | Operand::Move(place)) => {
                match callables::place_type(db, &body.locals, place) {
                    Some(ty) => ty,
                    None => continue,
                }
            }
            // A local that holds a function reads as the function itself, a constant of its
            // type that takes no bytes.
            Callee::Value(Operand::Constant(constant)) => constant.ty,
            _ => continue,
        };
        // A generic function's instance, `residuals[Gaussian]`, calls that instance (decision
        // 0092).
        if let TypeKind::Function {
            item,
            type_arguments,
            callable,
            captures,
        } = ty.kind(db)
        {
            // A function that takes a `Callable` itself is compiled once per function it is
            // given here, as at a direct call (decisions 0026 and 0095): its written type
            // arguments come first, then the type of each argument its `Callable` parameters
            // receive, in parameter order.
            let received = callables::received(db, &body.locals, *callable, arguments);
            // A lambda's function also takes the variables it reads, which its value holds
            // (the decision 0026 amendment of 2026-12-23).
            if let (false, Callee::Value(Operand::Copy(place) | Operand::Move(place))) =
                (captures.is_empty(), &*callee)
            {
                arguments.push(mir::Argument::Borrow(place.clone()));
            }
            *callee = Callee::Function {
                item: *item,
                type_arguments: type_arguments.iter().copied().chain(received).collect(),
            };
        }
    }
}

#[cfg(test)]
mod tests;
