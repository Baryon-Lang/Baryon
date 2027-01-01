//! What the compiler says to lines that scripts of data analysis bring from `NumPy`, `SciPy` and
//! pandas (roadmap 1.7.184), end to end: the rendered diagnostics are compared in full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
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

/// The notes alone of every diagnostic of the program `text`, in order.
fn notes(text: &str) -> Vec<String> {
    let notes = check_one(text);
    let lines = notes.lines().map(str::trim_start);
    lines
        .filter_map(|line| line.strip_prefix("= note: "))
        .map(str::to_owned)
        .collect()
}

/// `round(value, digits)` takes a number. An array and a frame round by their method, which the
/// note names; before, each of these passed the check and stopped the build.
#[test]
fn only_a_number_is_rounded_by_the_built_in() {
    let program = r#"
class Star(Struct):
    mass: f64

def main():
    a = Array([[1.25, 2.0], [3.5, 0.5]])
    df = DataFrame({"a": [1.25, 2.5]})
    print(round(a, 1))
    print(round(a @ a, 1), round(df, 1), round(df["a"], 1))
    print(round([1.5], 1), round("a", 1), round((1.5, 2.5), 1), round({"a": 1.5}, 1))
    print(round(Star(1.0), 1), round(a[0, 0], 1), round(12, -1))
"#;
    let found = check_one(program);
    assert!(
        found.starts_with(
            r"error: `round` takes a number, found `Array[f64, 2]`
 --> main.byn:7:17
  |
7 |     print(round(a, 1))
  |                 ^ not a number
  = note: it is a method there, `a.round(...)`, as in NumPy and pandas
"
        ),
        "{found}"
    );
    assert_eq!(found.matches("error: `round` takes a number").count(), 9);
    assert_eq!(found.matches("error:").count(), 9);
    assert_eq!(
        notes(program)[1..],
        [
            "it is a method there, `(a @ a).round(...)`, as in NumPy and pandas",
            "it is a method there, `df.round(...)`, as in NumPy and pandas",
            "it is a method there, `df[\"a\"].round(...)`, as in NumPy and pandas",
        ]
    );
}

/// `SciPy`'s results unpack and are read by name; here each is a class, whose fields the note
/// lists. A field whose name starts with `_` is not one of them.
#[test]
fn the_parts_of_a_result_are_fields() {
    let program = r#"
import signal
import stats

class Star(Struct):
    name: str
    mass: f64

def main():
    a = Array([1.0, 2.5, 1.0, 3.0, 0.5])
    t, p = stats.ttest_ind(a, a)
    peaks, found = signal.find_peaks(a, height=1.0)
    print(found["peak_heights"])
    star = Star("Vega", 2.1)
    print(star["size"])
"#;
    assert_eq!(
        check_one(program),
        r#"error: a value of type `TtestResult` cannot be unpacked into 2 names
  --> main.byn:10:5
   |
10 |     t, p = stats.ttest_ind(a, a)
   |     ^^^^ does not match the value
   = note: its parts are fields: give the whole one name, `result = ...`, then read `result.statistic`, `result.pvalue` and `result.df`

error: a value of type `PeakProperties` cannot be indexed
  --> main.byn:12:11
   |
12 |     print(found["peak_heights"])
   |           ^^^^^^^^^^^^^^^^^^^^^ not a sequence
   = note: it is a field: `found.peak_heights`

error: a value of type `Star` cannot be indexed
  --> main.byn:14:11
   |
14 |     print(star["size"])
   |           ^^^^^^^^^^^^ not a sequence
   = note: a class has fields, read as `star.name`: `name`, `mass`"#
    );
}

/// A function that `NumPy`'s users import by name, and pandas's `crosstab` and `loc`, say where
/// their job is done.
#[test]
fn a_name_says_where_its_job_is_done() {
    let program = r#"
def main():
    a = Array([1.0, 2.0])
    df = DataFrame({"a": [1.25, 2.5]})
    print(linspace(0.0, 1.0, 5), full(3, 1.0), array([1.0]))
    print(np.abs(a), np.trapezoid(a, a), crosstab(df["a"], df["a"]))
    print(df.loc[1])
"#;
    assert_eq!(
        notes(program),
        [
            "NumPy's `linspace` is a function of `Array`: `Array.linspace(...)`",
            "NumPy's `full` is `fill` here: `Array.fill((2, 3), 7.5)`",
            "NumPy's `array` is `Array` here: `Array([1.0, 2.0])`",
            "it is built in, with no prefix: `abs(a)`",
            "it is in `integrate` here: `from integrate import trapezoid`, then `trapezoid(y, x)`",
            "count the rows of each pair: `df.groupby([\"a\", \"b\"]).size()`, one row for each pair",
            "rows are chosen by a mask, `df[df[\"a\"] > 1.0]`, columns by a list, \
             `df[[\"a\", \"b\"]]`, one column of some rows by both, `df[\"b\"][df[\"a\"] > 1.0]`, \
             one value by its column and row, `df[\"a\"][i]`, and one row as a frame by a slice: \
             `df[i:i + 1]`",
        ]
    );
}
