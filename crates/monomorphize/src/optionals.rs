//! `T | None` where an instance makes `T` a type that admits `None` itself, `int | None` or
//! `Wall | Side | None` (roadmap 1.7.20), or a union, `Wall | Side` (roadmap 1.7.29).
//!
//! Python has one `None`: `Optional[Optional[int]]` is `Optional[int]`. So substitution makes
//! such a `T | None` the type `T`. The generic body, though, was lowered with two levels: it
//! wraps a `T` into a `T | None` and steps into the [`Value`](mir::Projection::Value) of one to
//! read the `T`. [`flatten_optionals`] takes the outer level out of the body while its types still
//! say which level each step means: a wrap becomes the value itself, and a step inside is
//! dropped. A test, [`IsPresent`](mir::Rvalue::IsPresent), stays, and then asks the one level left.
//!
//! A union without `None` is treated the same way: `T | None` is then the union with `None` as its
//! last member, which holds the others with the tags and in the memory of `T`
//! ([`types::optional`]), so a value of either is read and written as the other where it is known
//! not to be `None`.

use mir::{
    Argument, Body, Callee, Constant, ConstantValue, Elementwise, Operand, Piece, Place,
    Projection, Rvalue, StatementKind, TerminatorKind,
};
use types::{Declared, Nominal, Type, TypeKind};

/// Rewrites `generic`, a body before [`instantiate`](crate::instantiate), and its outlined
/// bodies for an instance that gives `parameters` the types `arguments`: every value of type
/// `T | None`, where `T` becomes a type that admits `None` or a union, is held as
/// the `T` it wraps.
/// `declared` gives a struct's field types, with its type arguments substituted.
///
/// Cost: nothing when no argument admits `None` or is a union, and else one pass over the body.
///
/// # Example
///
/// A body whose arguments neither admit `None` nor are unions is left as it is.
///
/// ```
/// use mir::Body;
/// use source::{FileId, Span};
/// use types::{Declared, Type, TypeKind};
///
/// let database = salsa::DatabaseImpl::default();
/// let text = Type::new(&database, TypeKind::Str);
/// let mut body = Body::new(text, Span::new(FileId::from_index(0), 0, 0));
/// let before = body.clone();
/// let declared = |_: &_| Declared::Struct(Vec::new());
/// monomorphize::flatten_optionals(&database, &mut body, (&[], &[]), &declared);
/// assert_eq!(body, before);
/// ```
pub fn flatten_optionals<'db>(
    db: &'db dyn salsa::Database,
    generic: &mut Body<'db>,
    (parameters, arguments): (&[Type<'db>], &[Type<'db>]),
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
) {
    let flattened: Vec<(Type<'db>, Type<'db>)> = parameters
        .iter()
        .copied()
        .zip(arguments.iter().copied())
        .map(|(parameter, argument)| (parameter, argument, types::optional(db, argument)))
        .filter(|&(parameter, argument, optional)| {
            matches!(parameter.kind(db), TypeKind::Parameter { .. })
                && !matches!(optional.kind(db), TypeKind::Optional(value) if *value == argument)
        })
        .map(|(parameter, _, optional)| (parameter, optional))
        .collect();
    if !flattened.is_empty() {
        flatten(db, generic, &flattened, declared);
    }
}

/// [`flatten_optionals`] once `flattened`, each type parameter that admits `None` or is a
/// union with what its `T | None` is, is known not to be empty.
fn flatten<'db>(
    db: &'db dyn salsa::Database,
    body: &mut Body<'db>,
    flattened: &[(Type<'db>, Type<'db>)],
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
) {
    for outlined in &mut body.outlined {
        flatten(db, outlined, flattened, declared);
    }
    let locals: Vec<Type<'db>> = body.locals.iter().map(|local| local.ty).collect();
    let flattening = Flattening {
        db,
        flattened,
        declared,
        locals: &locals,
    };
    for block in &mut body.blocks {
        for statement in &mut block.statements {
            match &mut statement.kind {
                StatementKind::Assign(place, rvalue) => {
                    flattening.place(place);
                    flattening.rvalue(rvalue);
                }
                StatementKind::Accumulate { place, value, .. } => {
                    flattening.place(place);
                    flattening.operand(value);
                }
                StatementKind::Drop(place) => flattening.place(place),
            }
        }
        flattening.terminator(&mut block.terminator.kind);
    }
}

/// What one body's rewrite needs to know.
struct Flattening<'a, 'db> {
    /// The database types are interned in.
    db: &'db dyn salsa::Database,
    /// Each type parameter whose argument admits `None` or is a union, with what `T | None` is.
    flattened: &'a [(Type<'db>, Type<'db>)],
    /// A struct's field types, with its type arguments substituted.
    declared: &'a dyn Fn(&Nominal<'db>) -> Declared<'db>,
    /// The type of each local, as the generic body gives it.
    locals: &'a [Type<'db>],
}

impl<'db> Flattening<'_, 'db> {
    /// The argument of `T` when `ty` is a `T | None` that becomes the one level `T`.
    fn levels(&self, ty: Type<'db>) -> Option<Type<'db>> {
        let TypeKind::Optional(value) = ty.kind(self.db) else {
            return None;
        };
        self.flattened
            .iter()
            .find(|(parameter, _)| parameter == value)
            .map(|&(_, argument)| argument)
    }

    /// Drops each step of `place` into a `T | None` that becomes a `T`.
    fn place(&self, place: &mut Place) {
        let mut ty = self.locals.get(place.local.index()).copied();
        place.projections.retain(|projection| {
            let Some(base) = ty else {
                return true;
            };
            ty = self.step(base, projection);
            !matches!(projection, Projection::Value) || self.levels(base).is_none()
        });
    }

    /// The type of the part `projection` names in a value of type `ty`, or `None` where no
    /// `T | None` can follow: a member of a union names no type parameter (decision 0032), and
    /// neither does an error.
    fn step(&self, ty: Type<'db>, projection: &Projection) -> Option<Type<'db>> {
        match (projection, ty.kind(self.db)) {
            (Projection::Field(field), TypeKind::Tuple(items)) => {
                items.get(usize::try_from(*field).ok()?).copied()
            }
            (Projection::Field(field), TypeKind::Struct(nominal)) => {
                match (self.declared)(nominal) {
                    Declared::Struct(fields) => fields.get(usize::try_from(*field).ok()?).copied(),
                    Declared::Enum { .. } => None,
                }
            }
            (
                Projection::Index(_),
                TypeKind::List(element)
                | TypeKind::Array { element, .. }
                | TypeKind::Fixed { element, .. },
            ) => Some(*element),
            // A `dict` position names its entry, a `(key, value)` tuple.
            (Projection::Index(_), TypeKind::Dict { key, value }) => {
                Some(Type::new(self.db, TypeKind::Tuple(vec![*key, *value])))
            }
            // A view's elements are the array's.
            (
                Projection::Slice(_) | Projection::Transpose(_) | Projection::Reshape(_),
                TypeKind::Array { .. } | TypeKind::Fixed { .. },
            ) => Some(ty),
            (Projection::Value, TypeKind::Optional(value)) => Some(*value),
            _ => None,
        }
    }

    /// Flattens the places `rvalue` names, and makes a wrap into a `T | None` that becomes a `T`
    /// the value itself. The absent value of a union, which substitution cannot write as a
    /// constant of the union's type, is written as its member `None`.
    fn rvalue(&self, rvalue: &mut Rvalue<'db>) {
        match rvalue {
            Rvalue::Use(operand)
            | Rvalue::Unary(_, operand)
            | Rvalue::Convert(operand, _)
            | Rvalue::Reinterpret(operand, _) => {
                self.operand(operand);
            }
            Rvalue::Binary(_, left, right) | Rvalue::CheckedBinary(_, left, right) => {
                self.operand(left);
                self.operand(right);
            }
            Rvalue::Aggregate(_, operands)
            | Rvalue::NewArray(_, operands)
            | Rvalue::ZeroedArray(_, operands)
            | Rvalue::Reshaped(_, operands) => {
                for operand in operands {
                    self.operand(operand);
                }
            }
            Rvalue::Length(place, _)
            | Rvalue::Stride(place, _)
            | Rvalue::IsPresent(place)
            | Rvalue::ErrorIndex(place)
            | Rvalue::MemberIndex(place) => self.place(place),
            Rvalue::Elementwise(tree) => self.elementwise(tree),
            Rvalue::Format(pieces) => {
                for piece in pieces {
                    match piece {
                        Piece::Text(_) => {}
                        Piece::Value(place, _) | Piece::Repr(place) => self.place(place),
                        Piece::Formatted(place, spec) => {
                            self.place(place);
                            self.place(spec);
                        }
                    }
                }
            }
        }
        match rvalue {
            Rvalue::Aggregate(ty, operands) if self.levels(*ty).is_some() => {
                if let [operand] = operands.as_slice() {
                    *rvalue = Rvalue::Use(operand.clone());
                }
            }
            Rvalue::Use(Operand::Constant(Constant {
                ty,
                value: ConstantValue::None,
            })) => {
                if let Some(argument) = self.levels(*ty)
                    && matches!(argument.kind(self.db), TypeKind::Union(_))
                {
                    let none = Operand::Constant(Constant {
                        ty: Type::new(self.db, TypeKind::None),
                        value: ConstantValue::None,
                    });
                    *rvalue = Rvalue::Aggregate(argument, vec![none]);
                }
            }
            _ => {}
        }
    }

    /// Flattens the places in the leaves of a whole-array expression.
    fn elementwise(&self, tree: &mut Elementwise<'db>) {
        match tree {
            Elementwise::Leaf(operand) => self.operand(operand),
            Elementwise::Unary(_, operand) | Elementwise::Fused(operand, _) => {
                self.elementwise(operand);
            }
            Elementwise::Binary(_, left, right) => {
                self.elementwise(left);
                self.elementwise(right);
            }
            Elementwise::Call(call) => {
                if let Callee::Value(operand) = &mut call.callee {
                    self.operand(operand);
                }
                for argument in &mut call.arguments {
                    self.elementwise(argument);
                }
            }
        }
    }

    /// Flattens the place `operand` reads.
    fn operand(&self, operand: &mut Operand<'db>) {
        if let Operand::Copy(place) | Operand::Move(place) = operand {
            self.place(place);
        }
    }

    /// Flattens the places call arguments name.
    fn arguments(&self, arguments: &mut [Argument<'db>]) {
        for argument in arguments {
            match argument {
                Argument::Borrow(place) | Argument::InOut(place) | Argument::Spread(place) => {
                    self.place(place);
                }
                Argument::Owned(operand) => self.operand(operand),
            }
        }
    }

    /// Flattens the places a terminator names.
    fn terminator(&self, terminator: &mut TerminatorKind<'db>) {
        match terminator {
            TerminatorKind::Goto(_) | TerminatorKind::Return | TerminatorKind::Unreachable => {}
            TerminatorKind::Branch { condition, .. } => self.operand(condition),
            TerminatorKind::Switch { value, .. } => self.operand(value),
            TerminatorKind::Raise(error) => self.operand(error),
            TerminatorKind::Call {
                callee,
                arguments,
                destination,
                ..
            } => {
                if let Callee::Value(function) = callee {
                    self.operand(function);
                }
                self.arguments(arguments);
                self.place(destination);
            }
            TerminatorKind::Assert {
                condition, check, ..
            } => {
                self.operand(condition);
                for operand in check.operands_mut() {
                    self.operand(operand);
                }
            }
            TerminatorKind::ParallelFor {
                count,
                arguments,
                reductions,
                accumulations,
                ..
            } => {
                self.operand(count);
                self.arguments(arguments);
                for reduction in reductions {
                    self.place(&mut reduction.place);
                }
                for accumulation in accumulations {
                    self.place(accumulation);
                }
            }
        }
    }
}
