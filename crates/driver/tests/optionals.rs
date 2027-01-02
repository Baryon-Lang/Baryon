//! Optional values, end to end: a `T | None` is used as a `T` only after a `None` check
//! narrows it, through every stage up to the type checker.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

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

/// Each way of checking: inside `if x is not None`, after an early `return`, after giving a
/// default, in `and`, in a conditional expression, after `assert`, and by assigning a value.
#[test]
fn checked_optionals_check_clean() {
    let program = r"
class Particle(Struct):
    mass: f64


def inside(distance: f64 | None) -> f64:
    if distance is not None:
        return distance * 2.0
    return 0.0


def early(distance: f64 | None) -> f64:
    if distance is None:
        return 0.0
    return distance + 1.0


def defaulted(distance: f64 | None, particle: Particle | None) -> f64:
    if distance is None:
        distance = 1.0
    assert particle is not None, 'needs a particle'
    return distance * particle.mass


def combined(distance: f64 | None, limit: f64) -> f64:
    if distance is not None and distance > limit:
        return limit
    nearest = distance if distance is not None else limit
    best: f64 | None = None
    for step in range(3):
        best = f64(step)
    found: f64 | None = None
    found = 2.0
    return nearest + found
";
    assert_eq!(check_one(program), "");
}

/// Using a `T | None` unchecked: in arithmetic, as an argument, as a return value, reading a
/// field, after an `if` whose other branch does not narrow, and after a loop that reassigns it.
#[test]
fn unchecked_optionals_are_reported() {
    let program = r"
class Particle(Struct):
    mass: f64


def half(x: f64) -> f64:
    return x / 2.0


def careless(distance: f64 | None, particle: Particle | None, flag: bool) -> f64:
    total = distance + 1.0
    half(distance)
    weight = particle.mass
    if flag:
        distance = 1.0
    if distance is not None:
        for step in range(3):
            distance = None
        return distance
    return distance
";
    assert_eq!(
        check_one(program),
        "\
error: `distance` may be `None`
  --> main.byn:10:13
   |
10 |     total = distance + 1.0
   |             ^^^^^^^^ has type `f64 | None`
   = note: check it first: `if distance is not None:`

error: `distance` may be `None`
  --> main.byn:11:10
   |
11 |     half(distance)
   |          ^^^^^^^^ has type `f64 | None`
   = note: check it first: `if distance is not None:`

error: `particle` may be `None`
  --> main.byn:12:14
   |
12 |     weight = particle.mass
   |              ^^^^^^^^ has type `Particle | None`
   = note: check it first: `if particle is not None:`

error: `distance` may be `None`
  --> main.byn:18:16
   |
18 |         return distance
   |                ^^^^^^^^ has type `f64 | None`
   = note: check it first: `if distance is not None:`

error: `distance` may be `None`
  --> main.byn:19:12
   |
19 |     return distance
   |            ^^^^^^^^ has type `f64 | None`
   = note: check it first: `if distance is not None:`"
    );
}

/// A loop keeps a narrowing that nothing in it assigns: reading the variable as a call's
/// argument, in the loop's header or its body, or as a list's item assigns nothing
/// (roadmap 1.9.81). A loop that assigns the variable through a tuple target still forgets
/// it, at the read before that assignment, which a later pass reaches with `None`.
#[test]
fn a_loop_that_reads_a_narrowed_variable_keeps_it_narrowed() {
    let program = r"
def pair() -> tuple[f64 | None, int]:
    return None, 1


def walk(values: list[f64] | None, scale: f64 | None) -> f64:
    total = 0.0
    if values is not None and scale is not None:
        for i in range(len(values)):
            print(len(values), [scale])
            total += values[i] * scale
        y: f64 | None = scale
        for step in range(2):
            total += y
            y, k = pair()
            if y is None:
                break
    return total
";
    assert_eq!(
        check_one(program),
        "\
error: `y` may be `None`
  --> main.byn:13:22
   |
13 |             total += y
   |                      ^ has type `f64 | None`
   = note: check it first: `if y is not None:`"
    );
}

/// The value of an in-place operator is checked like either side of the operator: `total += x`
/// with `x` unchecked is the error `total = total + x` is, where it once reached the backend
/// (roadmap 1.9.54). A field is not narrowed by a check, so `row.rain` stays optional.
#[test]
fn in_place_operators_check_their_value() {
    let program = "\
class Reading(Struct):
    rain: f64 | None


def add(x: f64 | None, n: i64 | None, s: str | None, row: Reading):
    total = 0.0
    total += x
    k = 1
    k *= n
    t = \"a\"
    t += s
    if row.rain is not None:
        total += row.rain
    print(total, k, t)
";
    assert_eq!(
        check_one(program),
        "\
error: `x` may be `None`
 --> main.byn:7:14
  |
7 |     total += x
  |              ^ has type `f64 | None`
  = note: check it first: `if x is not None:`

error: `n` may be `None`
 --> main.byn:9:10
  |
9 |     k *= n
  |          ^ has type `i64 | None`
  = note: check it first: `if n is not None:`

error: `s` may be `None`
  --> main.byn:11:10
   |
11 |     t += s
   |          ^ has type `str | None`
   = note: check it first: `if s is not None:`

error: this value may be `None`
  --> main.byn:13:18
   |
13 |         total += row.rain
   |                  ^^^^^^^^ has type `f64 | None`
   = note: give it a name and check it first: `if value is not None:`"
    );
}

/// A tuple or dict whose part is only ever `None`, with no type written, is reported (roadmap
/// 1.9.72): the backend stores no value of the type `None` inside another value yet. Each
/// note shows the written type that makes room for a value; with it, each builds.
#[test]
fn a_value_holding_only_none_is_reported() {
    let program = r#"
def main():
    print((1.5, None))
    names = {"a": None}
    t: tuple[f64, f64 | None] = (1.5, None)
"#;
    assert_eq!(
        check_one(program),
        r#"error: a tuple cannot hold the type `None` on its own yet
 --> main.byn:2:17
  |
2 |     print((1.5, None))
  |                 ^^^^ only ever `None`
  = note: write the type it holds, with `| None`: `t: tuple[f64, f64 | None] = (1.5, None)`

error: a dict cannot hold the type `None` on its own yet
 --> main.byn:3:13
  |
3 |     names = {"a": None}
  |             ^^^^^^^^^^^ only ever `None`
  = note: write the type it holds, with `| None`: `d: dict[str, f64 | None] = {"a": None}`"#
    );
}

/// The notes for a `T | None` that owns memory, in a field or an element, show the `match` that
/// reads it where it is (issue #2784): a name for it would move it out, and `.copy()` needs a
/// value. One that is copied when read, such as an `f64 | None`, still takes a name.
#[test]
fn an_optional_that_owns_memory_is_read_where_it_is() {
    let program = r"
class Star(Struct):
    name: str | None
    magnitude: float | None


def moved(star: Star, stars: list[Star]) -> int:
    name = star.name
    other = stars[0].name
    return len(star.name)


def shown(star: Star) -> float:
    return star.magnitude
";
    assert_eq!(
        check_one(program),
        r"error: `star` is borrowed from the caller, so it cannot be moved
 --> main.byn:7:12
  |
7 |     name = star.name
  |            ^^^^^^^^^ moved here
  = note: a call only lends its values, so the function cannot store or return one; read it where it is, with `match star.name:`, `case None:` and `case value:`, and copy it there with `value.copy()`, or take it over with `star: Owned[Star]`

error: `stars[0].name` belongs to `stars`, so it cannot be moved out
 --> main.byn:8:13
  |
8 |     other = stars[0].name
  |             ^^^^^^^^^^^^^ moved out of an element
  = note: read it where it is, with `match stars[0].name:`, `case None:` and `case value:`, and copy it there with `value.copy()`

error: this value may be `None`
 --> main.byn:9:16
  |
9 |     return len(star.name)
  |                ^^^^^^^^^ has type `str | None`
  = note: read it where it is, with `match star.name:`, `case None:` and `case value:`

error: this value may be `None`
  --> main.byn:13:12
   |
13 |     return star.magnitude
   |            ^^^^^^^^^^^^^^ has type `f64 | None`
   = note: give it a name and check it first: `if value is not None:`"
    );
}

/// A conditional with a value and a `None` for its branches says to write the type of what it is
/// assigned to, which is what makes it build (issue #2784).
#[test]
fn a_conditional_with_none_asks_for_the_type() {
    let program = r#"
def main():
    x = [1.0] if len("a") > 0 else None
    y = None if len("a") > 0 else "text"
"#;
    assert_eq!(
        check_one(program),
        r#"error: both branches must have one type, found `list[f64]` and `None`
 --> main.byn:2:9
  |
2 |     x = [1.0] if len("a") > 0 else None
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ branches differ
  = note: a value or `None` needs its type written where it is assigned: `name: list[f64] | None = ...`

error: both branches must have one type, found `None` and `str`
 --> main.byn:3:9
  |
3 |     y = None if len("a") > 0 else "text"
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ branches differ
  = note: a value or `None` needs its type written where it is assigned: `name: str | None = ...`"#
    );
}

/// A function and a `None` are told apart in an `if`: a variable cannot hold either, so the note
/// does not ask for a type that would be refused in turn.
#[test]
fn a_conditional_with_a_function_and_none_asks_for_two_calls() {
    let program = r#"
def double(x: f64) -> f64:
    return 2.0 * x


def main():
    chosen = double if len("a") > 0 else None
"#;
    assert_eq!(
        check_one(program),
        r#"error: both branches must have one type, found `Callable[[f64], f64]` and `None`
 --> main.byn:6:14
  |
6 |     chosen = double if len("a") > 0 else None
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ branches differ
  = note: a function or `None` cannot be chosen by a condition yet: write the call with it and the call without it in an `if` and its `else`"#
    );
}

/// Each piece of code the notes of issue #2784 suggest is put into the program that was refused,
/// word for word, and passes the check: a note cannot suggest code that is refused in turn.
#[test]
fn what_the_notes_for_an_optional_suggest_is_accepted() {
    let quoted = |errors: &str| -> Vec<String> {
        let note = errors.split("= note: ").nth(1).unwrap_or_default();
        let note = note.lines().next().unwrap_or_default();
        note.split('`')
            .skip(1)
            .step_by(2)
            .map(str::to_owned)
            .collect()
    };
    for (parameter, place) in [
        ("held: Star", "held.name"),
        ("held: list[Star]", "held[0].name"),
        ("held: list[str | None]", "held[0]"),
        ("held: dict[str, str | None]", "held[\"a\"]"),
        ("held: tuple[str | None, int]", "held[0]"),
    ] {
        let start = format!(
            "class Star(Struct):\n    name: str | None\n\n\ndef named({parameter}) -> str:\n"
        );
        let moved = check_one(&format!("{start}    name = {place}\n    return \"none\"\n"));
        let [matching, none, value, copy, ..] = &quoted(&moved)[..] else {
            panic!("no code in the note of {moved}");
        };
        let followed = format!(
            "{start}    {matching}\n        {none}\n            return \"none\"\n        \
             {value}\n            return {copy}\n"
        );
        assert_eq!(check_one(&followed), "", "{followed}");
    }
    // An element of a text array is read as a new value, so a name for it is still the advice.
    let start = "def named(held: Array[str | None, 1]) -> str:\n";
    let used = check_one(&format!("{start}    return held[0]\n"));
    let followed = format!(
        "{start}    value = held[0]\n    {}\n        return value\n    return \"none\"\n",
        quoted(&used)[0]
    );
    assert_eq!(check_one(&followed), "", "{followed}");
    let chosen = "[1.0] if len(\"a\") > 0 else None";
    let errors = check_one(&format!("def main():\n    name = {chosen}\n"));
    let typed = quoted(&errors)[1].replace("...", chosen);
    assert_eq!(check_one(&format!("def main():\n    {typed}\n")), "");
}
