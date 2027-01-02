//! What to write instead of a `NumPy` name that arrays do not have (roadmap 1.7.99).
//!
//! `NumPy`'s names are the ones a newcomer types first. Many are here under the same name; the
//! ones below do their job another way, and the error's note shows it. A name is listed only
//! while Baryon has something to offer in its place, so building the function or the method
//! deletes its name here, and a test compiles the code in every note.

/// Names, and the note each of them gets.
type Notes = [(&'static [&'static str], &'static str)];

/// The methods of an `Array` that `NumPy` also has as functions, `np.sum(a)`.
const METHODS: [&str; 21] = [
    "all", "any", "argmax", "argmin", "argsort", "astype", "clip", "copy", "cumprod", "cumsum",
    "dot", "max", "mean", "min", "nonzero", "prod", "reshape", "round", "std", "sum", "var",
];

/// The functions of `math` that take an array, under `NumPy`'s own names.
const MATH: [&str; 21] = [
    "ceil", "cos", "cosh", "degrees", "exp", "expm1", "floor", "hypot", "isfinite", "isinf",
    "isnan", "log", "log10", "log1p", "log2", "radians", "sin", "sinh", "sqrt", "tan", "tanh",
];

/// The functions of `stats`, under `NumPy`'s own names.
const STATS: [&str; 14] = [
    "average",
    "corrcoef",
    "cov",
    "histogram",
    "median",
    "nanmax",
    "nanmean",
    "nanmedian",
    "nanmin",
    "nanpercentile",
    "nanstd",
    "nansum",
    "percentile",
    "quantile",
];

/// `Array.name(...)`, for the functions that are neither methods nor in a module.
const FUNCTIONS: &Notes = &[
    (
        &["array", "asarray"],
        "an array is made from its values: `Array([1.0, 2.0])`",
    ),
    (
        &["empty", "empty_like"],
        "every new array is filled: `Array.zeros(3)`, or `Array.zeros(a.shape)` for one of \
         another's shape",
    ),
    (&["full"], "it is `fill` here: `Array.fill((2, 3), 7.5)`"),
    (&["diagonal"], "it is `diag` here: `Array.diag(m)`"),
    (
        &["conj", "conjugate"],
        "it is a method of an array of complex numbers: `z.conj()`",
    ),
    (&["amax"], "it is a method here: `a.max()`"),
    (&["amin"], "it is a method here: `a.min()`"),
    (
        &["ravel"],
        "write `a.flatten()`, a copy of `a` as one row of numbers",
    ),
    (
        &["expand_dims"],
        "index with `None`: `a[None, :]` is a row, and `a[:, None]` a column",
    ),
    (&["squeeze"], "index the dimension of length 1: `a[0, :]`"),
    (
        &["matmul"],
        "write `a @ b` for matrices, or `a.dot(b)` for two rank-1 arrays",
    ),
    (&["square"], "write `a ** 2`"),
    (&["abs", "absolute", "fabs"], "`abs` is built in: `abs(a)`"),
    (&["power"], "write `a ** b`"),
    (&["add"], "write `a + b`"),
    (&["subtract"], "write `a - b`"),
    (&["multiply"], "write `a * b`"),
    (&["divide"], "write `a / b`"),
    (&["mod", "remainder"], "write `a % b`"),
    (
        &["arcsin"],
        "it is `asin` of `math`: `from math import asin`, then `asin(a)`",
    ),
    (
        &["arccos"],
        "it is `acos` of `math`: `from math import acos`, then `acos(a)`",
    ),
    (
        &["arctan"],
        "it is `atan` of `math`: `from math import atan`, then `atan(a)`",
    ),
    (
        &["arctan2"],
        "it is `atan2` of `math`: `from math import atan2`, then `atan2(y, x)`",
    ),
    (&["logical_and"], "write `(a > 1.0) & (a < 2.0)`"),
    (&["logical_or"], "write `(a < 1.0) | (a > 2.0)`"),
    (&["logical_not"], "write `~mask`"),
    (&["take"], "index with the positions: `a[Array([0, 2])]`"),
    (
        &["compress", "extract"],
        "index with the mask: `a[a > 1.0]`",
    ),
    (&["transpose"], "write `m.T`"),
    (&["negative"], "write `-a`"),
    (
        &["deg2rad"],
        "it is `radians` of `math`: `from math import radians`, then `radians(a)`",
    ),
    (
        &["rad2deg"],
        "it is `degrees` of `math`: `from math import degrees`, then `degrees(a)`",
    ),
    (
        &["fromfunction"],
        "write the function's value for each row and column: \
         `Array([[10 * i + j for j in range(4)] for i in range(5)])`",
    ),
    (
        &["mgrid"],
        "`rows, columns = Array.indices((3, 4))` gives what `np.mgrid[0:3, 0:4]` does; with steps \
         such as `5j`, give two `Array.linspace(0.0, 1.0, 5)` to `Array.meshgrid(x, y, indexing=\"ij\")`",
    ),
    (
        &["ogrid"],
        "give two ranges a dimension each with `None`: `y[:, None]` and `x[None, :]`; a step `5j` \
         is `Array.linspace(0.0, 1.0, 5)`",
    ),
    (
        &["r_", "c_"],
        "join arrays with `Array.concatenate([a, b])`, and columns with \
         `Array.column_stack([a, b])`; `np.r_[0:1:5j]` is `Array.linspace(0.0, 1.0, 5)`",
    ),
    (
        &["block"],
        "join each row of blocks, then the rows: \
         `Array.vstack([Array.hstack([a, b]), Array.hstack([c, d])])`",
    ),
    (
        &["atleast_1d"],
        "a function takes a number or an array, not either: `Array([x])` holds the number `x`",
    ),
    (
        &["atleast_2d"],
        "index with `None`: `a[None, :]` is a row, and `a[:, None]` a column",
    ),
    (
        &["apply_along_axis"],
        "call the function on each row: `Array([f(m[i, :]) for i in range(m.shape[0])])`",
    ),
    (
        &["poly1d", "polynomial"],
        "`from interpolate import Polynomial`, whose coefficients start at the lowest power; of an \
         array `c` with the highest power first, `Array.polyval(c, x)` gives the values",
    ),
    (
        &["ma"],
        "choose the values that count with a mask, `a[a > 1.0]`, or mark the others NaN and use \
         `nanmean` and its kind from `stats`",
    ),
    (
        &["testing"],
        "write `assert Array.allclose(a, b)`, which stops the program when two arrays differ",
    ),
    (
        &["lib"],
        "a window over an array is a slice: `a[i:i + 3]`; its memory is not read in other shapes",
    ),
    (
        &["random"],
        "it is a module: `from random import default_rng`, then `default_rng(0).normal(0.0, 1.0, 3)`",
    ),
    (
        &["ix_"],
        "give each array a dimension of its own with `None`: `a[:, None] + b[None, :]`",
    ),
    (
        &["resize"],
        "give the new shape to a copy: `a.copy().reshape(2, 6)`",
    ),
    (&["flipud"], "write `m[::-1, :]`"),
    (&["fliplr"], "write `m[:, ::-1]`"),
    (
        &["genfromtxt"],
        "read a table of numbers with `Array.loadtxt(path)`",
    ),
    (
        &["trapz", "trapezoid"],
        "it is in `integrate`: `from integrate import trapezoid`, then `trapezoid(y, x)`",
    ),
];

/// `a.name`, read without a call.
const ATTRIBUTES: &Notes = &[
    (
        &["dtype"],
        "the element type is part of the array's type, which the compiler knows: it is in the \
         name `Array[f64, 1]`; `a.astype(f32)` converts",
    ),
    (
        &["length", "len"],
        "write `len(a)`, or `a.size` to count every dimension",
    ),
    (&["flat"], "write `a.reshape(a.size)`"),
    (
        &["values", "array"],
        "a column of a `DataFrame` is an array already: `df[\"price\"]`",
    ),
    (
        &["index"],
        "a column is an array, with no index: its positions are `range(len(a))`",
    ),
    (
        &["nbytes", "itemsize"],
        "work it out from the element type: an `f64` takes 8 bytes, so `a.size * 8`",
    ),
];

/// `a.name(...)`, the methods of `NumPy`'s arrays and of pandas's columns.
const ARRAY_CALLS: &Notes = &[
    (
        &["ravel"],
        "write `a.flatten()`, a copy of `a` as one row of numbers",
    ),
    (
        &["expand_dims"],
        "index with `None`: `a[None, :]` is a row, and `a[:, None]` a column",
    ),
    (&["item"], "read the element by its position: `a[0]`"),
    (&["squeeze"], "index the dimension of length 1: `a[0, :]`"),
    (&["repeat"], "it is a function here: `Array.repeat(a, 2)`"),
    (
        &["searchsorted"],
        "it is a function here: `Array.searchsorted(a, 0.5)`",
    ),
    (&["trace"], "it is a function here: `Array.trace(m)`"),
    (
        &["diagonal"],
        "it is a function here, `diag`: `Array.diag(m)`",
    ),
    (
        &["conj", "conjugate"],
        "only complex numbers have a conjugate that differs: leave the call out",
    ),
    (
        &["append"],
        "an array keeps its length; join two into a new one, `Array.concatenate([a, b])`, or \
         grow a list and make the array last: `Array(xs)`",
    ),
    (&["len", "count"], "write `len(a)`"),
    (&["ptp"], "write `a.max() - a.min()`"),
    (
        &["resize"],
        "an array keeps its size; for another shape make a new one: \
         `b = a.reshape(2, 6).copy()`",
    ),
    (
        &["view"],
        "two names cannot share one array's elements: pass `a` or a slice of it to a function, or \
         keep `a.copy()`",
    ),
    (
        &["swapaxes", "moveaxis"],
        "write the axes in their new order, `c.transpose(0, 2, 1)`, or `a.T` for a matrix",
    ),
    (&["take"], "index with the positions: `a[[0, 2]]`"),
    (
        &["map", "apply"],
        "call the function on the array, `sqrt(a)`, or on each element: \
         `Array([f(x) for x in a])`; `map` takes a dict for an array of whole numbers, `bool`s or \
         `str`",
    ),
    (&["tolist", "to_list"], "write `[x for x in a]`"),
    (&["abs"], "`abs` is built in: `abs(a)`"),
    (
        &["median", "quantile"],
        "it is in `stats`: `from stats import median, quantile`, then `median(a)`",
    ),
    (&["idxmax"], "it is `a.argmax()`"),
    (&["idxmin"], "it is `a.argmin()`"),
    (
        &["rolling"],
        "say what to work out for each window: `a.rolling(5).mean()`",
    ),
    (
        &["corr"],
        "it is in `stats`: `from stats import corrcoef`, then `corrcoef(a, b)`",
    ),
    (
        &["where"],
        "write `Array.where(a > 1.0, a, 0.0)`: `a` where the mask is true, `0.0` elsewhere",
    ),
    (
        &["mask"],
        "write `Array.where(a > 1.0, 0.0, a)`: `0.0` where the mask is true, `a` elsewhere",
    ),
    (&["size"], "it is a value, not a method: `a.size`"),
    (
        &["plot", "hist"],
        "draw it with `byplot`: `import byplot as plt`, `ax = plt.axes()`, then `ax.plot(x, a)` \
         or `ax.hist(a)`",
    ),
    (
        &["ewm"],
        "it stands before a reduction, in one expression: `a.ewm(span=10).mean()`",
    ),
    (
        &["to_numpy"],
        "a column is an array already: `df[\"price\"]`",
    ),
    (&["head"], "take a slice: `a[:5]`"),
    (&["tail"], "take a slice: `a[-5:]`"),
    (&["describe"], "describe the frame: `df.describe()`"),
    (
        &["value_counts"],
        "count a frame's column: `df.value_counts(\"name\")`",
    ),
    (
        &["expanding"],
        "a window as long as the column takes every row so far: \
         `a.rolling(len(a), min_periods=1).mean()`",
    ),
    (
        &["nlargest"],
        "sort and take the last elements: `Array.sort(a)[-3:]`",
    ),
    (
        &["nsmallest"],
        "sort and take the first elements: `Array.sort(a)[:3]`",
    ),
    (
        &["cov"],
        "it is in `stats`: `from stats import cov`, then `cov(a, b)`",
    ),
    (
        &["sort_values"],
        "sort the frame: `df.sort_values(\"price\")`",
    ),
    (
        &["isna", "isnull"],
        "write `a.isna()` for a column of floats or one that may hold `None`; nothing is missing \
         in any other, and `isnan(a)` takes an array of any rank",
    ),
    (
        &["notna", "notnull"],
        "write `a.notna()` for a column of floats or one that may hold `None`; nothing is \
         missing in any other, and `~isnan(a)` takes an array of any rank",
    ),
];

/// The note of `name` in `notes`.
fn listed(notes: &Notes, name: &str) -> Option<String> {
    let (_, note) = notes.iter().find(|(names, _)| names.contains(&name))?;
    Some((*note).to_owned())
}

/// The note for `Array.name(...)`, a function `Array` does not have, when it is one of
/// `NumPy`'s whose job something in Baryon does.
///
/// Cost: a few comparisons, and only when a call has already failed, as for each function here.
pub(super) fn function_note(name: &str) -> Option<String> {
    if METHODS.contains(&name) {
        return Some(format!("it is a method here: `a.{name}(...)`"));
    }
    for (module, names) in [("math", &MATH[..]), ("stats", &STATS[..])] {
        if names.contains(&name) {
            return Some(format!(
                "it is in `{module}`: `from {module} import {name}`, then `{name}(...)`"
            ));
        }
    }
    listed(FUNCTIONS, name)
}

/// The note for `Array.name` read without a call, as `np.pi` and `np.mgrid[0:3, 0:4]` are.
pub(super) fn member_note(name: &str) -> Option<String> {
    if ["e", "inf", "nan", "pi"].contains(&name) {
        return Some(format!(
            "it is in `math`: `from math import {name}`, then `{name}`"
        ));
    }
    if name == "newaxis" {
        return Some(
            "`None` adds a dimension, as `newaxis` does in NumPy: `a[:, None]`".to_owned(),
        );
    }
    function_note(name)
}

/// The note for the attribute `a.name`, which arrays do not have.
pub(super) fn attribute_note(name: &str) -> Option<String> {
    listed(ATTRIBUTES, name)
}

/// The note for the method `a.name(...)`, which arrays do not have.
pub(super) fn method_note(name: &str) -> Option<String> {
    listed(ARRAY_CALLS, name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No name is in two places, where the second note would never be seen.
    #[test]
    fn a_name_has_one_note() {
        for notes in [FUNCTIONS, ATTRIBUTES, ARRAY_CALLS] {
            let mut names: Vec<&str> = notes
                .iter()
                .flat_map(|(names, _)| *names)
                .copied()
                .collect();
            if std::ptr::eq(notes, FUNCTIONS) {
                names.extend(METHODS.iter().chain(&MATH).chain(&STATS));
            }
            let count = names.len();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), count);
        }
    }

    /// A function is found in its module, a method on the array, and an unknown name nowhere.
    #[test]
    fn a_function_is_named_where_it_is() {
        assert_eq!(
            function_note("exp").as_deref(),
            Some("it is in `math`: `from math import exp`, then `exp(...)`")
        );
        assert_eq!(
            function_note("sum").as_deref(),
            Some("it is a method here: `a.sum(...)`")
        );
        assert_eq!(function_note("velocity"), None);
    }
}
