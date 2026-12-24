//! The type of a place, worked out from its local's type and its projections.

use mir::{Place, Projection};
use types::{Declared, Nominal, Primitive, Type, TypeKind};

/// What working out a place's type needs: the database, the body's locals and what each struct
/// declares.
pub(crate) struct Types<'a, 'db> {
    /// The database types are read from.
    pub(crate) db: &'db dyn salsa::Database,
    /// What each struct declares, with its type arguments substituted.
    pub(crate) declared: &'a dyn Fn(&Nominal<'db>) -> Declared<'db>,
}

impl<'db> Types<'_, 'db> {
    /// The type of the value at `place`, starting from `local`, the type of its local; `None` when
    /// a projection does not fit the type, which a type-checked body never contains. A view is
    /// an `Array` of the base's element type, one dimension per range or new axis.
    pub(crate) fn of(&self, local: Type<'db>, place: &Place) -> Option<Type<'db>> {
        let mut ty = local;
        for projection in &place.projections {
            ty = match (projection, ty.kind(self.db)) {
                (Projection::Field(position), TypeKind::Tuple(items)) => {
                    *items.get(*position as usize)?
                }
                // A complex number's real part, 0, or imaginary part, 1: a float as wide.
                (Projection::Field(0 | 1), TypeKind::Primitive(Primitive::Complex(complex))) => {
                    Type::new(
                        self.db,
                        TypeKind::Primitive(Primitive::Float(complex.part())),
                    )
                }
                (Projection::Field(position), TypeKind::Struct(nominal)) => {
                    match (self.declared)(nominal) {
                        Declared::Struct(fields) => *fields.get(*position as usize)?,
                        Declared::Enum { .. } => return None,
                    }
                }
                (
                    Projection::Index(_),
                    TypeKind::Array { element, .. }
                    | TypeKind::Fixed { element, .. }
                    | TypeKind::List(element),
                ) => *element,
                // An entry of a dict is its key and its value (roadmap 1.9.2070).
                (Projection::Index(_), TypeKind::Dict { key, value }) => {
                    Type::new(self.db, TypeKind::Tuple(vec![*key, *value]))
                }
                (
                    Projection::Slice(dimensions),
                    TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. },
                ) => {
                    let kept = dimensions
                        .iter()
                        .filter(|dimension| dimension.in_view())
                        .count();
                    let rank = u32::try_from(kept).ok()?;
                    Type::new(
                        self.db,
                        TypeKind::Array {
                            element: *element,
                            rank,
                        },
                    )
                }
                (
                    Projection::Transpose(order),
                    TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. },
                ) => Type::new(
                    self.db,
                    TypeKind::Array {
                        element: *element,
                        rank: u32::try_from(order.len()).ok()?,
                    },
                ),
                (
                    Projection::Reshape(lengths),
                    TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. },
                ) => Type::new(
                    self.db,
                    TypeKind::Array {
                        element: *element,
                        rank: u32::try_from(lengths.len()).ok()?,
                    },
                ),
                (Projection::Value, TypeKind::Optional(value)) => *value,
                (Projection::Error(position), TypeKind::Fallible { errors, .. }) => {
                    *errors.get(*position as usize)?
                }
                (Projection::Member(position), TypeKind::Union(members)) => {
                    *members.get(*position as usize)?
                }
                _ => return None,
            };
        }
        Some(ty)
    }

    /// What an array type is, for expansion: its element type and either its rank, for an
    /// `Array`, or its lengths, for a `Fixed`. `None` for any other type.
    pub(crate) fn array(&self, ty: Type<'db>) -> Option<(Type<'db>, Shape)> {
        match ty.kind(self.db) {
            TypeKind::Array { element, rank } => Some((*element, Shape::Runtime(*rank))),
            TypeKind::Fixed { element, shape } => {
                Some((*element, Shape::Fixed(shape.lengths().to_vec())))
            }
            _ => None,
        }
    }
}

/// The shape of an array operand as far as expansion needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    /// An `Array`: its rank; the lengths are read at run time.
    Runtime(u32),
    /// A `Fixed`: its lengths, known at compile time.
    Fixed(Vec<u64>),
}
