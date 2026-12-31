//! The import to write for a name that only lacks one (roadmap 1.14.46, 1.11.12).
//!
//! Code pasted from an example often comes without its first lines, and "undefined name `Path`"
//! does not say that the name exists. The note here is the line to add. A name that a program also
//! uses for a variable of its own, such as `product`, `count` or `date`, is left out: there the
//! import would be a wrong guess.

use crate::numpy_names::module_of;
use database::STANDARD_MODULES;

/// Names of the standard modules that nobody would give a variable, by module.
const NAMES: [(&str, &[&str]); 20] = [
    ("warnings", &["deprecated"]),
    ("collections", &["Counter", "defaultdict", "deque"]),
    ("pathlib", &["Path"]),
    ("datetime", &["timedelta"]),
    ("functools", &["reduce"]),
    (
        "itertools",
        &[
            "accumulate",
            "combinations",
            "islice",
            "pairwise",
            "permutations",
            "zip_longest",
        ],
    ),
    ("io", &["BytesIO", "StringIO"]),
    ("os", &["ErrorKind"]),
    ("random", &["default_rng"]),
    ("time", &["perf_counter", "sleep"]),
    ("bisect", &["bisect_left", "bisect_right"]),
    ("heapq", &["heapify", "heappop", "heappush"]),
    ("textwrap", &["dedent"]),
    ("statistics", &["stdev"]),
    ("integrate", &["quad", "simpson", "solve_ivp", "trapezoid"]),
    ("optimize", &["curve_fit", "minimize"]),
    ("interpolate", &["CubicSpline"]),
    ("astrobaryon.coordinates", &["EarthLocation", "SkyCoord"]),
    ("astrobaryon.table", &["Table"]),
    ("astrobaryon.time", &["Time"]),
];

/// The modules with a class or function of their own name, which is what a program means by
/// `glob("*.csv")` and `datetime.now()`, and those of the class's members that the module has too,
/// under which name it is the module that is meant.
const OF_THEIR_OWN_NAME: [(&str, &[&str]); 3] = [
    ("datetime", &["date", "datetime", "timedelta", "timezone"]),
    ("glob", &["glob", "iglob"]),
    (
        "bisect",
        &["bisect", "bisect_left", "bisect_right", "insort"],
    ),
];

/// The note for `name`, which nothing defines, when a standard module has it or is it. `member` is
/// what the program reads from it, `now` in `datetime.now()`.
///
/// Cost: a few comparisons, and only when a name has already failed to resolve.
pub(crate) fn import_note(name: &str, member: Option<&str>) -> Option<String> {
    let of_own_name = OF_THEIR_OWN_NAME.iter().any(|(module, members)| {
        *module == name && member.is_none_or(|member| !members.contains(&member))
    });
    let listed = NAMES
        .iter()
        .find(|(_, names)| names.contains(&name))
        .map(|&(module, _)| module);
    let module = if of_own_name { Some(name) } else { listed }
        .or_else(|| module_of(name).filter(|_| name != "e"));
    if let Some(module) = module {
        return Some(format!(
            "it is in `{module}`: import it first, `from {module} import {name}`"
        ));
    }
    let module = STANDARD_MODULES.iter().find(|module| **module == name)?;
    Some(format!("import it first: `import {module}`"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name that is one letter long is a variable the program forgot, not a constant.
    #[test]
    fn a_name_that_lacks_its_import_is_told_apart_from_a_variable() {
        assert_eq!(
            import_note("sqrt", None).as_deref(),
            Some("it is in `math`: import it first, `from math import sqrt`")
        );
        assert_eq!(
            import_note("stats", Some("median")).as_deref(),
            Some("import it first: `import stats`")
        );
        assert_eq!(import_note("e", None), None);
        assert_eq!(import_note("velocity", None), None);
    }

    /// `datetime` is the class in `datetime.now()` and `datetime(2027, 1, 8)`, and the module in
    /// `datetime.timedelta(days=1)`.
    #[test]
    fn a_module_with_a_class_of_its_name_is_told_apart_by_what_is_read() {
        let class = Some("it is in `datetime`: import it first, `from datetime import datetime`");
        assert_eq!(import_note("datetime", Some("now")).as_deref(), class);
        assert_eq!(import_note("datetime", None).as_deref(), class);
        assert_eq!(
            import_note("datetime", Some("timedelta")).as_deref(),
            Some("import it first: `import datetime`")
        );
    }

    /// Every module that a note names exists, so a renamed one fails here.
    #[test]
    fn the_modules_the_notes_name_exist() {
        for (module, _) in NAMES.iter().chain(&OF_THEIR_OWN_NAME) {
            assert!(STANDARD_MODULES.contains(module), "no module `{module}`");
        }
    }
}
