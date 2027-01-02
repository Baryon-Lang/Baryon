//! Calls to the functions of the standard `math` module for real numbers (language reference,
//! "Math functions" in the arrays chapter; roadmap 1.13.1).
//!
//! Most take real numbers and return a float. An `f32` or `f64` argument keeps its type, so
//! `sqrt(x)` on an `f32` is an `f32`, as `numpy.sqrt` gives. An integer argument converts to
//! `f64`, as Python's `math.sqrt(2)` gives `1.4142135623730951`. A function of two or three
//! numbers, such as `pow(x, y)` or `fma(x, y, z)`, mixes them as `x ** y` does, except that
//! integers alone give an `f64`. Inside `def f[T: Float]`, an argument of type `T` makes the
//! call take and return `T`, so one generic function serves `f32` and `f64`. `floor`, `ceil`
//! and `trunc` return an `int`, as in Python, and `isnan`, `isinf` and `isfinite` a `bool`.
//!
//! Each function of one or two numbers also takes arrays, element by element, as `NumPy`'s
//! `np.sin` does (decision 0073): `sin(a)` of an `Array[f32, 1]` is an `Array[f32, 1]`, and
//! `hypot(a, b)` broadcasts its two arguments as `a + b` does. `fma` does not take arrays yet.
//!
//! Quantities are made plain numbers first, in the unit the function computes in, and its result
//! gets its unit back (decision 0078; `quantities/functions.rs`).
//!
//! The constants `pi`, `e`, `tau`, `inf` and `nan` are `f64`s with Python's values.
//!
//! `fsum`, the exactly rounded sum of a sequence, is the `exact_sums` module's, and `isclose` the
//! `nearness` module's. The functions of integers alone, such as `gcd`, and `prod` are functions of
//! the library's `<std>/math_integers.byn` (roadmap 1.7.122), called as any function is. So are those
//! that take a float apart, such as `frexp`, and the distances of points, `dist` and `hypot` of three
//! or four numbers, in `<std>/math_parts.byn` (roadmap 1.7.151).

use super::Body;
use super::calls::Arguments;
use super::numbers;
use crate::traits::Trait;
use syntax::NodeId;
use types::{Float, Integer, Primitive, Type, TypeKind};

/// The functions written in the library's `<std>/math_integers.byn`.
const INTEGERS: [&str; 7] = ["gcd", "lcm", "factorial", "comb", "perm", "isqrt", "prod"];

/// The library file of the functions of [`PARTS`], and of `hypot` of three or four numbers.
const PARTS_FILE: &str = "math_parts";

/// The functions written in [`PARTS_FILE`]: the parts of a float, and the distances of points.
const PARTS: [&str; 8] = [
    "frexp",
    "ldexp",
    "modf",
    "ulp",
    "nextafter",
    "remainder",
    "dist",
    "sumprod",
];

impl<'db> Body<'db> {
    /// A call of `math.<member>`, or of `member` imported from `math`. `None` when the member is
    /// not one this module checks, so the caller types it as unknown.
    pub(super) fn math(
        &mut self,
        node: NodeId,
        member: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        match member {
            "fsum" => return Some(self.fsum(node, arguments)),
            "isclose" => return Some(self.isclose(node, arguments)),
            name if INTEGERS.contains(&name) => {
                let (file, function) = self.library_function("math_integers", name)?;
                return Some(self.call_item(node, name, file, function, arguments));
            }
            name if PARTS.contains(&name)
                || name == "hypot" && matches!(arguments.positional.len(), 3 | 4) =>
            {
                let (file, function) = self.library_function(PARTS_FILE, name)?;
                return Some(self.call_item(node, name, file, function, arguments));
            }
            _ => {}
        }
        let (arities, result) = signature(member)?;
        // `pow(x, 0.5)` types its arguments as `x ** 0.5` does: a number literal takes the
        // other argument's type, so the call stays `f32` when `x` is.
        let types: Vec<Type<'db>> = match *arguments.positional.as_slice() {
            [base, exponent] if arguments.keywords.is_empty() => {
                let (base, exponent) = self.operands((base, exponent), None);
                vec![base, exponent]
            }
            [first, ref rest @ ..] if arguments.keywords.is_empty() => {
                let first = self.expression(first, None);
                let context = self.number_context(first);
                let mut types = vec![first];
                types.extend(
                    rest.iter()
                        .map(|&argument| self.expression(argument, context)),
                );
                types
            }
            _ => arguments
                .positional
                .iter()
                .chain(arguments.keywords.iter().map(|(_, value)| value))
                .map(|&argument| self.expression(argument, None))
                .collect(),
        };
        if !arguments.keywords.is_empty() || !arities.contains(&types.len()) {
            let message = match arities {
                [1] => format!("`{member}` takes one number"),
                [1, 2] => format!("`{member}` takes one or two numbers"),
                [2] if member == "hypot" => "`hypot` takes two to four numbers".to_owned(),
                [2] => format!("`{member}` takes two numbers"),
                _ => format!("`{member}` takes three numbers"),
            };
            let found = format!(
                "found {}",
                count(types.len(), !arguments.keywords.is_empty())
            );
            return Some(self.lowerer.error(node, &message, &found, None));
        }
        let positional = &arguments.positional;
        if let [argument] = *positional.as_slice()
            && let Some(ty) = self.angle_in((node, member), argument, types[0])
        {
            return Some(ty);
        }
        if let [argument] = *positional.as_slice()
            && let Some(ty) = self.sine_of_angle((node, member), (argument, types[0]))
        {
            return Some(ty);
        }
        let mut types = types;
        let unit = match self.math_units((node, member), positional, &mut types) {
            Ok(unit) => unit,
            Err(error) => return Some(error),
        };
        // A quantity rounded to a whole number keeps its unit, so it stays a float.
        let result = match result {
            Returns::Integer if unit.is_some() => Returns::Float,
            result => result,
        };
        if types.iter().any(|&ty| self.is_any_array(ty)) {
            let ty = self.array_math(node, member, result, &types, positional);
            return Some(self.with_unit(ty, unit));
        }
        let ty = self.math_element(node, member, result, &types, positional);
        Some(self.with_unit(ty, unit))
    }

    /// `member` of arrays, element by element (decision 0073): the element type is what
    /// `member` gives for one element of each argument, and the shape is the argument's, or
    /// for two arguments the shape they broadcast to, as for `+`. A `Fixed` array and an
    /// `Array` do not mix, as they do not in arithmetic.
    fn array_math(
        &mut self,
        node: NodeId,
        member: &str,
        result: Returns,
        types: &[Type<'db>],
        arguments: &[NodeId],
    ) -> Type<'db> {
        if types.len() > 2 {
            let message = format!("`{member}` does not take arrays yet");
            let hint = format!("call `{member}` on each element in a loop");
            return self
                .lowerer
                .error(node, &message, "an array argument", Some(&hint));
        }
        let elements: Vec<Type<'db>> = types
            .iter()
            .map(|&ty| match ty.kind(self.db) {
                TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. } => *element,
                _ => ty,
            })
            .collect();
        let element = self.math_element(node, member, result, &elements, arguments);
        if matches!(element.kind(self.db), TypeKind::Unknown) {
            return element;
        }
        if let [left, right] = *types {
            return self
                .array_operation(node, member, left, right, |_, _, _| element)
                .unwrap_or(element);
        }
        let kind = match types.first().map(|ty| ty.kind(self.db)) {
            Some(&TypeKind::Array { rank, .. }) => TypeKind::Array { element, rank },
            Some(TypeKind::Fixed { shape, .. }) => TypeKind::Fixed {
                element,
                shape: shape.clone(),
            },
            _ => return element,
        };
        Type::new(self.db, kind)
    }

    /// The type `member` gives for numbers of types `types`, the elements' types for a call on
    /// arrays, reporting arguments that are not real numbers or do not mix.
    fn math_element(
        &mut self,
        node: NodeId,
        member: &str,
        result: Returns,
        types: &[Type<'db>],
        arguments: &[NodeId],
    ) -> Type<'db> {
        if let Some(parameter) = self.float_parameter(member, types, arguments) {
            return match result {
                Returns::Float => parameter,
                Returns::Integer => Type::new(
                    self.db,
                    TypeKind::Primitive(Primitive::Integer(Integer::I64)),
                ),
                Returns::Bool => Type::new(self.db, TypeKind::Primitive(Primitive::Bool)),
            };
        }
        let mut mixed: Option<Primitive> = None;
        for (&ty, &argument) in types.iter().zip(arguments) {
            let primitive = match ty.kind(self.db) {
                TypeKind::Unknown => return ty,
                &TypeKind::Primitive(primitive @ (Primitive::Integer(_) | Primitive::Float(_))) => {
                    primitive
                }
                _ => {
                    let message = format!(
                        "`{member}` takes a real number, not `{}`",
                        ty.display(self.db)
                    );
                    let hint = match ty.kind(self.db) {
                        &TypeKind::OptionalArray(element) => {
                            Some(self.filling_note(argument, element))
                        }
                        TypeKind::Primitive(Primitive::Complex(_)) if COMPLEX.contains(&member) => {
                            Some(format!(
                                "`cmath` has it for complex numbers: `from cmath import {member}`"
                            ))
                        }
                        _ => None,
                    };
                    return self.lowerer.error(
                        argument,
                        &message,
                        "not an integer or a float",
                        hint.as_deref(),
                    );
                }
            };
            mixed = match mixed {
                None => Some(primitive),
                Some(before) => match numbers::common(before, primitive) {
                    Some(common) => Some(common),
                    None => return self.mixing_error(node, member, before, primitive),
                },
            };
        }
        let primitive = match (result, mixed) {
            (Returns::Integer, _) => Primitive::Integer(Integer::I64),
            (Returns::Bool, _) => Primitive::Bool,
            (Returns::Float, Some(Primitive::Float(float))) => Primitive::Float(float),
            (Returns::Float, _) => Primitive::Float(Float::F64),
        };
        Type::new(self.db, TypeKind::Primitive(primitive))
    }

    /// The type parameter `T` bounded by `Float` that every argument has, for a call such as
    /// `sqrt(x)` or `hypot(x, y)` inside `def f[T: Float]`, so one generic function serves `f32`
    /// and `f64` (language reference, "Generic functions": `Float` allows the `math`
    /// functions). `None` when no argument has such a type; an error type when one does and
    /// another argument has a different type, since `T` and `f64` do not mix.
    fn float_parameter(
        &mut self,
        member: &str,
        types: &[Type<'db>],
        arguments: &[NodeId],
    ) -> Option<Type<'db>> {
        let parameter = *types
            .iter()
            .find(|&&ty| self.trait_of(ty) == Some(Trait::Float))?;
        for (&ty, &argument) in types.iter().zip(arguments) {
            if ty != parameter && !matches!(ty.kind(self.db), TypeKind::Unknown) {
                let message = format!(
                    "`{member}` cannot mix `{}` and `{}`",
                    parameter.display(self.db),
                    ty.display(self.db)
                );
                let hint = format!("not a `{}`", parameter.display(self.db));
                return Some(self.lowerer.error(argument, &message, &hint, None));
            }
        }
        Some(parameter)
    }
}

/// The functions of `math` that `cmath` has for complex numbers and arrays of them.
const COMPLEX: [&str; 19] = [
    "acos", "acosh", "asin", "asinh", "atan", "atanh", "cos", "cosh", "exp", "isfinite", "isinf",
    "isnan", "log", "log10", "sin", "sinh", "sqrt", "tan", "tanh",
];

/// What a `math` function returns, before number mixing picks the float type.
#[derive(Clone, Copy)]
enum Returns {
    /// A float: the arguments' float type, or `f64` when every argument is an integer.
    Float,
    /// An `int`, for `floor`, `ceil` and `trunc`, as Python's are.
    Integer,
    /// A `bool`, for `isnan`, `isinf` and `isfinite`.
    Bool,
}

/// The numbers of arguments `member` of `math` takes and what it returns, or `None` when it is
/// not a function this module checks.
fn signature(member: &str) -> Option<(&'static [usize], Returns)> {
    Some(match member {
        "sqrt" | "cbrt" | "exp" | "exp2" | "expm1" | "log2" | "log10" | "log1p" | "sin" | "cos"
        | "tan" | "asin" | "acos" | "atan" | "sinh" | "cosh" | "tanh" | "asinh" | "acosh"
        | "atanh" | "erf" | "erfc" | "gamma" | "lgamma" | "fabs" | "degrees" | "radians" => {
            (&[1], Returns::Float)
        }
        "log" => (&[1, 2], Returns::Float),
        "pow" | "atan2" | "hypot" | "copysign" | "fmod" => (&[2], Returns::Float),
        "fma" => (&[3], Returns::Float),
        "floor" | "ceil" | "trunc" => (&[1], Returns::Integer),
        "isnan" | "isinf" | "isfinite" => (&[1], Returns::Bool),
        _ => return None,
    })
}

/// Whether `member` is one of the constants of `math` the compiler builds: `pi`, `e`, `tau`,
/// `inf` and `nan`, each an `f64` with Python's value.
pub(super) fn is_constant(member: &str) -> bool {
    matches!(member, "pi" | "e" | "tau" | "inf" | "nan")
}

/// "1 argument", "2 arguments", or "a keyword argument" when any argument was given by keyword,
/// which `math` functions do not take.
fn count(arguments: usize, keyword: bool) -> String {
    match (keyword, arguments) {
        (true, _) => "a keyword argument".to_owned(),
        (false, 1) => "1 argument".to_owned(),
        (false, count) => format!("{count} arguments"),
    }
}
