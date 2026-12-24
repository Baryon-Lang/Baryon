//! Literal parameter types (decision 0067, amendment of 2026-12-05), end to end: a library file
//! of the test's own, under `<std>/`, defines `pick` three times, two overloads listing
//! literals for `method` and one taking any `str`, each returning a different type so the
//! annotations of the calls show which overload each took. A test's file is not a module a
//! program can import, so the calls are in the library file too. The rendered diagnostics are
//! compared in full.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks a package of `(path, text)` files and returns every diagnostic, rendered and joined
/// by blank lines. An empty string means the package is clean.
fn check(files: &[(&str, &str)]) -> String {
    let mut session = Session::new();
    for (path, text) in files {
        if let Err(error) = session.add_file(*path, *text) {
            return error.to_string();
        }
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The library file: `pick` with `method` listed as `"a"`, as `"b"` or `"c"`, or any `str`.
const LIBRARY: &str = r#"
def pick(x: f64, method: Literal["a"] = "a") -> f64:
    return x


def pick(x: f64, method: Literal["b", "c"]) -> int:
    return 2


def pick(x: f64, method: str) -> str:
    return method.copy()


def flag(on: Literal[True]) -> int:
    return 1


def flag(on: Literal[False]) -> str:
    return "off"
"#;

/// Checks [`LIBRARY`] followed by `calls`, more functions of the same file, beside an empty
/// program. A leading newline, which only lets a test start the calls on their own line, is
/// dropped.
fn check_with_library(calls: &str) -> String {
    let library = LIBRARY.strip_prefix('\n').unwrap_or(LIBRARY);
    let file = format!("{library}{calls}");
    check(&[
        ("<std>/literal_test.byn", &file),
        ("main.byn", "def main():\n    pass\n"),
    ])
}

/// A written literal takes the overload that lists it, a left-out argument the overload whose
/// default fills it, and a variable the overload with a plain `str`.
#[test]
fn a_literal_takes_the_overload_that_lists_it() {
    let calls = r#"

def calls():
    first: f64 = pick(1.0)
    listed: f64 = pick(1.0, "a")
    second: int = pick(1.0, "c")
    by_keyword: int = pick(1.0, method="b")
    name = "c"
    held: str = pick(1.0, name)
    on: int = flag(True)
    off: str = flag(False)
    print(first, listed, second, by_keyword, held, on, off)
"#;
    assert_eq!(check_with_library(calls), "");
}

/// A literal no overload lists is an error naming the listed values, although the plain `str`
/// overload would take it (point 4 of the amendment).
#[test]
fn a_literal_no_overload_lists_is_an_error() {
    let calls = r#"

def calls():
    print(pick(1.0, method="d"))
"#;
    assert_eq!(
        check_with_library(calls),
        "\
error: `\"d\"` is not a `method` that `pick` takes
  --> <std>/literal_test.byn:22:28
   |
22 |     print(pick(1.0, method=\"d\"))
   |                            ^^^ not one of the listed values
   = note: `method` takes \"a\", \"b\", \"c\""
    );
}

/// A program cannot name `Literal`: only the standard library writes it (point 1).
#[test]
fn a_program_cannot_write_literal() {
    let program = r#"
def pick(method: Literal["a"]) -> int:
    return 1


def main():
    print(pick("a"))
"#;
    assert_eq!(
        check(&[("main.byn", program.strip_prefix('\n').unwrap_or(program))]),
        "\
error: undefined name `Literal`
 --> main.byn:1:18
  |
1 | def pick(method: Literal[\"a\"]) -> int:
  |                  ^^^^^^^ not defined in this scope"
    );
}

/// Nor can it name `_carrying_product`, the step the library's `default_rng` is made of
/// (decision 0028, amendment of 2026-12-24).
#[test]
fn a_program_cannot_call_the_carrying_product() {
    let program = "\
def main():
    print(_carrying_product(u64(1), u64(2), u64(3)))
";
    assert_eq!(
        check(&[("main.byn", program)]),
        "\
error: undefined name `_carrying_product`
 --> main.byn:2:11
  |
2 |     print(_carrying_product(u64(1), u64(2), u64(3)))
  |           ^^^^^^^^^^^^^^^^^ not defined in this scope"
    );
}

/// A `Literal` lists literals, all of one type.
#[test]
fn a_literal_type_lists_literals_of_one_type() {
    let library = r#"
def mixed(method: Literal["a", 1]) -> int:
    return 1


def named(method: Literal[1.5]) -> int:
    return 1
"#;
    let program = "def main():\n    pass\n";
    assert_eq!(
        check(&[
            (
                "<std>/literal_test.byn",
                library.strip_prefix('\n').unwrap_or(library)
            ),
            ("main.byn", program)
        ]),
        "\
error: the values of a `Literal` are all of one type
 --> <std>/literal_test.byn:1:19
  |
1 | def mixed(method: Literal[\"a\", 1]) -> int:
  |                   ^^^^^^^^^^^^^^^ values of more than one type
  = note: for example `Literal[\"RK45\", \"DOP853\"]`

error: a `Literal` lists string, integer or `bool` literals
 --> <std>/literal_test.byn:5:27
  |
5 | def named(method: Literal[1.5]) -> int:
  |                           ^^^ not a literal
  = note: for example `Literal[\"RK45\", \"DOP853\"]`"
    );
}

/// Generic overloads that literals tell apart, with one fallback for a variable (card 83).
const GENERIC: &str = r#"
def twice[T: Number](x: T, method: Literal["a"] = "a") -> T:
    return x + x


def twice[T: Number](x: T, method: Literal["b", "c"]) -> int:
    return 2


def twice[T: Number](x: T, method: str) -> str:
    return method.copy()
"#;

/// A literal picks among generic overloads as among concrete ones, and a variable takes the
/// generic fallback.
#[test]
fn literals_separate_generic_overloads() {
    let calls = r#"

def calls():
    same: f64 = twice(1.5)
    whole: i64 = twice(3, "a")
    listed: int = twice(1.5, method="c")
    name = "b"
    held: str = twice(1.5, name)
    print(same, whole, listed, held)
"#;
    let library = GENERIC.strip_prefix('\n').unwrap_or(GENERIC);
    let file = format!("{library}{calls}");
    assert_eq!(
        check(&[
            ("<std>/literal_test.byn", &file),
            ("main.byn", "def main():\n    pass\n")
        ]),
        ""
    );
}

/// Two generic overloads may not list one literal for the same parameter.
#[test]
fn generic_overloads_list_each_literal_once() {
    let library = r#"
def twice[T: Number](x: T, method: Literal["a"] = "a") -> T:
    return x + x


def twice[T: Number](x: T, method: Literal["a", "b"]) -> int:
    return 2
"#;
    assert_eq!(
        check(&[
            (
                "<std>/literal_test.byn",
                library.strip_prefix('\n').unwrap_or(library)
            ),
            ("main.byn", "def main():\n    pass\n")
        ]),
        "\
error: `twice` lists `\"a\"` for `method`, as another overload does
 --> <std>/literal_test.byn:5:5
  |
5 | def twice[T: Number](x: T, method: Literal[\"a\", \"b\"]) -> int:
  |     ^^^^^ a literal listed twice
  = note: each literal picks one overload, so no two may list it"
    );
}
