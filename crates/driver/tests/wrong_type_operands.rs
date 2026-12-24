//! Values of the wrong type given to an operator, an index or a built-in, end to end through
//! the type checker: found by the pre-tag re-scans as R36 to R40 (roadmap 1.9.423 to 1.9.427).
//! Python raises `TypeError` for most of these at run time, or answers `False` for a comparison
//! that can never hold; before, each passed the checker and stopped in a later stage with a
//! message about the compiler instead of the program, or built and answered wrong.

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

/// The declarations the programs below share, then `main` with `statement` in it. The
/// statement sits on line 18.
fn program(statement: &str) -> String {
    format!(
        r#"
class Color(Enum):
    RED = 1
    GREEN = 2


class P(Struct, Copy):
    x: int


def main() -> None:
    red = Color.RED
    xs = [1, 2, 3]
    names = [f"a{{1}}"]
    d = {{"a": 1}}
    p = P(1)
    t = (1, 2)
    maybe: i64 | None = None
    {statement}
"#
    )
}

/// An enum member compared with a value of another type is an error, for `==` and `!=` as for
/// ordering: Python answers `False` for `==`, which hides the mistake (roadmap 1.9.424).
#[test]
fn an_enum_compared_with_another_type_is_reported() {
    assert_eq!(
        check_one(&program("print(red == 0.0)")),
        "\
error: `==` cannot compare `Color` and `f64`
  --> main.byn:18:14
   |
18 |     print(red == 0.0)
   |              ^^^^^^^ different types
   = note: an enum member equals only a member of its own enum"
    );
    for statement in [
        "print(red != 1)",
        "print(red < None)",
        "print(red == maybe)",
    ] {
        let report = check_one(&program(statement));
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
    assert!(
        check_one(&program("print(red < Color.GREEN)"))
            .starts_with("error: `<` cannot order `Color` values")
    );
}

/// `in` on a list compares in the type both sides convert to, as `==` does; a value that can
/// never equal an element is an error (roadmap 1.9.423).
#[test]
fn a_list_search_that_can_never_match_is_reported() {
    assert_eq!(
        check_one(&program("print(\"1\" in xs)")),
        "\
error: `in` cannot find a `str` in a `list[i64]`
  --> main.byn:18:14
   |
18 |     print(\"1\" in xs)
   |              ^^^^^^ never equal"
    );
    assert!(
        check_one(&program("print(red in xs)"))
            .starts_with("error: `in` cannot find a `Color` in a `list[i64]`")
    );
}

/// An enum member, a struct, a tuple or a dict is no index or slice bound (roadmap 1.9.426).
#[test]
fn a_value_that_is_not_an_integer_cannot_index_or_bound_a_slice() {
    assert_eq!(
        check_one(&program("print(xs[red])")),
        "\
error: an index must be an integer, found `Color`
  --> main.byn:18:14
   |
18 |     print(xs[red])
   |              ^^^ not an integer"
    );
    for statement in ["print(xs[1:p])", "print(xs[:t])", "print(names[d])"] {
        let report = check_one(&program(statement));
        assert!(
            report.starts_with("error: an index must be an integer"),
            "{statement}: {report}"
        );
    }
}

/// The list methods of roadmap 1.7.54 refuse a wrong position, value or sequence at the check, and
/// say what to write.
#[test]
fn list_edits_name_what_they_refuse() {
    for (statement, header) in [
        (
            "xs.insert(1.5, 2)",
            "error: an index must be an integer, found `f64`",
        ),
        (
            "xs.pop([0])",
            "error: an index must be an integer, found `list[i64]`",
        ),
        ("xs.insert(0, \"a\")", "error: expected `i64`, found `str`"),
        (
            "xs.insert(1)",
            "error: `list.insert` takes an index and a value",
        ),
        (
            "xs.insert(index=0, value=1)",
            "error: `list.insert` takes no keyword arguments",
        ),
        ("xs.clear(1)", "error: `list.clear` takes no arguments"),
        ("xs.remove()", "error: `list.remove` takes one value"),
        (
            "xs.remove(\"a\")",
            "error: `remove` cannot find a `str` in a `list[i64]`",
        ),
        (
            "xs.index()",
            "error: `list.index` takes a value, and where to start and stop",
        ),
        (
            "xs.index(1, 0.5)",
            "error: an index must be an integer, found `f64`",
        ),
        (
            "for x in xs:\n        xs.remove(x)",
            "error: `xs` cannot be changed while a loop goes over it",
        ),
        (
            "for x in xs:\n        xs.insert(0, x)",
            "error: `xs` cannot be changed while a loop goes over it",
        ),
    ] {
        let report = check_one(&program(statement));
        assert!(report.starts_with(header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
}

/// Built-ins and operators given a value of a type they cannot take are errors at the call
/// (roadmap 1.9.425).
#[test]
fn a_built_in_or_operator_given_the_wrong_type_is_reported() {
    assert_eq!(
        check_one(&program("print(abs(\"text\"))")),
        "\
error: a value of type `str` has no absolute value
  --> main.byn:18:15
   |
18 |     print(abs(\"text\"))
   |               ^^^^^^ not a number"
    );
    for (statement, header) in [
        (
            "print(round([1]))",
            "error: `round` takes a number, found `list[i64]`",
        ),
        (
            "print(len(red))",
            "error: a value of type `Color` has no length",
        ),
        ("print(p + 1)", "error: `+` cannot combine `P` and `i64`"),
        (
            "print(xs - xs)",
            "error: `-` cannot combine `list[i64]` and `list[i64]`",
        ),
        (
            "print(list(5))",
            "error: `list` needs a sequence, found `i64`",
        ),
        // These checked clean and stopped the build (roadmap 1.9.2074).
        ("print(dict(5))", "error: `dict` of `i64` is not built yet"),
        (
            "print(max(p))",
            "error: `max` of one value needs a sequence, found `P`",
        ),
        (
            "print(int(p))",
            "error: a value of type `P` cannot be converted to `int`",
        ),
        (
            "for c in red:\n        print(c)",
            "error: a value of type `Color` cannot be looped",
        ),
        (
            "print(f\"{xs:>5}\")",
            "error: a value of type `list[i64]` takes no format",
        ),
    ] {
        let report = check_one(&program(statement));
        assert!(report.starts_with(header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
}

/// The same operators and built-ins on the types they take still check clean.
#[test]
fn the_right_types_still_check_clean() {
    for statement in [
        "print(red == Color.GREEN, red != Color.RED)",
        "print(1.0 in xs, 2 in xs, \"a1\" in names)",
        "print(xs.pop())",
        "print(xs[t[0]], xs[1:t[1]])",
        "print(abs(-1), round(1.5), len(d), max(xs))",
        "print(xs + xs, xs * 2, t + t, f\"{red}\")",
        "print(maybe == None, xs == xs)",
        "print(list(d), sorted(d.items()), len(sorted([[1], [2, 3]], key=len)))",
        "[(1, 2)].sort()",
    ] {
        assert_eq!(check_one(&program(statement)), "", "{statement}");
    }
}

/// Unpacking a list whose elements own memory moves it, as unpacking a tuple does; one of
/// numbers is only read (roadmap 1.9.428).
#[test]
fn unpacking_a_list_moves_what_owns_memory() {
    assert_eq!(check_one(&program("a, b = xs\n    print(a, b, xs)")), "");
    let report = check_one(&program("a, b = names\n    print(a, b, names)"));
    assert!(report.starts_with("error: `names` was moved"), "{report}");
}

/// Forms the re-scan's tables reached that are not built yet, and orderings Python refuses,
/// stop at the check with an error that names the form, never in a later stage (roadmap
/// 1.9.428).
#[test]
fn forms_not_built_yet_are_named_at_the_check() {
    assert_eq!(
        check_one(&program("print(abs(range(3)))")),
        "\
error: `range` outside a `for` loop is not built yet
  --> main.byn:18:15
   |
18 |     print(abs(range(3)))
   |               ^^^^^^^^ not built yet
   = note: loop over it, or make a list: `list(range(n))` (roadmap I.103)"
    );
    for (statement, header) in [
        (
            "print(xs < names)",
            "error: `<` cannot order `list[i64]` and `list[str]`",
        ),
        (
            "print(\"%d\" % t)",
            "error: `%` formatting of text is not built yet",
        ),
        (
            "print(bool(Array([1.5, 2.5])))",
            "error: `bool` of an array has no single answer, found `Array[f64, 1]`",
        ),
        // This checked clean and stopped the build (roadmap 1.9.1420).
        (
            "print(bool(Array([1, 2]).astype(u8)))",
            "error: `bool` of `Array[u8, 1]` is not built yet",
        ),
        (
            "print(min(xs, xs))",
            "error: `min` of several values takes numbers",
        ),
    ] {
        let report = check_one(&program(statement));
        assert!(report.starts_with(header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
    for statement in [
        "for i, x in enumerate(xs):\n        print(i, x)",
        "print([i for i in range(3)], p.copy().x)",
    ] {
        assert_eq!(check_one(&program(statement)), "", "{statement}");
    }
}

/// Tuples and lists are compared item by item (roadmap 1.7.47), so an item that its partner can
/// never equal, that no rule mixes with it or that has no order is an error that names it, as it
/// is for the two on their own; and so is a value that no item of a tuple can equal.
#[test]
fn items_that_do_not_compare_are_errors() {
    for (statement, header) in [
        (
            "print((1, \"a\") == (\"a\", 1))",
            "error: `==` cannot compare `i64` and `str`",
        ),
        (
            "print(xs == names)",
            "error: `==` cannot compare `list[i64]` and `list[str]`",
        ),
        (
            "print((u8(1), 2) == (xs[0], 2))",
            "error: `==` cannot mix `u8` and `i64`",
        ),
        (
            "print((u8(1), 2) == (300, 2))",
            "error: `300` does not fit in `u8`",
        ),
        (
            "print((1, True) < (1, False))",
            "error: `<` cannot order `bool` values",
        ),
        (
            "print((red, 1) >= (red, 2))",
            "error: `>=` cannot order `Color` values",
        ),
        (
            "print([1, None] < [2, None])",
            "error: `<` cannot order `i64 | None` values",
        ),
        (
            "print((1, 2) == [1, 2])",
            "error: `==` cannot compare `tuple[i64, i64]` and `list[i64]`",
        ),
        (
            "print(\"a\" in (1, 2))",
            "error: `in` cannot find a `str` in a `tuple[i64, i64]`",
        ),
        (
            "print((1, \"a\") in [(1, 2)])",
            "error: `in` cannot find a `tuple[i64, str]` in a `list[tuple[i64, i64]]`",
        ),
        (
            "print(max(()))",
            "error: `max` of an empty tuple has no value",
        ),
        (
            "print(max((\"a\", \"b\")))",
            "error: `max` of several values takes numbers, found `str`",
        ),
    ] {
        let report = check_one(&program(statement));
        assert!(report.starts_with(header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
}

/// The list methods and shapes of roadmap 1.7.48 refuse what they cannot do at the check.
#[test]
fn list_methods_and_held_shapes_name_what_they_refuse() {
    for (statement, header) in [
        (
            "xs.sort(key=1)",
            "error: `1` cannot be the `key=` of `list.sort`",
        ),
        (
            "xs.sort(reverse=1)",
            "error: `reverse=` takes a `bool`, found `i64`",
        ),
        (
            "xs.sort(up=True)",
            "error: `list.sort` has no parameter `up`",
        ),
        (
            "xs.sort(True)",
            "error: `list.sort` takes only `key=` and `reverse=`",
        ),
        ("xs.reverse(1)", "error: `list.reverse` takes no arguments"),
        ("xs.count()", "error: `list.count` takes one value"),
        (
            "print(xs.count(\"a\"))",
            "error: `count` cannot find a `str` in a `list[i64]`",
        ),
        (
            "[[1, 2]].sort()",
            "error: `list.sort` of a `list[list[i64]]` is not built yet",
        ),
        (
            "[1j].sort()",
            "error: `list.sort` is not defined on complex numbers",
        ),
        (
            "for x in xs:\n        xs.reverse()",
            "error: `xs` cannot be changed while a loop goes over it",
        ),
        (
            "s = (1.5, 2)\n    print(Array.zeros(s))",
            "error: a shape's lengths are integers, found `tuple[f64, i64]`",
        ),
    ] {
        let report = check_one(&program(statement));
        assert!(report.starts_with(header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
}

/// `key=` of `sorted` and `list.sort` (roadmap 1.7.56) takes a function of one element that
/// gives something with an order, and names what it is given instead.
#[test]
fn a_sort_key_names_what_it_refuses() {
    for (statement, header) in [
        (
            "print(sorted(xs, key=int))",
            "error: `int` cannot be the `key=` of `sorted`",
        ),
        (
            "print(sorted(xs, key=len))",
            "error: `len` cannot be the `key=` of `sorted`",
        ),
        ("xs.sort(key=nope)", "error: undefined name `nope`"),
        (
            "xs.sort(key=main)",
            "error: `key=` of `list.sort` takes one `i64`, found `Callable[[], None]`",
        ),
        (
            "print(sorted([1.5], key=paint))",
            "error: `key=` of `sorted` takes one `f64`, found `Callable[[i64], Color]`",
        ),
        (
            "xs.sort(key=paint)",
            "error: `key=` of `list.sort` gives `Color`, which cannot be sorted by",
        ),
        (
            "print(len(sorted([[1], [2, 3]])))",
            "error: `sorted` of a `list[list[i64]]` is not built yet",
        ),
    ] {
        let report = check_one(&format!(
            "{}\n\n\ndef paint(n: int) -> Color:\n    return Color.RED\n",
            program(statement).trim_end()
        ));
        assert!(report.starts_with(header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
}

/// Joining and repeating a list or a text (roadmap 1.7.51) refuse other operands at the check.
#[test]
fn joining_and_repeating_name_what_they_refuse() {
    for (statement, header) in [
        (
            "print(xs * 1.5)",
            "error: `*` cannot combine `list[i64]` and `f64`",
        ),
        (
            "print(xs * True)",
            "error: `*` cannot combine `list[i64]` and `bool`",
        ),
        (
            "print(u64(2) * xs)",
            "error: `*` cannot combine `u64` and `list[i64]`",
        ),
        (
            "print(xs * xs)",
            "error: `*` cannot combine `list[i64]` and `list[i64]`",
        ),
        (
            "print(\"-\" * 2.0)",
            "error: `*` cannot combine `str` and `f64`",
        ),
        (
            "print(xs + [1.5])",
            "error: list items must share one type, found `i64` and `f64`",
        ),
        (
            "print(xs + (1, 2))",
            "error: `+` cannot combine `list[i64]` and `tuple[i64, i64]`",
        ),
        (
            "xs += (1, 2)",
            "error: expected `list[i64]`, found `tuple[i64, i64]`",
        ),
        ("xs.extend(3)", "error: expected `list[i64]`, found `i64`"),
        ("xs.extend()", "error: `list.extend` takes one list"),
        (
            "xs -= [1]",
            "error: `-` cannot combine `list[i64]` and `list[i64]`",
        ),
        (
            "for x in xs:\n        xs += [x]",
            "error: `xs` cannot be changed while a loop goes over it",
        ),
        (
            "for i in prange(3):\n        xs.extend([i])",
            "error: iterations of this parallel loop all write `xs`",
        ),
    ] {
        let report = check_one(&program(statement));
        assert!(report.starts_with(header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
}

/// A first item that is itself a tuple owning text has no `copy` to write in a key, so no key by it
/// is shown.
#[test]
fn sorting_pairs_whose_first_item_cannot_be_copied_shows_no_key_by_it() {
    let program = r#"
def main():
    print(len(sorted([((2, "x"), [1])])))
"#;
    let shown = check_one(program);
    assert!(shown.contains("is not built yet"), "{shown}");
    assert!(!shown.contains("pair[0]"), "{shown}");
}

/// A list of tuples that hold a value without an order shows the key that sorts by the first item,
/// which is what `sorted(d.items())` means where the values are lists (roadmap 1.7.137).
#[test]
fn sorting_pairs_that_hold_a_list_shows_the_key() {
    let program = r#"
def main():
    amounts = {"rent": [900.0], "food": [12.5, 8.0]}
    for name, spent in sorted(amounts.items()):
        print(name, len(spent))
    numbered = [(2, [1]), (1, [3])]
    numbered.sort()
"#;
    assert_eq!(
        check_one(program),
        r"error: `sorted` of a `list[tuple[str, list[f64]]]` is not built yet
 --> main.byn:3:31
  |
3 |     for name, spent in sorted(amounts.items()):
  |                               ^^^^^^^^^^^^^^^ not built yet
  = note: each item holds a value a sort cannot compare yet; sort by the first of its values: `key=lambda pair: pair[0].copy()`

error: `list.sort` of a `list[tuple[i64, list[i64]]]` is not built yet
 --> main.byn:6:5
  |
6 |     numbered.sort()
  |     ^^^^^^^^^^^^^^^ not built yet
  = note: each item holds a value a sort cannot compare yet; sort by the first of its values: `key=lambda pair: pair[0]`"
    );
}
