//! The number type two operands of an element-by-element operation meet in, when their arrays hold
//! different ones.

use types::{Complex, Float, Primitive, Type, TypeKind};

/// The type two operands of different number types meet in, as `NumPy` promotes them: a
/// complex type over a real one, a float over an integer, the wider of two of one kind. Lowering
/// converts a scalar to the expression's element type, so this matters where an array of
/// another element type meets it: `Array([1.0, 2.0]) + 0j` adds in `complex128`, and an
/// integer array plus `1.5` in `f64`. The left type when neither is a number.
pub(crate) fn common<'db>(
    db: &'db dyn salsa::Database,
    left: Type<'db>,
    right: Type<'db>,
) -> Type<'db> {
    let rank = |ty: Type<'db>| match ty.kind(db) {
        TypeKind::Primitive(Primitive::Complex(complex)) => Some((2, complex.part().bits())),
        TypeKind::Primitive(Primitive::Float(float)) => Some((1, float.bits())),
        TypeKind::Primitive(Primitive::Integer(integer)) => Some((0, integer.bits())),
        _ => None,
    };
    match (rank(left), rank(right)) {
        (Some(a), Some(b)) if b > a => right,
        _ => left,
    }
}

/// The type two operands are compared in: the one they [meet in](common), but with
/// 64-bit floats where one is a 32- or 64-bit integer, whose digits an `f32` cannot hold
/// (issue #3070). Lowering's own comparison of two single numbers follows the same rule.
pub(crate) fn comparison_type<'db>(
    db: &'db dyn salsa::Database,
    left: Type<'db>,
    right: Type<'db>,
) -> Type<'db> {
    let wide = |ty: Type<'db>| {
        matches!(
            ty.kind(db),
            TypeKind::Primitive(Primitive::Integer(integer)) if integer.bits() >= 32
        )
    };
    let common = common(db, left, right);
    let primitive = match *common.kind(db) {
        TypeKind::Primitive(Primitive::Float(_)) => Primitive::Float(Float::F64),
        TypeKind::Primitive(Primitive::Complex(_)) => Primitive::Complex(Complex::C128),
        _ => return common,
    };
    if wide(left) || wide(right) {
        Type::new(db, TypeKind::Primitive(primitive))
    } else {
        common
    }
}
