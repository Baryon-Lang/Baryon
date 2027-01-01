//! `.copy()` on a value whose type is a type parameter (roadmap 1.9.60, decision 0066, cards 51
//! and 70), through the type checker: what checks clean, and the call that fixes `T` to a type
//! with no copy.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001). The build tests in
//! `tests/build/parameter_copies.rs` run the copies.

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// `.copy()` on a `T`, bound or not, checks clean, and so does fixing `T` to each type a
/// generic function copies: copy types, `str`, lists, arrays, `dict`s, frames, and structs with
/// and without a `copy` of their own.
#[test]
fn copies_of_a_type_parameter_check_clean() {
    let program = r#"
class Tag(Struct):
    label: str

    def copy(self) -> Tag:
        return Tag(self.label.copy())


class Plain(Struct):
    x: f64
    names: list[str]


def same[T](x: T) -> T:
    return x.copy()


def scaled[T: Number](x: T) -> T:
    return x.copy() * 2


def last[T](xs: list[T]) -> T:
    return xs[len(xs) - 1].copy()


def main():
    print(same(1), same(2.5), same(True), same("a"), same([1, 2]), same(["a"]))
    print(same(Array([1.0, 2.0])), same(Tag("t")).label, scaled(3), last([1.5]))
    print(same({"a": [1]}), same(Plain(1.0, [])), same([[1, 2]]), same(Array(["a"])))
    print(same(DataFrame({"a": Array([1, 2])})), last([Plain(2.0, ["b"])]))
    print(last([([1.0], "a")]), same((1, 2)))
    name: str | None = "a"
    print(same(name))
"#;
    assert_eq!(check_one(program), "");
}

/// A call that fixes `T` to a type with no copy, a function, which has no `copy` method, or a value
/// that holds a file, is an error at the call, naming the type.
#[test]
fn types_a_type_parameter_cannot_copy_are_reported_at_the_call() {
    let program = r"
class Log(Struct):
    file: File


def last[T](xs: list[T]) -> T:
    return xs[len(xs) - 1].copy()


def same[T](x: T) -> T:
    return x.copy()


def double(x: f64) -> f64:
    return 2.0 * x


def main(log: Log):
    print(same(double)(1.0))
    kept = same(log)
";
    assert_eq!(
        check_one(program),
        "error: `same` calls `.copy()` on `T`, and `Callable[[f64], f64]` has no copy
  --> main.byn:18:11
   |
18 |     print(same(double)(1.0))
   |           ^^^^^^^^^^^^ a type with no copy
   = note: a type parameter can be copied when it is a copy type or has a `copy` method, as a \
`str`, a list, an array, a `dict`, a tuple and a struct have

error: `same` calls `.copy()` on `T`, and `Log` has no copy
  --> main.byn:19:12
   |
19 |     kept = same(log)
   |            ^^^^^^^^^ a type with no copy
   = note: a `File` cannot be copied, so neither can a value that holds one; keep it in one \
place, or build the second value yourself"
    );
}
