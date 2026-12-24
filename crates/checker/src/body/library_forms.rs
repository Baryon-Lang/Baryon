//! The library functions with one name and several forms, each a function of its own in the library
//! (roadmap 1.7.111).
//!
//! `itertools.combinations(xs, 2)` gives pairs, as in Python, where a type names a tuple's length
//! and the call gives it as a value. When that value is written out, from 1 to 4, the call is one
//! of a function of the library with the length in its name, whose tuples have that many items. For
//! any other length, such as a variable, the library's plain function gives each choice as a
//! `list`.
//!
//! The functions Python calls with different numbers of arguments that change what a type parameter
//! stands for, such as a second iterable or a function, have one library function for each form
//! too, chosen by the arguments written ([`FORMS`]): a module has one generic function of a name.

use super::Body;
use super::calls::Arguments;
use database::{File, library_module};
use syntax::NodeId;

/// The functions of `itertools` whose results have the length of an argument: the name, the
/// argument's position, where it may be given without its name, and its name.
const SIZED: [(&str, Option<usize>, &str); 4] = [
    ("combinations", Some(1), "r"),
    ("combinations_with_replacement", Some(1), "r"),
    ("permutations", Some(1), "r"),
    ("product", None, "repeat"),
];

/// The functions with more than one form: the module, the name, how many arguments given in order
/// the form has at least, the keyword that also chooses it, and the library's function for it. The
/// first that fits is taken, so the longest forms stand first.
const FORMS: &[(&str, &str, usize, Option<&str>, &str)] = &[
    ("itertools", "product", 3, None, "_product_triples"),
    ("itertools", "product", 2, None, "_product_pairs"),
    ("itertools", "chain", 4, None, "_chain_4"),
    ("itertools", "chain", 3, None, "_chain_3"),
    ("itertools", "accumulate", 2, None, "_accumulate_by"),
    (
        "itertools",
        "accumulate",
        usize::MAX,
        Some("func"),
        "_accumulate_by",
    ),
    ("itertools", "islice", 3, None, "_islice_range"),
    (
        "itertools",
        "zip_longest",
        usize::MAX,
        Some("fillvalue"),
        "_zip_longest_filled",
    ),
    ("itertools", "groupby", 2, Some("key"), "_groupby_key"),
    ("functools", "reduce", 3, Some("initial"), "_reduce_from"),
    ("statistics", "fmean", 2, Some("weights"), "_fmean_weighted"),
    (
        "statistics",
        "harmonic_mean",
        2,
        Some("weights"),
        "_harmonic_mean_weighted",
    ),
    ("heapq", "nsmallest", 3, Some("key"), "_nsmallest_by"),
    ("heapq", "nlargest", 3, Some("key"), "_nlargest_by"),
    ("bisect", "bisect_left", usize::MAX, Some("key"), "_left_by"),
    (
        "bisect",
        "bisect_right",
        usize::MAX,
        Some("key"),
        "_right_by",
    ),
    ("bisect", "bisect", usize::MAX, Some("key"), "_right_by"),
    (
        "bisect",
        "insort_left",
        usize::MAX,
        Some("key"),
        "_insort_left_by",
    ),
    (
        "bisect",
        "insort_right",
        usize::MAX,
        Some("key"),
        "_insort_right_by",
    ),
    (
        "bisect",
        "insort",
        usize::MAX,
        Some("key"),
        "_insort_right_by",
    ),
];

impl Body<'_> {
    /// The function that a call of `name` in `file` with `arguments` calls: for one of
    /// [`SIZED`] with its length written out, `_combinations_2` for `combinations(xs, 2)`, and
    /// otherwise the one named.
    pub(super) fn sized_choices(
        &self,
        (file, name): (File, NodeId),
        arguments: &Arguments,
    ) -> (File, NodeId) {
        let source = file.source(self.db);
        let Some(module @ ("itertools" | "functools" | "statistics" | "heapq" | "bisect")) =
            library_module(source.name())
        else {
            return (file, name);
        };
        let called = self.db.parse(file).tree().text(name, source.text());
        (module == "itertools")
            .then(|| self.with_length(called, arguments))
            .flatten()
            .or_else(|| self.form((module, called), arguments))
            .and_then(|function| self.library_function(module, &function))
            .unwrap_or((file, name))
    }

    /// The library's function for a call of `called`, one of [`SIZED`], whose length is written
    /// out.
    fn with_length(&self, called: &str, arguments: &Arguments) -> Option<String> {
        let &(function, position, keyword) = SIZED.iter().find(|(name, ..)| *name == called)?;
        let length = position
            .and_then(|position| arguments.positional.get(position).copied())
            .or_else(|| self.keyword_value(arguments, keyword))?;
        let written = self.tree.text(length, self.text);
        matches!(written, "1" | "2" | "3" | "4").then(|| format!("_{function}_{written}"))
    }

    /// The library's function for the form, one of [`FORMS`], that a call of `called`, a module and
    /// the name of its function, with `arguments` has.
    fn form(&self, called: (&str, &str), arguments: &Arguments) -> Option<String> {
        let &(.., function) = FORMS.iter().find(|(module, name, count, keyword, _)| {
            (*module, *name) == called
                && (arguments.positional.len() >= *count
                    || keyword.is_some_and(|name| self.keyword_value(arguments, name).is_some()))
        })?;
        let starts = self.keyword_value(arguments, "initial").is_some();
        let function = match function {
            "_accumulate_by" if starts => "_accumulate_from",
            _ => function,
        };
        Some(function.to_owned())
    }
}
