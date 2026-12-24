//! What the compiler says when an array with missing values is given to a function of plain arrays
//! (roadmap 3.13.39). The test compares the full rendered text of every diagnostic.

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

/// A function of plain arrays says how to make one of a column that may hold `None`: a
/// parameter, an overloaded method and `sqrt` alike.
#[test]
fn an_array_with_gaps_is_filled_first() {
    let program = r#"
from math import sqrt
from stats import median

class Plot(Struct):
    lines: int

    def draw(self: InOut[Self], y: Array[f64, 1]) -> None:
        self.lines += len(y)

    def draw(self: InOut[Self], x: Array[f64, 1], y: Array[f64, 1]) -> None:
        self.lines += len(x) + len(y)

def first(counts: Array[i64, 1]) -> int:
    return counts[0]

def longest(names: Array[str, 1]) -> int:
    return len(names)

def main() -> None:
    levels: Array[f64 | None, 1] = Array([1.0, None])
    counts = Array([1, None])
    names = Array(["a", None])
    print(sqrt(levels), median(levels), first(counts), longest(names))
    plot = Plot(0)
    plot.draw(levels)
    plot.draw(levels, y=levels)
    plot.draw(levels.dropna())
"#;
    assert_eq!(
        check_one(program),
        r"error: `sqrt` takes a real number, not `Array[f64 | None, 1]`
  --> main.byn:23:16
   |
23 |     print(sqrt(levels), median(levels), first(counts), longest(names))
   |                ^^^^^^ not an integer or a float
   = note: `levels.dropna()` leaves the missing values out, and `levels.fillna(nan)`, after `from math import nan`, puts NaN in their place

error: `a` has type `Array[f64, 1]`, found `Array[f64 | None, 1]`
  --> main.byn:23:32
   |
23 |     print(sqrt(levels), median(levels), first(counts), longest(names))
   |                                ^^^^^^ type `Array[f64 | None, 1]`
   = note: `levels.dropna()` leaves the missing values out, and `levels.fillna(nan)`, after `from math import nan`, puts NaN in their place

error: `counts` has type `Array[i64, 1]`, found `Array[i64 | None, 1]`
  --> main.byn:23:47
   |
23 |     print(sqrt(levels), median(levels), first(counts), longest(names))
   |                                               ^^^^^^ type `Array[i64 | None, 1]`
   = note: `counts.dropna()` leaves the missing values out, and `counts.fillna(0)` puts a number in their place

error: `names` has type `Array[str, 1]`, found `Array[str | None, 1]`
  --> main.byn:23:64
   |
23 |     print(sqrt(levels), median(levels), first(counts), longest(names))
   |                                                                ^^^^^ type `Array[str | None, 1]`
   = note: `names.dropna()` leaves the missing values out

error: no overload of `draw` takes these arguments
  --> main.byn:25:5
   |
25 |     plot.draw(levels)
   |     ^^^^^^^^^^^^^^^^^ no overload fits
   = note: `levels.dropna()` leaves the missing values out, and `levels.fillna(nan)`, after `from math import nan`, puts NaN in their place

error: no overload of `draw` takes these arguments
  --> main.byn:26:5
   |
26 |     plot.draw(levels, y=levels)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `levels.dropna()` leaves the missing values out, and `levels.fillna(nan)`, after `from math import nan`, puts NaN in their place"
    );
}
