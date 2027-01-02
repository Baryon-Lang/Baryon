//! What to write instead of a Python module or built-in that Baryon does not have.
//!
//! Most newcomers know Python, and the first line of their first program is often
//! `import numpy as np`. "No module named `numpy`" is true and no help: arrays are built in. The
//! notes here name what does the same job. A name is listed only while Baryon has something to
//! offer in its place, so adding the module or the built-in deletes its line.

use database::STANDARD_MODULES;

/// `SciPy`'s and `NumPy`'s modules that Baryon has under the last part of their names.
pub(crate) const SCIENTIFIC: [&str; 12] = [
    "constants",
    "fft",
    "integrate",
    "interpolate",
    "linalg",
    "ndimage",
    "optimize",
    "random",
    "signal",
    "signal.windows",
    "spatial",
    "special",
];

/// The note for `SciPy`'s sparse matrices.
const SPARSE: &str = "Baryon has no sparse matrices yet: `linalg.solve_banded` solves a matrix \
                      with few diagonals, and an `Array` holds all the numbers of any other";

/// The note for the pictures and signals that `SciPy` downloads.
const DATASETS: &str = "SciPy downloads these pictures and signals: open a file of your own, \
                        `from images import Image`, then `Image.open(path)`";

/// The errors Python has for a failed file operation, each an `OSError` with a `kind` here.
const FILE_ERRORS: [(&str, &str); 6] = [
    ("FileNotFoundError", "FILE_NOT_FOUND"),
    ("FileExistsError", "FILE_EXISTS"),
    ("PermissionError", "PERMISSION"),
    ("IsADirectoryError", "IS_A_DIRECTORY"),
    ("NotADirectoryError", "NOT_A_DIRECTORY"),
    ("TimeoutError", "TIMEOUT"),
];

/// The note for an import of the module `path`, which does not exist, when it is a Python module
/// whose job something in Baryon does.
///
/// Cost: a few comparisons, and only when an import has already failed.
pub(crate) fn module_note(path: &str) -> Option<String> {
    let (package, rest) = path.split_once('.').unwrap_or((path, ""));
    let note = match package {
        "numpy" | "scipy" if SCIENTIFIC.contains(&rest) => {
            return Some(format!("the module is `{rest}` here: `import {rest}`"));
        }
        "scipy" if rest == "stats" => {
            "the module is `stats` here, with NumPy's summaries and SciPy's distributions and tests: \
             `import stats`"
        }
        "numpy" if matches!(rest.split('.').next(), Some("ma" | "testing" | "lib")) => {
            let member = rest.split('.').next().unwrap_or(rest);
            return Some(format!(
                "arrays are built in, with no import: write `Array.{member}` where the program \
                 uses it, and the compiler says what does its job"
            ));
        }
        "numpy" if rest.split('.').next() == Some("polynomial") => {
            "`Polynomial` is in `interpolate` here: `from interpolate import Polynomial`"
        }
        "numpy" => {
            "arrays are built in, with no import: `Array([1.0, 2.0])` for `np.array([1.0, 2.0])`, \
             and `sin` and the like come from `math` (guide, \"Coming from NumPy\")"
        }
        "scipy" if rest == "sparse" || rest.starts_with("sparse.") => SPARSE,
        "sparse" => SPARSE,
        "scipy" if matches!(rest, "datasets" | "misc") => DATASETS,
        "datasets" => DATASETS,
        "scipy" => {
            "SciPy's modules are imported by their own names, such as `import optimize` or \
             `from integrate import quad`"
        }
        "pandas" => {
            "`DataFrame` is built in, with no import: `DataFrame.read_csv(path)` for \
             `pd.read_csv(path)` (guide, \"A worked analysis with DataFrame\")"
        }
        "matplotlib" if rest == "colors" => {
            "`byplot` takes a norm by its name: `import byplot as plt`, then \
             `ax.imshow(data, norm=\"log\", vmin=1, vmax=1000)` for `norm=LogNorm(1, 1000)`"
        }
        "matplotlib" => {
            "`byplot` draws with matplotlib's names: `import byplot as plt`, then \
             `ax = plt.axes()` and `ax.plot(x, y)` (reference, \"Plotting\")"
        }
        "astropy" | "astrobaryon" => return Some(astropy_note(rest)),
        "PIL" => {
            "the module is `images` here, with Pillow's names: `from images import Image, ImageOps`"
        }
        "skimage" => {
            "scikit-image's functions are in one module here, under their own names: \
             `from images.analysis import label, threshold_otsu`"
        }
        "h5py" => "the module is `h5by` here: `import h5by`",
        "typing" => {
            "types need no import: `list[f64]`, `dict[str, i64]`, `f64 | None` and `Callable` are \
             built in"
        }
        "dataclasses" => {
            "a class with the base `Struct` is a dataclass, with no decorator: \
             `class Star(Struct):`"
        }
        "abc" => "a class with the base `Protocol` lists the methods other classes must have",
        "copy" => "`.copy()` copies a value and everything in it, as `copy.deepcopy` does",
        "logging" => {
            "`warnings.warn` reports a problem and `print(text, file=sys.stderr)` writes a log line"
        }
        "multiprocessing" | "threading" | "concurrent" => {
            "`for i in prange(n):` runs a loop on every core (reference, \"Parallel and vector loops\")"
        }
        "decimal" => {
            "count money in whole cents, an `int`, and write it as `f\"{cents / 100:.2f}\"`"
        }
        "html" | "bs4" => {
            "`re.findall` finds the parts of a page: \
             `re.findall(r'href=\"([^\"]*)\"', page)` gives its links, after `import re`"
        }
        "requests" | "httpx" | "urllib3" => return Some(fetch_note()),
        "http" if rest == "client" => return Some(fetch_note()),
        "urllib" if matches!(rest, "request" | "error") => return Some(fetch_note()),
        "pickle" => {
            "`json.dump` keeps a value in a file and `json.load` reads it back, a class that names \
             `json.Record` too (reference, \"JSON\")"
        }
        "timeit" => {
            "`time.perf_counter()` before and after gives the time between, after `import time`"
        }
        "tkinter" => "`gui` puts buttons, text fields and pictures in a window: `import gui`",
        "pytest" | "unittest" => {
            "a test is a function marked `@test`, with no import, and `baryon test` runs them all"
        }
        _ => return None,
    };
    Some(note.to_owned())
}

/// The note for `import path` when `path` only holds standard modules and is none itself, as
/// `urllib` is: it names one of them.
///
/// Cost: one pass over the standard modules, and only when an import has already failed.
pub(crate) fn package_note(path: &str) -> Option<String> {
    let module = STANDARD_MODULES.iter().find(|module| {
        module
            .strip_prefix(path)
            .is_some_and(|rest| rest.starts_with('.'))
    })?;
    Some(format!(
        "`{path}` only holds other modules, so import the one you need: `import {module}`"
    ))
}

/// The note for a module that fetches pages, which the standard library cannot do yet (roadmap
/// 3.30): the program that does it in the meantime.
fn fetch_note() -> String {
    "nothing here fetches a page yet; the program `curl` does: \
     `subprocess.run([\"curl\", \"-fsS\", \"https://example.org\"], capture_output=True, text=True).stdout`, after \
     `import subprocess`"
        .to_owned()
}

/// The note for a module `AstroPy` has at `astropy.<rest>`.
fn astropy_note(rest: &str) -> String {
    if rest == "io" || rest.starts_with("io.fits") {
        return "the module is `fits` here: `import fits`".to_owned();
    }
    let same = format!("astrobaryon.{rest}");
    if STANDARD_MODULES.contains(&same.as_str()) {
        return format!("the module is `{same}` here");
    }
    "AstroPy's modules are in `astrobaryon`, such as `from astrobaryon import units as u` \
     (reference, \"Moving from AstroPy\")"
        .to_owned()
}

/// The note for `name`, read where nothing defines it, when it is a Python built-in whose job
/// something in Baryon does.
///
/// Cost: a few comparisons, and only when a name has already failed to resolve.
pub(crate) fn built_in_note(name: &str) -> Option<String> {
    if let Some((_, kind)) = FILE_ERRORS.iter().find(|(error, _)| *error == name) {
        return Some(format!(
            "catch `OSError` and look at its kind: `except OSError as error:`, then \
             `if error.kind == ErrorKind.{kind}:`, after `from os import ErrorKind`"
        ));
    }
    let note = match name {
        "IOError" => "it is `OSError` here, as in Python 3",
        "TypeError" | "NameError" | "ImportError" | "ModuleNotFoundError" => {
            "the compiler reports this mistake before the program runs, so there is nothing to \
             catch"
        }
        "ZeroDivisionError" => {
            "dividing a float by zero gives infinity or NaN, and dividing an integer with `//` \
             ends the program; test the divisor first"
        }
        "AssertionError" | "OverflowError" => {
            "this ends the program with a message here, and cannot be caught (reference, \
             \"Errors and panics\")"
        }
        "isinstance" => {
            "a variable has one type, known when the program is compiled; `match` tells the \
             members of a union of classes apart"
        }
        "getattr" | "setattr" | "hasattr" => {
            "a class's fields are known when the program is compiled: write `value.name`"
        }
        "super" => {
            "a class inherits from no other class (reference, \"Structs, enums and unions\")"
        }
        "dataclass" => "a class with the base `Struct` is a dataclass, with no decorator",
        "NotImplementedError" => {
            "a method that other classes must write is a line of a `Protocol`, \
             `def area(self) -> float: ...`, and needs no error (reference, \"Generics and traits\")"
        }
        "Abstract" | "ABC" | "abstractmethod" => {
            "a class with the base `Protocol` lists the methods other classes must have"
        }
        "asdict" => {
            "a class prints its fields, `print(star)`, and with the base `json.Record`, \
             `json.dumps(star)` writes them as JSON"
        }
        "field" => {
            "a field's default is made anew for each value, so it needs no `default_factory`: \
             `items: list[int] = []`"
        }
        "ClassVar" => {
            "a class has no variables of its own: a value every instance shares is a constant \
             above the class, `KIND: Final = \"star\"`"
        }
        "iter" => {
            "a `for` loop goes over a value, and a class with `__next__` gives its own values \
             (reference, \"Iterators\")"
        }
        "map" => "write a list comprehension: `[f(x) for x in values]`",
        "filter" => "write a list comprehension: `[x for x in values if keep(x)]`",
        "format" => "write it in an f-string: `f\"{value:.2f}\"`",
        "bytes" | "bytearray" => {
            "bytes are an `Array[u8, 1]`: `text.encode()` makes one, and `data.decode()` reads \
             text from one"
        }
        "np" | "numpy" => {
            "arrays are built in, with no prefix: `Array.zeros(3)` for `np.zeros(3)`, and `sin` \
             and the like come from `math` (guide, \"Coming from NumPy\")"
        }
        "pd" | "pandas" => {
            "`DataFrame` is built in, with no prefix: `DataFrame.read_csv(path)` for \
             `pd.read_csv(path)` (guide, \"A worked analysis with DataFrame\")"
        }
        "plt" => "import it first: `import byplot as plt`",
        "newaxis" => "`None` adds a dimension, as `newaxis` does in NumPy: `a[:, None]`",
        "id" => {
            "each value has one owner, so two names never show one array or list; `==` compares \
             what two hold"
        }
        "Series" => "a column is an array: `Array([1.0, 2.0])`",
        "read_csv" => "write `DataFrame.read_csv(path)`",
        "read_parquet" => "write `DataFrame.read_parquet(path)`",
        "to_datetime" | "date_range" => {
            "a date is a `datetime` of the module `datetime`: \
             `Array([datetime.fromisoformat(day) for day in days])`, or `when: datetime` in the \
             struct that `read_csv` reads"
        }
        "to_numeric" => "read each text as a number: `Array([float(text) for text in texts])`",
        "get_dummies" => "write one column for each value: `df.assign(is_x=df[\"b\"] == \"x\")`",
        "frozenset" => {
            "use a `set`: a function that takes one cannot change it, unless its parameter is \
             `InOut[set[T]]`"
        }
        "__name__" => {
            "a program always starts at `main`, so nothing needs to ask: `if __name__ == \
             \"__main__\": main()` is accepted as a file's last lines, in only that shape. Put \
             other code in `main`, which ends with `sys.exit(status)` to give a status"
        }
        "Value" => "what `json.loads` gives is a `json.Value`, after `import json`",
        "exit" | "quit" => "write `sys.exit()`, after `import sys`",
        _ => return None,
    };
    Some(note.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every module a note tells the reader to import exists, so a renamed module fails here
    /// and not in a newcomer's first program.
    #[test]
    fn the_modules_the_notes_name_exist() {
        let named = [
            "stats", "byplot", "h5by", "time", "fits", "os", "sys", "math", "re", "json", "gui",
        ];
        for module in SCIENTIFIC.iter().chain(&named) {
            assert!(STANDARD_MODULES.contains(module), "no module `{module}`");
        }
    }

    /// An `AstroPy` module Baryon has is named in full; any other gets the general note.
    #[test]
    fn an_astropy_module_is_named_where_it_is() {
        assert_eq!(
            module_note("astropy.coordinates").as_deref(),
            Some("the module is `astrobaryon.coordinates` here")
        );
        assert_eq!(
            module_note("astropy.io.fits").as_deref(),
            Some("the module is `fits` here: `import fits`")
        );
        assert!(module_note("astropy.wrong").is_some_and(|note| note.contains("Moving from")));
    }

    /// A module or a name nobody knows from Python gets no note.
    #[test]
    fn an_unknown_name_gets_no_note() {
        assert_eq!(module_note("physics.nbdy"), None);
        assert_eq!(built_in_note("velocity"), None);
    }
}
