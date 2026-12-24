//! What the compiler says to `NumPy`'s names in a program copied without its imports, and to the
//! names `Array` has none of (roadmap 1.14.46), end to end: the rendered diagnostics are compared
//! in full. The code the notes show is built and run in `build/quickstart_names.rs`.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The note of a program whose one line is `line`; every diagnostic when it has not one note.
fn note(line: &str) -> String {
    let found = check_one(&format!(
        "def main(a: Array[f64, 2]) -> None:\n    {line}\n"
    ));
    let notes: Vec<&str> = found
        .lines()
        .filter_map(|text| text.trim_start().strip_prefix("= note: "))
        .collect();
    match notes[..] {
        [one] => one.to_owned(),
        _ => found,
    }
}

/// Each name after `np.` gets the line that does its job, and not one about `np`.
#[test]
fn a_name_after_np_is_explained_where_it_is() {
    let pairs = [
        (
            "np.isnan(a)",
            "it is in `math` here: `from math import isnan`, then `isnan(...)`",
        ),
        (
            "x = 2.0 * np.pi",
            "it is in `math` here: `from math import pi`, then `pi`",
        ),
        (
            "np.median(a)",
            "it is in `stats` here: `from stats import median`, then `median(...)`",
        ),
        (
            "np.sum(a)",
            "arrays are built in, and this is a method of each: `a.sum(...)`",
        ),
        (
            "np.linalg.norm(a)",
            "the module is `linalg` here: `import linalg`, then `linalg.` for `np.linalg.`",
        ),
        ("np.float64(2)", "the type is `f64` here, built in"),
        (
            "numpy.array([1.0])",
            "arrays are built in, with no prefix: `Array([1.0, 2.0])`",
        ),
        (
            "print(a[np.newaxis, :])",
            "`None` adds a dimension, as `newaxis` does in NumPy: `a[:, None]`",
        ),
        (
            "numpy.loadtxt(\"x.txt\")",
            "arrays are built in, so `Array.` stands for `numpy.`: write `Array.loadtxt`, and the \
             compiler says so if Baryon does that another way (guide, \"Coming from NumPy\")",
        ),
    ];
    for (line, expected) in pairs {
        assert_eq!(note(line), expected, "{line}");
    }
}

/// A function or a module that only lacks its import gets the import.
#[test]
fn a_name_that_lacks_its_import_gets_it() {
    assert_eq!(
        check_one("def main() -> None:\n    print(sqrt(2.0), stats.mode)\n"),
        "\
error: undefined name `sqrt`
 --> main.byn:2:11
  |
2 |     print(sqrt(2.0), stats.mode)
  |           ^^^^ not defined in this scope
  = note: it is in `math`: import it first, `from math import sqrt`

error: undefined name `stats`
 --> main.byn:2:22
  |
2 |     print(sqrt(2.0), stats.mode)
  |                      ^^^^^ not defined in this scope
  = note: import it first: `import stats`"
    );
}

/// `NumPy`'s names that are read and not called, and `ravel`, whose old note led to a reshape that
/// a parameter does not take.
#[test]
fn names_array_has_none_of() {
    assert_eq!(
        check_one("def main() -> None:\n    y, x = Array.mgrid[0:3, 0:4]\n"),
        "\
error: `Array` has no `mgrid` to read
 --> main.byn:2:12
  |
2 |     y, x = Array.mgrid[0:3, 0:4]
  |            ^^^^^^^^^^^ not a value
  = note: `rows, columns = Array.indices((3, 4))` gives what `np.mgrid[0:3, 0:4]` does"
    );
    let pairs = [
        (
            "print(Array.pi)",
            "it is in `math`: `from math import pi`, then `pi`",
        ),
        (
            "print(Array.r_[a, a])",
            "join arrays with `Array.concatenate([a, b])`, and columns with \
             `Array.column_stack([a, b])`",
        ),
        (
            "print(Array.zeros)",
            "call it if it is a function: `Array.zeros(...)`",
        ),
        (
            "print(a.ravel())",
            "write `a.flatten()`, a copy of `a` as one row of numbers",
        ),
        (
            "x, y = Array.loadtxt(\"x.txt\", unpack=True)",
            "take each column from the table: `x = data[:, 0].copy()` after \
             `data = Array.loadtxt(path)`",
        ),
    ];
    for (line, expected) in pairs {
        assert_eq!(note(line), expected, "{line}");
    }
}

/// The names the resolver finds in `math` and in `stats`, and the methods it knows, are those the
/// type checker names for `Array.name(...)`: the two lists never drift apart.
#[test]
fn both_stages_know_the_same_names() {
    let names = "all any argmax argmin argsort astype clip copy cumprod cumsum dot max mean min \
                 nonzero prod reshape round std sum var ceil cos cosh degrees exp expm1 floor hypot \
                 isfinite isinf isnan log log10 log1p log2 radians sin sinh sqrt tan tanh average \
                 corrcoef cov histogram median percentile quantile";
    for name in names.split_whitespace() {
        let (resolved, checked) = (
            note(&format!("np.{name}(a)")),
            note(&format!("Array.{name}(a)")),
        );
        let place = |text: &str| text.split('`').nth(1).map(str::to_owned);
        assert_eq!(place(&resolved), place(&checked), "{name}: {resolved}");
    }
}
