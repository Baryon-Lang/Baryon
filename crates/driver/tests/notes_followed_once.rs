//! Notes of errors that newcomers had to follow more than once, because what the note asked for was
//! refused in turn or changed what the program does. Each is tested by its full text (roadmap
//! 1.7.182).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. The
/// program's first newline, which only lets a test start it on its own line, is dropped.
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

/// An element that owns memory is read at its place, which leaves the list in its order; the note
/// once asked to sort the list, which changes what comes after.
#[test]
fn the_largest_element_is_read_at_its_place() {
    let program = r#"
class Day(Struct):
    name: str
    rain: list[f64]


def total(day: Day) -> f64:
    return sum(day.rain)


def main():
    days = [Day("Mon", [1.0]), Day("Tue", [2.0, 3.0])]
    print(max(days, key=total))
    print(min(days, key=lambda day: len(day.rain)))
    pairs = [("a", 1.0), ("b", 2.0)]
    print(max(pairs))
"#;
    let expected = "
error: `max` of a `list[Day]` would copy an element that owns memory
  --> main.byn:12:15
   |
12 |     print(max(days, key=total))
   |               ^^^^ not copied unasked
   = note: find its place, `place = max(range(len(days)), key=lambda i: total(days[i]))`, and read `days[place]`

error: `min` of a `list[Day]` would copy an element that owns memory
  --> main.byn:13:15
   |
13 |     print(min(days, key=lambda day: len(day.rain)))
   |               ^^^^ not copied unasked
   = note: find its place, `place = min(range(len(days)), key=lambda i: ...)`, with the key of `days[i]` for `...`, and read `days[place]`

error: `max` of a `list[tuple[str, f64]]` would copy an element that owns memory
  --> main.byn:15:15
   |
15 |     print(max(pairs))
   |               ^^^^^ not copied unasked
   = note: take it from a sorted copy: `sorted(pairs)[-1]`
";
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// `:=` in a `while` runs before each round, so the line before the loop is no place for it.
#[test]
fn a_while_that_assigns_tests_inside_its_body() {
    let program = r#"
def main():
    words = ["a", "b", ""]
    place = -1
    while (word := words[place].copy()) != "":
        place += 1
    if (count := len(words)) > 2:
        print(count)
"#;
    let expected = r#"
error: assignment expressions `:=` are not supported
 --> main.byn:4:12
  |
4 |     while (word := words[place].copy()) != "":
  |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^
  = note: write `while True:`, begin its body with `word = words[place].copy()`, and leave it with an `if` and `break` where the test fails

error: assignment expressions `:=` are not supported
 --> main.byn:6:9
  |
6 |     if (count := len(words)) > 2:
  |         ^^^^^^^^^^^^^^^^^^^
  = note: assign on the line before: `count = len(words)`
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// A key that is a list cannot be sorted by; the error beside it asked for a copy of the list.
#[test]
fn a_key_without_an_order_has_one_error() {
    let program = r#"
class Cow(Struct):
    names: list[str]


def main():
    cows = [Cow(["Berta"])]
    print(len(sorted(cows, key=lambda cow: cow.names)))
"#;
    let expected = "
error: `key=` of `sorted` gives `list[str]`, which cannot be sorted by
 --> main.byn:7:32
  |
7 |     print(len(sorted(cows, key=lambda cow: cow.names)))
  |                                ^^^^^^^^^^^^^^^^^^^^^ no order to sort by
  = note: give a number, a `bool`, a `str`, or a tuple of those
";
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// `date: date` hides the class for the lines below it, as in Python.
#[test]
fn a_field_named_as_its_class_shows_the_import() {
    let program = "
from datetime import date


class Visit(Struct):
    date: date


def main():
    print(1)
";
    let expected = "
error: `date` is a variable, not a type
 --> main.byn:5:11
  |
5 |     date: date
  |           ^^^^ expected a type
  = note: the variable or field `date` hides the class that the file imports; import the class under another name, `from datetime import date as Date`, and write `Date` here
";
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// The class of the file with the parameter's name, or that of its last word, comes before `f64`.
#[test]
fn a_parameter_without_a_type_shows_the_class_of_its_name() {
    let program = "
class Meadow(Struct):
    cows: i64


def show(meadow, other_meadow, meadows, best_meadow=None):
    print(meadow.cows)


def main():
    show(Meadow(1), Meadow(2), [Meadow(3)])
";
    let expected = "
error: parameter `meadow` needs a type
 --> main.byn:5:10
  |
5 | def show(meadow, other_meadow, meadows, best_meadow=None):
  |          ^^^^^^ no type annotation
  = note: every parameter's type is written: `meadow: Meadow`

error: parameter `other_meadow` needs a type
 --> main.byn:5:18
  |
5 | def show(meadow, other_meadow, meadows, best_meadow=None):
  |                  ^^^^^^^^^^^^ no type annotation
  = note: every parameter's type is written: `other_meadow: Meadow`

error: parameter `meadows` needs a type
 --> main.byn:5:32
  |
5 | def show(meadow, other_meadow, meadows, best_meadow=None):
  |                                ^^^^^^^ no type annotation
  = note: every parameter's type is written: `meadows: list[Meadow]`

error: parameter `best_meadow` needs a type
 --> main.byn:5:41
  |
5 | def show(meadow, other_meadow, meadows, best_meadow=None):
  |                                         ^^^^^^^^^^^^^^^^ no type annotation
  = note: every parameter's type is written: `best_meadow: Meadow | None`
";
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// A copy of the farm would lose what the call does to it.
#[test]
fn an_element_changed_with_its_owner_is_taken_out() {
    let program = "
class Cow(Struct):
    milk: f64

    def graze(self: InOut[Self], farm: InOut[Farm]):
        farm.grass -= 1.0
        self.milk += 1.0


class Farm(Struct):
    cows: list[Cow]
    grass: f64

    def day(self: InOut[Self]):
        for i in range(len(self.cows)):
            self.cows[i].graze(self)


def main():
    farm = Farm([Cow(1.0)], 9.0)
    farm.day()
";
    let expected = "
error: `self.cows[i]` is changed by this call and also passed to it
  --> main.byn:15:32
   |
15 |             self.cows[i].graze(self)
   |                                ^^^^ `self` contains `self.cows[i]`
  ::: main.byn:15:13
   |
15 |             self.cows[i].graze(self)
   |             ------------ `self.cows[i]` is passed as `InOut`
   = note: a value this call changes cannot also be changed through another argument, and what it does to a copy would be lost; where it is a list, take the element out, `one = self.cows.pop(i)`, pass `one`, and put it back: `self.cows.insert(i, one)`
";
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// `[None for ...]` has elements that are only ever `None`.
#[test]
fn a_list_of_none_is_filled_in_a_loop() {
    let program = "
class Cow(Struct):
    names: list[str]


def main():
    stalls: list[Cow | None] = [None for _ in range(3)]
    print(len(stalls))
";
    let expected = "
error: expected `list[Cow | None]`, found `list[None]`
 --> main.byn:6:32
  |
6 |     stalls: list[Cow | None] = [None for _ in range(3)]
  |                                ^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `list[Cow | None]`
  = note: start with an empty list, `[]`, and add each `None` in a loop, `values.append(None)`
";
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// The block below `if best:` is checked as with the test that the note gives.
#[test]
fn a_test_for_none_written_short_gives_one_error() {
    let program = r#"
def longest(words: list[str]) -> str | None:
    return words[0].copy() if len(words) > 0 else None


def main():
    best = longest(["a"])
    if best:
        print(best.upper())
"#;
    let expected = "
error: a condition must be a `bool`, found `str | None`
 --> main.byn:7:8
  |
7 |     if best:
  |        ^^^^ not a `bool`
  = note: write the test: `best is not None`
";
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// The type goes to the variable and the call keeps the plain name.
#[test]
fn a_frame_read_with_its_type_shows_the_whole_line() {
    let program = r#"
class Sale(Struct):
    price: f64


def main():
    sales = DataFrame[Sale].read_csv("sales.csv")
    print(len(sales))
"#;
    let expected = r#"
error: the type `DataFrame[Sale]` cannot be used as a value yet
 --> main.byn:6:13
  |
6 |     sales = DataFrame[Sale].read_csv("sales.csv")
  |             ^^^^^^^^^^^^^^^ a type, not a value
  = note: write it where a type goes, and read the file with the plain name: `x: DataFrame[Sale] = DataFrame.read_csv(path)`
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// `v["a"]["b"]` fails in two places with one error, named once.
#[test]
fn one_call_that_fails_twice_names_its_error_once() {
    let program = r#"
import json


def show(value: json.Value):
    print(list(zip(value["a"], value["b"])))


def main():
    print(1)
"#;
    let expected = r#"
error: `show` can fail with `ValueError`, which it neither handles nor declares
 --> main.byn:5:20
  |
5 |     print(list(zip(value["a"], value["b"])))
  |                    ^^^^^^^^^^ `__getitem__` can fail with `ValueError`
 ::: main.byn:5:32
  |
5 |     print(list(zip(value["a"], value["b"])))
  |                                ---------- `__getitem__` can fail with `ValueError`
  = note: let them pass on, `def show(value: json.Value) -> Raises[None, ValueError]:`, or catch them where they happen with `try:` and `except`
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// Changing a copy changes nothing in the value that `match` reads.
#[test]
fn a_change_to_a_capture_says_where_the_copy_goes() {
    let program = r#"
class Cow(Struct):
    names: list[str]


class Pig(Struct):
    names: list[str]


def add(animal: InOut[Cow | Pig]):
    match animal:
        case Cow() as cow:
            cow.names.append("Berta")
        case Pig() as pig:
            print(pig)


def main():
    print(1)
"#;
    let expected = r#"
error: `cow` borrows part of `animal`, so it cannot be changed
  --> main.byn:12:13
   |
12 |             cow.names.append("Berta")
   |             ^^^^^^^^^ changed here
   = note: a capture borrows from its subject (decision 0032); work on a copy: `cow.copy()`; a change to the copy stays in `animal` only if it is put back there after the `match`; or give every class of `animal` the same method with `self: InOut[Self]`, `def grow(self: InOut[Self])`: `animal.grow()` changes it in place
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// Nothing says that a name nobody knows would be a file, whose closing can fail.
#[test]
fn with_an_unknown_value_speaks_of_no_file() {
    let program = "
import tempfile


def main():
    with tempfile.Folder() as folder:
        print(folder)
";
    let expected = "
error: `tempfile.Folder` is not in Baryon yet
 --> main.byn:5:10
  |
5 |     with tempfile.Folder() as folder:
  |          ^^^^^^^^^^^^^^^^^ not built
  = note: the language reference lists what `tempfile` has; the roadmap's Ideas table is the place to ask for more
";
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// Every way Python programs fetch a page is told what does it in the meantime.
#[test]
fn importing_what_fetches_pages_names_curl() {
    let program = "
import requests
import urllib.request
import http.client


def main():
    print(1)
";
    let note = r#"nothing here fetches a page yet; the program `curl` does: `subprocess.run(["curl", "-fsS", "https://example.org"], capture_output=True, text=True).stdout`, after `import subprocess`"#;
    let report = check_one(program);
    assert_eq!(
        report.matches("error: no module named").count(),
        3,
        "{report}"
    );
    assert_eq!(report.matches(note).count(), 3, "{report}");
}

/// What both notes ask for builds.
#[test]
fn a_method_of_every_class_and_curl_are_ways_that_build() {
    let program = r#"
import subprocess


class Cow(Struct):
    names: list[str]

    def grow(self: InOut[Self]):
        self.names.append("Berta")


class Pig(Struct):
    names: list[str]

    def grow(self: InOut[Self]):
        self.names.append("Rosa")


def main() -> Raises[None, OSError]:
    animals: list[Cow | Pig] = [Cow([]), Pig([])]
    for i in range(len(animals)):
        animals[i].grow()
    page = subprocess.run(["curl", "-fsS", "https://example.org"], capture_output=True, text=True).stdout
    print(len(page))
"#;
    assert_eq!(check_one(program), "");
}
