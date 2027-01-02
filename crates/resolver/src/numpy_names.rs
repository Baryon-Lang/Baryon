//! What to write for a `NumPy` name read through a prefix nothing imports, `np.isnan(a)`, and for
//! a function or a module that only lacks its import (roadmap 1.14.46).
//!
//! A program copied from Python without its first lines fails at every `np.`, and "undefined name
//! `np`" is true of each and helps with none. The note here is about the name after the dot. It
//! says where that name lives when it is not a function of `Array`; the type checker's own notes
//! take over once the program says `Array.`.

use crate::python_names::SCIENTIFIC;
use database::STANDARD_MODULES;

/// The functions of `math` that have `NumPy`'s names, with the constants last.
const MATH: [&str; 25] = [
    "ceil", "cos", "cosh", "degrees", "exp", "expm1", "floor", "hypot", "isfinite", "isinf",
    "isnan", "log", "log10", "log1p", "log2", "radians", "sin", "sinh", "sqrt", "tan", "tanh", "e",
    "inf", "nan", "pi",
];

/// How many of [`MATH`] are constants, which are read and not called.
const CONSTANTS: usize = 4;

/// The functions of `stats` that have `NumPy`'s names.
const STATS: [&str; 7] = [
    "average",
    "corrcoef",
    "cov",
    "histogram",
    "median",
    "percentile",
    "quantile",
];

/// The methods of an `Array` that `NumPy` also has as functions, `np.sum(a)`.
const METHODS: [&str; 21] = [
    "all", "any", "argmax", "argmin", "argsort", "astype", "clip", "copy", "cumprod", "cumsum",
    "dot", "max", "mean", "min", "nonzero", "prod", "reshape", "round", "std", "sum", "var",
];

/// `NumPy`'s names for the types of numbers, and Baryon's.
const TYPES: [(&str, &str); 16] = [
    ("float64", "f64"),
    ("float32", "f32"),
    ("int64", "i64"),
    ("int32", "i32"),
    ("int16", "i16"),
    ("int8", "i8"),
    ("uint8", "u8"),
    ("uint16", "u16"),
    ("uint32", "u32"),
    ("bool_", "bool"),
    ("bool", "bool"),
    ("complex64", "complex64"),
    ("complex128", "complex128"),
    ("complex", "complex128"),
    ("float", "f64"),
    ("int", "i64"),
];

/// The functions of `Array` that programs also import by name, `from numpy import linspace`.
const ARRAY: [&str; 20] = [
    "arange",
    "atleast_1d",
    "block",
    "column_stack",
    "concatenate",
    "diag",
    "diff",
    "eye",
    "hstack",
    "linspace",
    "loadtxt",
    "logspace",
    "meshgrid",
    "ones",
    "ones_like",
    "outer",
    "vstack",
    "where",
    "zeros",
    "zeros_like",
];

/// The note for `prefix.member` when `prefix` is `np` or `numpy` and nothing defines it; `None`
/// for another prefix, and without a member.
///
/// Cost: a few comparisons, and only when a name has already failed to resolve, as for
/// [`import_note`].
pub(crate) fn numpy_note(prefix: &str, member: Option<&str>) -> Option<String> {
    let member = member.filter(|_| prefix == "np" || prefix == "numpy")?;
    if let Some(module) = module_of(member) {
        let read = if is_constant(member) { "" } else { "(...)" };
        return Some(format!(
            "it is in `{module}` here: `from {module} import {member}`, then `{member}{read}`"
        ));
    }
    if METHODS.contains(&member) {
        return Some(format!(
            "arrays are built in, and this is a method of each: `a.{member}(...)`"
        ));
    }
    if SCIENTIFIC.contains(&member) {
        return Some(format!(
            "the module is `{member}` here: `import {member}`, then `{member}.` for \
             `{prefix}.{member}.`"
        ));
    }
    if let Some((_, own)) = TYPES.iter().find(|(name, _)| *name == member) {
        return Some(format!("the type is `{own}` here, built in"));
    }
    Some(match member {
        "array" | "asarray" => {
            "arrays are built in, with no prefix: `Array([1.0, 2.0])`".to_owned()
        }
        "ndarray" => "the type is `Array[f64, 1]`: its elements' type and its number of dimensions"
            .to_owned(),
        "abs" | "absolute" => "it is built in, with no prefix: `abs(a)`".to_owned(),
        "trapezoid" | "trapz" => "it is in `integrate` here: `from integrate import trapezoid`, \
                                  then `trapezoid(y, x)`"
            .to_owned(),
        "newaxis" => "`None` adds a dimension, as `newaxis` does in NumPy: `a[:, None]`".to_owned(),
        _ => format!(
            "arrays are built in, so `Array.` stands for `{prefix}.`: write `Array.{member}`, and \
             the compiler says so if Baryon does that another way (guide, \"Coming from NumPy\")"
        ),
    })
}

/// The note for `name`, which nothing defines, when a standard module has it or is it, or when it
/// is a function of `Array` or pandas's `crosstab`.
pub(crate) fn import_note(name: &str) -> Option<String> {
    if let Some(module) = module_of(name).filter(|_| name != "e") {
        return Some(format!(
            "it is in `{module}`: import it first, `from {module} import {name}`"
        ));
    }
    match name {
        "array" => return Some("NumPy's `array` is `Array` here: `Array([1.0, 2.0])`".to_owned()),
        "full" => {
            return Some("NumPy's `full` is `fill` here: `Array.fill((2, 3), 7.5)`".to_owned());
        }
        "crosstab" => {
            return Some(
                "count the rows of each pair: `df.groupby([\"a\", \"b\"]).size()`, one row for \
                 each pair"
                    .to_owned(),
            );
        }
        _ if ARRAY.contains(&name) => {
            return Some(format!(
                "NumPy's `{name}` is a function of `Array`: `Array.{name}(...)`"
            ));
        }
        _ => {}
    }
    let module = STANDARD_MODULES.iter().find(|module| **module == name)?;
    Some(format!("import it first: `import {module}`"))
}

/// The module that has `name`, `math` or `stats`.
fn module_of(name: &str) -> Option<&'static str> {
    if MATH.contains(&name) {
        return Some("math");
    }
    STATS.contains(&name).then_some("stats")
}

/// Whether `name` is one of the constants of `math`.
fn is_constant(name: &str) -> bool {
    MATH[MATH.len() - CONSTANTS..].contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The note says where the name after the dot lives, whichever of the two prefixes is written.
    #[test]
    fn a_member_is_named_where_it_is() {
        assert_eq!(
            numpy_note("np", Some("isnan")).as_deref(),
            Some("it is in `math` here: `from math import isnan`, then `isnan(...)`")
        );
        assert_eq!(
            numpy_note("numpy", Some("pi")).as_deref(),
            Some("it is in `math` here: `from math import pi`, then `pi`")
        );
        assert_eq!(numpy_note("np", None), None);
        assert_eq!(numpy_note("pd", Some("isnan")), None);
    }

    /// A name that is one letter long is a variable the program forgot, not a constant.
    #[test]
    fn a_name_that_lacks_its_import_is_told_apart_from_a_variable() {
        assert_eq!(
            import_note("sqrt").as_deref(),
            Some("it is in `math`: import it first, `from math import sqrt`")
        );
        assert_eq!(
            import_note("stats").as_deref(),
            Some("import it first: `import stats`")
        );
        assert_eq!(
            import_note("linspace").as_deref(),
            Some("NumPy's `linspace` is a function of `Array`: `Array.linspace(...)`")
        );
        assert_eq!(import_note("e"), None);
        assert_eq!(import_note("velocity"), None);
    }
}
