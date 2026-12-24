//! Checks the pre-tag re-scans asked for in compiler pass 14 and data pass 10, end to end
//! through the type checker: a type parameter's value where an integer, a `str` or a `bool` is
//! needed (roadmap 1.9.432), wrong-kind uses of a number type parameter (1.9.430), an index
//! that may be `None` (1.9.438), and the forms of 1.9.431, 1.9.436, 1.9.439, 1.9.441 and
//! 1.9.442. Before, each passed the checker and gave a wrong answer, invalid IR or a message
//! about the compiler.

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

/// The full message for one form (roadmap 1.9.438, re-scan R47: it gave invalid IR).
#[test]
fn an_index_that_may_be_none_is_reported() {
    let program = r"
def main() -> None:
    xs = [1, 2, 3]
    v: i64 | None = 1
    print(xs[v])
";
    assert_eq!(
        check_one(program),
        "\
error: `v` may be `None`
 --> main.byn:4:14
  |
4 |     print(xs[v])
  |              ^ has type `i64 | None`
  = note: check it first: `if v is not None:`"
    );
}

/// The full message for one form (roadmap 1.9.432, S47: a `u64` past the `i64` range indexed
/// wrongly).
#[test]
fn a_type_parameter_value_is_no_index() {
    let program = r"
def pick[T: Number](xs: list[i64], i: T) -> i64:
    return xs[i]


def main() -> None:
    print(pick([1, 2], 1))
";
    assert_eq!(
        check_one(program),
        "\
error: an index must be an integer, found `T`
 --> main.byn:2:15
  |
2 |     return xs[i]
  |               ^ not an integer
  = note: a type parameter may stand for a float; give the index the type `i64`"
    );
}

/// The full message for one form (roadmap 1.9.432).
#[test]
fn a_type_parameter_value_is_no_count() {
    let program = r"
def count[T: Number](n: T) -> i64:
    total = 0
    for i in range(n):
        total += i
    return total


def main() -> None:
    print(count(3))
";
    assert_eq!(
        check_one(program),
        "\
error: `range` counts in integers, found `T`
 --> main.byn:3:20
  |
3 |     for i in range(n):
  |                    ^ not an integer
  = note: a type parameter may stand for another type; give this value the type `i64`"
    );
}

/// The full message for one form (roadmap 1.9.432).
#[test]
fn a_type_parameter_value_is_not_sought_in_a_list_of_another_type() {
    let program = r"
def has[T: Number](xs: list[i64], x: T) -> bool:
    return x in xs


def main() -> None:
    print(has([1, 2], 1))
";
    assert_eq!(
        check_one(program),
        "\
error: `in` cannot look for a `T` in a `list[i64]`
 --> main.byn:2:13
  |
2 |     return x in xs
  |             ^^^^^^ different types
  = note: a type parameter's value compares only with values of its own type"
    );
}

/// The full message for one form (roadmap 1.9.430, re-scan R41).
#[test]
fn a_number_type_parameter_value_is_not_looped_over() {
    let program = r"
def total[T: Number](v: T) -> i64:
    n = 0
    for x in v:
        n += 1
    return n


def main() -> None:
    print(total(3))
";
    assert_eq!(
        check_one(program),
        "\
error: a value of type `T` cannot be looped over
 --> main.byn:3:14
  |
3 |     for x in v:
  |              ^ not a sequence"
    );
}

/// The full message for one form (roadmap 1.9.431, re-scan R43).
#[test]
fn a_loop_over_a_tuple_of_mixed_types_is_reported() {
    let program = r#"
def main() -> None:
    for x in (1, "one"):
        print(x)
"#;
    assert_eq!(
        check_one(program),
        "\
error: a loop over a tuple needs items of one type, found `tuple[i64, str]`
 --> main.byn:2:14
  |
2 |     for x in (1, \"one\"):
  |              ^^^^^^^^^^ mixed types
  = note: take the items by index, or put values of one type in a list"
    );
}

/// The full message for one form (roadmap 1.9.436, re-scan R44).
#[test]
fn min_of_a_str_is_not_built_yet() {
    let program = r#"
def main() -> None:
    print(min("baryon"))
"#;
    assert_eq!(
        check_one(program),
        "\
error: `min` of the characters of a `str` is not built yet
 --> main.byn:2:15
  |
2 |     print(min(\"baryon\"))
  |               ^^^^^^^^ not built yet
  = note: loop over the text and compare its characters (roadmap 1.9.436)"
    );
}

/// The full message for one form (roadmap 1.9.439, re-scan R48: it gave invalid IR).
#[test]
fn multiplying_a_number_by_a_list_in_place_is_reported() {
    let program = r"
def main() -> None:
    n = 2
    xs = [1, 2]
    n *= xs
    print(n)
";
    assert_eq!(
        check_one(program),
        "\
error: `*=` would turn the `i64` target into a `list[i64]`
 --> main.byn:4:5
  |
4 |     n *= xs
  |     ^^^^^^^ would change the target's type
  = note: a variable keeps one type for its whole scope; write `xs * n` into a new name"
    );
}

/// The full message for one form (roadmap 1.9.441): a precision on an unbounded type
/// parameter's value is refused, while fill, alignment and width pad any value (1.9.449).
#[test]
fn a_specification_on_an_unbounded_type_parameter_is_refused() {
    let program = r#"
def f[T](a: T) -> str:
    return f"{a:.2}"


def main() -> None:
    print(f(2))
"#;
    assert_eq!(
        check_one(program),
        "\
error: a value of type `T` takes no format specification
 --> main.byn:2:17
  |
2 |     return f\"{a:.2}\"
  |                 ^^ a format specification
  = note: only fill, alignment and width apply to any type parameter; bound it by `Number` or `Float` for more"
    );
    for padding in ["5", ">6", "*^9", "<4"] {
        assert_eq!(check_one(&program.replace(".2", padding)), "", "{padding}");
    }
    assert_ne!(check_one(&program.replace(".2", "=6")), "");
}

/// The full messages for a constant tuple index past either end (roadmap 1.9.442, compiler
/// pass 15 low): `t[3]` and `t[-4]` on a tuple of three gave backend messages.
#[test]
fn a_tuple_index_past_either_end_is_reported() {
    let program = r#"
def main() -> None:
    t = (1, "b", 3.5)
    print(t[3], t[-4])
"#;
    assert_eq!(
        check_one(program),
        "\
error: tuple index out of range
 --> main.byn:3:13
  |
3 |     print(t[3], t[-4])
  |             ^ a tuple of 3 holds items 0 to 2

error: tuple index out of range
 --> main.byn:3:19
  |
3 |     print(t[3], t[-4])
  |                   ^^ a tuple of 3 holds items 0 to 2"
    );
}

/// The full message for one form (roadmap 1.9.442).
#[test]
fn a_specification_on_an_enum_member_is_not_built_yet() {
    let program = r#"
class Color(Enum):
    RED = 1


def main() -> None:
    c = Color.RED
    print(f"{c:>8}")
"#;
    assert_eq!(
        check_one(program),
        "\
error: a format specification on an enum member is not built yet
 --> main.byn:7:16
  |
7 |     print(f\"{c:>8}\")
  |                ^^ not built yet
  = note: format the member without one: `f\"{member}\"`"
    );
}

/// Each other position a type parameter's value or a mismatched number reaches, and the first
/// line of the one error it gives.
const OTHER_POSITIONS: [(&str, &str); 10] = [
    (
        r"
def main() -> None:
    xs = [1, 2, 3]
    v: i64 | None = 1
    print(xs[v:])
",
        "error: `v` may be `None`",
    ),
    (
        r"
def r[T: Number](x: f64, d: T) -> f64:
    return round(x, d)


def main() -> None:
    print(r(1.25, 1))
",
        "error: `round` takes a whole number of digits, found `T`",
    ),
    (
        r"
def z[T: Number](n: T) -> i64:
    a = Array.zeros(n)
    return 1


def main() -> None:
    print(z(3))
",
        "error: a shape's lengths are integers, found `T`",
    ),
    (
        r"
def p[T: Number](x: T) -> None:
    print(1, 2, sep=x)


def main() -> None:
    p(1)
",
        "error: `sep=` takes a `str` or `None`, found `T`",
    ),
    (
        r"
def s[T: Number](x: T) -> list[i64]:
    return sorted([2, 1], reverse=x)


def main() -> None:
    print(s(1))
",
        "error: `reverse=` takes a `bool`, found `T`",
    ),
    (
        r"
def e[T: Number](x: T) -> None:
    for i, v in enumerate([5], x):
        print(i, v)


def main() -> None:
    e(1)
",
        "error: `enumerate` counts in integers, found `T`",
    ),
    (
        r"
def size[T: Number](v: list[T]) -> i64:
    w = abs(v)
    return 1


def main() -> None:
    print(size([1, 2, 3]))
",
        "error: a value of type `list[T]` has no absolute value",
    ),
    (
        r"
def f[T: Number](v: T) -> i64:
    return len(list(v))


def main() -> None:
    print(f(3))
",
        "error: `list` needs a sequence, found `T`",
    ),
    (
        r#"
def f[T: Number](a: T) -> str:
    return f"{a:5d}"


def main() -> None:
    print(f(2))
"#,
        "error: format code `d` cannot format a float",
    ),
    (
        r#"
def f[T: Float](a: T) -> str:
    return f"{a:x}"


def main() -> None:
    print(f(2.5))
"#,
        "error: format code `x` cannot format a float",
    ),
];

/// Each other position a type parameter's value or a mismatched number reaches is one error,
/// named by its first line (roadmap 1.9.432, 1.9.438, 1.9.430 and 1.9.441).
#[test]
fn each_other_position_is_one_error() {
    for (program, first) in OTHER_POSITIONS {
        let report = check_one(program);
        assert_eq!(report.lines().next(), Some(first), "{report}");
        assert_eq!(report.matches("error:").count(), 1, "{report}");
    }
}

/// The forms these checks leave alone still check clean: a narrowed index, `round` of `True`
/// and of a `Float` type parameter, a specification that fits every number a `Number` stands
/// for, and a tuple indexed from the end.
#[test]
fn the_right_forms_still_check_clean() {
    for program in [
        r"
def main() -> None:
    xs = [1, 2, 3]
    v: i64 | None = 1
    if v is not None:
        print(xs[v], xs[:v])
",
        r"
def near[T: Float](x: T) -> i64:
    return round(x)


def main() -> None:
    print(near(2.5), near(3.5), near(f32(-1.5)), round(True), round(False))
",
        r#"
def f[T: Number](a: T) -> str:
    return f"{a:>8}"


def main() -> None:
    print(f(2), f(2.5))
"#,
        r#"
def main() -> None:
    t = (1, "two", 3.5)
    print(t[-1], t[-3], t[0])
"#,
    ] {
        assert_eq!(check_one(program), "", "{program}");
    }
}

/// A `with` item's `as` name may be bound from a value made from a display of it, as an
/// assignment's may (roadmap 1.9.433): refused since the one-statement rule of 1.9.417.
#[test]
fn a_with_target_may_be_bound_from_a_display_of_itself() {
    let program = r#"
class Gate(Struct):
    label: str

    def __enter__(self: Owned[Self]) -> Self:
        return self

    def __exit__(self) -> None:
        print("exit", self.label)


def gate(ss: list[str]) -> Gate:
    return Gate(ss[0].copy())


def main() -> None:
    g = Gate(f"old{1}")
    name = f"Tom{1}"
    with gate([name, g.label]) as g:
        print(g.label)
"#;
    assert_eq!(check_one(program), "");
}

/// Each item of a `with` is a statement of its own to the rule of decision 0075, as nested `with`
/// statements are: a later one may change what an earlier one bound (roadmap 1.7.134), while one
/// item still may not both change and read a value.
#[test]
fn a_later_with_item_may_change_an_earlier_one() {
    let later = r"
def run(path: str) -> Raises[None, OSError]:
    with open(path) as a, open(a.readline().strip()) as b:
        print(a.read(), b.read())
";
    assert_eq!(check_one(later), "");
    let same = r"
def joined(first: str, second: str) -> str:
    return first + second


def run(names: InOut[list[str]]) -> Raises[None, OSError]:
    with open(names[0]) as a, open(joined(names[0], names.pop())) as b:
        print(a.read(), b.read())
";
    assert_eq!(
        check_one(same),
        r"error: `names` is changed by a call in this statement and is also used in it
 --> main.byn:6:43
  |
6 |     with open(names[0]) as a, open(joined(names[0], names.pop())) as b:
  |                                           ^^^^^^^^ `names[0]` is used here
 ::: main.byn:6:53
  |
6 |     with open(names[0]) as a, open(joined(names[0], names.pop())) as b:
  |                                                     ----------- this call changes `names`
  = note: the rest of the statement may see `names` before or after the call; compute one of them in a statement of its own: `value = names.pop()`"
    );
}
