//! The notes under the type errors of a first program written as Python or `NumPy` would have it:
//! each shows the line that works, with the program's own names in it (roadmap 1.7.90).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. The
/// program's first newline is dropped.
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

/// The notes of the errors in `text`, in order.
fn notes(text: &str) -> Vec<String> {
    check_one(text)
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("= note: "))
        .map(str::to_owned)
        .collect()
}

/// Every unhandled error of a function names the one `Raises` that lets them all pass on.
#[test]
fn unhandled_errors_share_one_signature() {
    let program = r#"
def main():
    text = open("n.txt").read()
    print(int(text))
"#;
    let whole = "or let it pass on by declaring `-> Raises[None, OSError | ValueError]`";
    assert_eq!(
        notes(program),
        [
            format!("catch it with `try:` and `except OSError:`, {whole}"),
            format!("catch it with `try:` and `except OSError:`, {whole}"),
            format!("catch it with `try:` and `except ValueError:`, {whole}"),
        ]
    );
}

/// An error type the file has not imported is imported first; one it has imported is not.
#[test]
fn an_error_type_of_another_module_is_imported_first() {
    let program = r"
import linalg


def main():
    print(linalg.inv(Array([[1.0]])))
";
    let advice = "catch it with `try:` and `except LinAlgError:`, or let it pass on by declaring \
                  `-> Raises[None, LinAlgError]`";
    assert_eq!(
        notes(program),
        [format!(
            "write `from linalg import LinAlgError`, then {advice}"
        )]
    );
    let imported = program.replace(
        "import linalg",
        "import linalg\nfrom linalg import LinAlgError",
    );
    assert_eq!(notes(&imported), [advice]);
}

/// A list where an array is needed, a whole number stored among floats, and text joined to a
/// number each show the conversion.
#[test]
fn a_value_of_the_wrong_type_shows_its_conversion() {
    let program = r#"
def total(values: Array[f64, 1]) -> f64:
    return values.sum()


def main():
    readings = [1.0, 2.0]
    print(total(readings))
    print(total([1, 2]))
    grid = Array.zeros(3)
    counts = Array([1, 2])
    grid[0] = counts[0]
    print("n = " + 5)
    print(readings * 2.0)
"#;
    assert_eq!(
        notes(program),
        [
            "an array is made from a list: `Array(readings)`",
            "an array is made from a list: `Array([1, 2]).astype(f64)`",
            "convert it: `f64(counts[0])`",
            "write the number inside an f-string, `f\"n = {n}\"`, or turn text that holds a number into one: `int(text)`",
            "arithmetic on every element is an array's: make one from the list, `Array(values)`",
        ]
    );
}

/// A shape written as two arguments shows the form that works, and a row read as `NumPy` reads
/// it, `grid[row]`, is a view, so keeping it shows the copy to write.
#[test]
fn a_grid_shows_its_shape_and_its_rows() {
    let program = r"
Small = Fixed[f64, (2, 3)]


def main():
    wrong = Array.zeros(20, 30)
    grid = Array.zeros((20, 30))
    row = 4
    print(grid[row])
    kept = grid[row]
    print(Small.zeros()[2])
";
    let expected = r"
error: `Array.zeros` takes the shape as one tuple
 --> main.byn:5:29
  |
5 |     wrong = Array.zeros(20, 30)
  |                             ^^ a second length
  = note: write `Array.zeros((20, 30))`

error: a slice of an array cannot be kept
 --> main.byn:9:12
  |
9 |     kept = grid[row]
  |            ^^^^^^^^^ a view of the array's memory
  = note: a slice shows part of an array and holds no numbers of its own; to keep it, copy it: `kept = grid[row].copy()`

error: index 2 is out of range for dimension 0 of length 2
  --> main.byn:10:25
   |
10 |     print(Small.zeros()[2])
   |                         ^ an index from -2 to 1 fits";
    assert_eq!(check_one(program), expected.trim_start());
}

/// A call that no overload of a long list takes says what is wrong with it, and lists no
/// signatures: the note was 8,000 characters. Two plain numbers fit the form that takes `unit=`.
#[test]
fn a_call_of_many_overloads_names_what_it_lacks() {
    let program = r"
from astrobaryon.coordinates import SkyCoord


def main():
    print(SkyCoord(ra=10.68, dec=41.27))
";
    let expected = r"
error: no overload of `SkyCoord` takes these arguments
 --> main.byn:5:11
  |
5 |     print(SkyCoord(ra=10.68, dec=41.27))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
  = note: with these arguments it also needs `unit`";
    assert_eq!(check_one(program), expected.trim_start());
}

/// A keyword no overload has is named, with those there are.
#[test]
fn a_call_of_many_overloads_names_the_unknown_keyword() {
    let program = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord


def main():
    print(SkyCoord(ra=10.0 * u.deg, dec=41.0 * u.deg, colour="red"))
"#;
    let found = notes(program);
    assert_eq!(found.len(), 1);
    assert!(
        found[0].starts_with("there is no parameter `colour`; the parameters are `ra`, `dec`,"),
        "{}",
        found[0]
    );
}

/// A parameter without a type is offered the type of its default.
#[test]
fn an_untyped_parameter_is_offered_its_defaults_type() {
    let program = r#"
def show(verbose=False, name="a", count=3, scale=1.5):
    print(verbose, name, count, scale)
"#;
    assert_eq!(
        notes(program),
        [
            "every parameter's type is written: `verbose: bool`",
            "every parameter's type is written: `name: str`",
            "every parameter's type is written: `count: int`",
            "every parameter's type is written: `scale: f64`",
        ]
    );
}

/// A failed import is one error: nothing is said of what is read from it.
#[test]
fn a_failed_import_is_reported_alone() {
    let program = r#"
from missing import load


def main():
    table = load("stars.csv")
    print(table["mag"])
"#;
    assert_eq!(check_one(program).matches("error:").count(), 1);
}

/// A new column, `fig, ax`, `except Exception` and a list at the top of a module each show how
/// the same is done here.
#[test]
fn a_python_habit_shows_how_it_is_done_here() {
    let program = r#"
import byplot as plt


class Row(Struct):
    flux: f64


def main() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Row] = DataFrame.read_csv("a.csv")
    table["snr"] = table["flux"] / 2.0
    fig, ax = plt.subplots()
    try:
        print(int("1"))
    except Exception:
        print("no")
"#;
    assert_eq!(
        notes(program),
        [
            "its columns are `flux`",
            "a new column makes a new frame, and `table` moves into it: write `with_snr = table.assign(snr=table[\"flux\"] / 2.0)` and go on with `with_snr`",
            "a figure owns its axes: for one set write `ax = plt.axes()`, and for a grid `fig = plt.subplots(2, 2)`, then `fig.axes[0].plot(x, y)`; `plt.subplots(1, 1, figsize=(8.0, 6.0))` sets a size",
            "it is a base of a class, not a type; after `except`, name each error the block can raise: `except (OSError, ValueError):`",
        ]
    );
    let listed = notes("NAMES = [\"a\"]\n");
    assert_eq!(
        listed.last().map(String::as_str),
        Some(
            "write a function that gives it, `def make_names() -> list[str]:` with `return [\"a\"]`, \
             and call `make_names()` where `NAMES` is used; in a loop, call it once before"
        )
    );
    // In small letters the name is a built-in's, which a function of that name would hide.
    let hiding = notes("LIST = [1]\n");
    assert!(
        hiding
            .last()
            .is_some_and(|last| last.contains("`def make_list() -> list[int]:`")),
        "{hiding:?}"
    );
}

/// What stands at the top of a file and `Final` cannot hold is given by a function, whose type the
/// note writes when the value alone says it (roadmap 1.7.143).
#[test]
fn a_list_at_the_top_of_a_file_becomes_a_function() {
    for (value, given) in [
        ("[(1, 2.5), (3, 4.0)]", "list[tuple[int, float]]"),
        ("{\"a\": 1, \"b\": 2.5}", "dict[str, float]"),
        ("{True}", "set[bool]"),
        ("(1, \"a\")", "tuple[int, str]"),
        ("[1, \"a\"]", "list[...]"),
        ("[]", "list[...]"),
        ("{n: n for n in range(3)}", "dict[...]"),
    ] {
        let found = notes(&format!("table = {value}\n"));
        let expected = format!(
            "write a function that gives it, `def make_table() -> {given}:` with `return {value}`, \
             and call `make_table()` where `table` is used; in a loop, call it once before"
        );
        assert_eq!(found.last(), Some(&expected));
    }
    for (value, note) in [
        ("[1, 2]", "with `return [\"a\", \"b\"]`, and call it"),
        (
            "str(1)",
            "for any other value, write a function that gives it",
        ),
    ] {
        let found = notes(&format!("N: Final = {value}\n"));
        assert!(
            found.last().is_some_and(|last| last.contains(note)),
            "{found:?}"
        );
    }
}

/// Where a `bool` is needed, the note writes the comparison that Python's truth of the value
/// stands for, and what `not` stands for.
#[test]
fn a_value_tested_for_truth_gets_its_comparison() {
    let program = r#"
def main():
    word = "a"
    items = [1.5]
    seen: dict[str, int] = {}
    best: f64 | None = None
    count = 3
    if word:
        print(1)
    while items:
        print(2)
    if not seen or not word:
        print(3)
    if best:
        print(4)
    if count and count % 2:
        print(5)
    if word == "red" or "blue":
        print(6)
    if word != "red" or "blue":
        print(7)
    if word != "red" and "blue":
        print(8)
"#;
    assert_eq!(
        notes(program),
        [
            "write the test: `len(word) > 0`",
            "write the test: `len(items) > 0`",
            "write the test: `len(seen) == 0`",
            "write the test: `len(word) == 0`",
            "write the test: `best is not None`",
            "write the test: `count != 0`",
            "`and` and `or` take `bool`s and give a `bool`, never one of the values",
            "write the whole question again: `word == \"blue\"`",
            "write the whole question again, after `and`: `word != \"red\" and word != \"blue\"`",
            "write the whole question again: `word != \"blue\"`",
        ]
    );
}

/// The question to write again is the one before the value, and never one with `in` or `is`, which
/// would not ask for a number or a text: `x in 5`.
#[test]
fn the_question_before_a_value_is_written_again() {
    let program = r#"
def check(x: int, y: int, name: str | None):
    if x == 1 or y == 2 or 3:
        print(1)
    if x in [1, 2] or 5:
        print(2)
    if x not in [1, 2] and 5:
        print(3)
    if name is None or "Vega":
        print(4)
    if x == 1 or y in [2] or 3:
        print(5)
"#;
    let whole = "`and` and `or` take `bool`s and give a `bool`, never one of the values";
    assert_eq!(
        notes(program),
        [
            "write the whole question again: `y == 3`",
            whole,
            whole,
            whole,
            whole
        ]
    );
}

/// A function without a return type is reported where it returns, and not again by each caller
/// that uses what it gives.
#[test]
fn a_missing_return_type_is_reported_once() {
    let program = r#"
def totals(rows: list[f64]):
    found = {"all": 0.0}
    for row in rows:
        found["all"] += row
    return found


def pair():
    return 1, 2


def named(n: int):
    if n == 0:
        return None
    return "a"


def main():
    print(totals([1.0])["all"] + 1.0, named(2))
    for name in totals([2.0]):
        print(name)
    print(pair()[0] + 1)
"#;
    assert_eq!(
        notes(program),
        [
            "declare what it returns: `-> dict[str, f64]`",
            "declare what it returns: `-> tuple[i64, i64]`",
            "declare what it returns: `-> str`",
        ]
    );
}

/// A function with no return type may end with an operator of a class that gives nothing, as it may
/// with a call that does.
#[test]
fn an_operator_that_gives_nothing_ends_a_function() {
    let program = r"
class Log(Struct):
    lines: list[str]

    def __add__(self, other: Log):
        print(len(self.lines) + len(other.lines))


def both(a: Log, b: Log):
    return a + b


def main():
    both(Log([]), Log([]))
";
    assert_eq!(notes(program), Vec::<String>::new());
}

/// The `Raises` that an unhandled error asks for has the type the function returns, declared or
/// not, and says so when that type is not known.
#[test]
fn an_unhandled_error_names_an_undeclared_return_type() {
    let program = r"
def lines(path: str):
    found = open(path).read().splitlines()
    return [line.strip() for line in found]


def table(path: str):
    found = {}
    print(open(path).read())
    return found


def main():
    pass
";
    let whole = "catch it with `try:` and `except OSError:`, or let it pass on by declaring";
    assert_eq!(
        notes(program),
        [
            format!("{whole} `-> Raises[list[str], OSError]`"),
            format!("{whole} `-> Raises[list[str], OSError]`"),
            "declare what it returns: `-> list[str]`".to_owned(),
            "for example `counts: dict[str, i64] = {}`".to_owned(),
            format!("{whole} `-> Raises[T, OSError]`, with what the function returns for `T`"),
            format!("{whole} `-> Raises[T, OSError]`, with what the function returns for `T`"),
        ]
    );
}

/// Error types separated by commas are joined in the note, and then count as declared.
#[test]
fn error_types_separated_by_commas_are_joined() {
    let program = r"
def read(path: str) -> Raises[int, OSError, ValueError]:
    return int(open(path).read())


def main():
    pass
";
    assert_eq!(
        check_one(program),
        "error: `Raises` takes its error types as one union
 --> main.byn:1:24
  |
1 | def read(path: str) -> Raises[int, OSError, ValueError]:
  |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ separated by commas
  = note: join them with `|`: `Raises[int, OSError | ValueError]`"
    );
}

/// A class whose fields only `__init__` names, as in Python: each is reported once, with the
/// line that declares it, and the methods that read it add nothing.
#[test]
fn fields_that_only_initializers_name_are_reported_once() {
    let program = r#"
class Account(Struct):
    def __init__(self, owner: str, balance: int):
        self.owner = owner
        self.balance = balance
        self.last = None

    def shown(self) -> str:
        return f"{self.owner} has {self.balance}"


def main():
    account = Account("Ann", 5)
    print(account.shown(), account.balance)
"#;
    let above = "the class declares its fields above `__init__`, each on a line with its type:";
    assert_eq!(
        notes(program),
        [
            format!("{above} `owner: str`"),
            format!("{above} `balance: i64`"),
            format!("{above} `last: f64 | None`"),
        ]
    );
}

/// The struct being built is the first parameter of its `__init__`, whatever its name.
#[test]
fn a_field_set_on_another_struct_by_an_initializer_is_reported() {
    let program = r"
class B(Struct):
    y: int


class A(Struct):
    x: int

    def __init__(this, self: InOut[B]):
        this.x = 1
        self.y = 2


def main():
    b = B(1)
    a = A(b)
    print(a.y)
";
    let found = check_one(program);
    assert!(found.contains("`A` has no field or method `y`"), "{found}");
}

/// The `__init__` of an error type is a method like any other, so a field it sets that the class
/// does not declare is an error where it is set.
#[test]
fn a_field_that_an_error_types_initializer_names_is_reported() {
    let program = r#"
class Oops(Exception):
    code: int

    def __init__(self: InOut[Self], code: int):
        self.code = code
        self.text = "x"


def main():
    print(Oops(3).code)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `Oops` has no field or method `text`
 --> main.byn:6:9
  |
6 |         self.text = "x"
  |         ^^^^^^^^^ not defined on this struct
  = note: a struct has the fields its class declares, and an assignment adds none: declare it in the class with its type, such as `count: i64 = 0`"#
    );
}

/// An exception with only `pass` that is raised with a message, `type(value)`, and a record
/// written as a `dict` each show the class to write.
#[test]
fn python_classes_and_records_show_what_to_write() {
    let program = r#"
class Broke(Exception):
    pass


def main():
    item = {"name": "bolt", "price": 0.25}
    print(type(item))
    try:
        raise Broke("no money")
    except Broke:
        print(len(item))
"#;
    assert_eq!(
        notes(program),
        [
            "a dict maps every key to one type; for facts about one thing, write a class with a field \
             for each: `class Star(Struct):`",
            "a variable's type is known when compiling, and never changes; `match` tells the members \
             of a union apart",
            "give the class a field for what it carries: write `message: str` in its body",
        ]
    );
}

/// The call that ends a Python program, a variable filled in later, and names of Python's
/// modules that Baryon spells another way.
#[test]
fn the_shape_of_a_python_program_is_explained() {
    let program = r"
import argparse
import re


def search(pattern) -> Raises[None, re.error]:
    print(pattern)


def main():
    parser = argparse.ArgumentParser()
    best = None
    print(best[0])


main()
";
    assert_eq!(
        notes(program),
        [
            "the program starts at its `main` function; remove this line",
            "every parameter's type is written: `pattern: str`",
            "it is `re.PatternError` here, and only `re.try_compile` raises it",
            "the arguments are the fields of a class, `class Options(Struct, Fields):` with \
             `path: str` and `lines: int = 10`, and `options = argparse.parse_args(Options)` \
             reads them",
            "a variable filled in later is declared with what it will hold, such as \
             `best: list[f64] | None = None`",
        ]
    );
}

/// An argument whose place is another one's in `AstroPy` or matplotlib is given by name alone, so a
/// moved program cannot set the wrong one in silence (roadmap 4.2.19.28).
#[test]
fn arguments_with_another_place_in_astropy_are_named() {
    let program = r#"
import byplot as plt
from astrobaryon.convolution import convolve_fft


def main() -> Raises[None, ValueError | IndexError]:
    x = Array([1.0, 2.0, 3.0])
    smooth = convolve_fft(x, x, "fill", 0.0, "interpolate", True, 1e-8, False, None, True, False)
    ax = plt.axes()
    ax.errorbar(x, x, x, x, "o", "red")
"#;
    let report = check_one(program);
    assert_eq!(report.matches("error:").count(), 2, "{report}");
    let convolve = "write `convolve_fft(x, x, \"fill\", 0.0, \"interpolate\", True, 1e-8, False, \
                    None, True, fft_pad=False)`";
    let errorbar = "write `ax.errorbar(x, x, x, x, \"o\", color=\"red\")`";
    assert!(report.contains(convolve), "{report}");
    assert!(report.contains(errorbar), "{report}");
}

/// matplotlib's `top = ax.twiny()` cannot be, since a value has one owner, so the error writes the
/// form Baryon has, for `twinx` too, and the axes cannot be used once they are attached
/// (decision 0046).
#[test]
fn matplotlibs_twin_axes_show_how_to_attach_them() {
    let program = r"
import byplot as plt


def main():
    ax = plt.axes()
    top = ax.twiny()
    right = ax.twinx()
";
    assert_eq!(
        notes(program),
        [
            "draw the second axes, then attach them: `top = plt.axes()`, `top.plot(x, y)`, then `ax.twiny(top)`",
            "draw the second axes, then attach them: `right = plt.axes()`, `right.plot(x, y)`, then `ax.twinx(right)`",
        ]
    );
    let late = r#"
import byplot as plt


def main():
    ax = plt.axes()
    top = plt.axes()
    ax.twiny(top)
    top.set_xlabel("late")
"#;
    assert_eq!(
        notes(late),
        [
            "a value has one owner, so once it is moved `top` no longer holds it; to keep both, move a copy: `ax.twiny(top.copy())`"
        ]
    );
}

/// The error for a column that a frame does not have yet gives the line to write, with the
/// calculation in it: one value for every row, a column that is copied, a name that no argument
/// can have, a calculation on two lines, and a name that gives no line.
#[test]
fn a_new_column_shows_the_line_to_write() {
    let program = r#"
def main():
    df = DataFrame({"price": [1.0, 2.0], "number": [3, 4]})
    df["total"] = df["price"] * 2.0
    df["currency"] = "EUR"
    df["unit price"] = df["price"] + 0.0
    df["class"] = df["number"] > 3
    df["sum"] = (df["price"]
        + 1.0)
    df["%"] = 1.0
    df["price"] = 7.0
"#;
    let columns = "its columns are `price`, `number`";
    let line = |call: &str, name: &str, after: &str| {
        format!(
            "a new column makes a new frame, and `df` moves into it: \
             write `{name} = df.assign({call})` and go on with `{name}`{after}"
        )
    };
    let renamed = "; `assign` takes a column's name as Python writes a variable's";
    assert_eq!(
        notes(program),
        [
            columns,
            &line("total=df[\"price\"] * 2.0", "with_total", ""),
            columns,
            &line("currency=\"EUR\"", "with_currency", ""),
            columns,
            &line("unit_price=df[\"price\"] + 0.0", "with_unit_price", renamed),
            columns,
            &line("class_=df[\"number\"] > 3", "with_class_", renamed),
            columns,
            &line("sum=...", "with_sum", ""),
            columns,
            "to set every row, assign to a slice of the column: `df[\"price\"][:] = 7.0`",
        ]
    );
    let copied = r#"
def main():
    df = DataFrame({"price": [1.0, 2.0]})
    df["old"] = df["price"]
"#;
    assert_eq!(
        notes(copied)[1],
        line("old=df[\"price\"].copy()", "with_old", "")
    );
}
