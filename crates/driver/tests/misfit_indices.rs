//! An index that a value cannot take whatever it is, and the call of a module: mistakes of the first
//! hour with a language near to Python. Each passed `baryon check` and stopped the build with a
//! message about the compiler instead of the program (roadmap 1.9.2280).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean.
fn check(text: &str) -> String {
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

/// A list and a text take one index, one quantity none, `...` is shown as the `:` it stands for, and
/// a module called for the function or class of its name names that one.
#[test]
fn a_misfit_index_and_a_called_module_say_what_to_write() {
    let program = r#"import astrobaryon.units as u
import math
import random
import time


def main():
    rows = [[1.0, 2.0], [3.0, 4.0]]
    grid = Array(rows)
    print(rows[0, 1], rows[:, 0], "ab"[0, 1], rows[...])
    print(grid[..., 0], grid[0][...])
    length = 2.0 * u.m
    print(length[0], len(length))
    print(time(), math(2.0), random())
"#;
    let expected = r#"error: `list[list[f64]]` takes one index, found 2
  --> main.byn:10:11
   |
10 |     print(rows[0, 1], rows[:, 0], "ab"[0, 1], rows[...])
   |           ^^^^^^^^^^ one index too many
   = note: give each level its own brackets, `rows[0][1]`, or make an array, which takes `[i, j]`

error: `list[list[f64]]` takes one index, found 2
  --> main.byn:10:23
   |
10 |     print(rows[0, 1], rows[:, 0], "ab"[0, 1], rows[...])
   |                       ^^^^^^^^^^ one index too many
   = note: a row or a column is a slice of an array, `Array(rows)[:, 0]`; of a list it is `[row[0] for row in rows]`

error: `str` takes one index, found 2
  --> main.byn:10:35
   |
10 |     print(rows[0, 1], rows[:, 0], "ab"[0, 1], rows[...])
   |                                   ^^^^^^^^^^ one index too many

error: `...` cannot index a value of type `list[list[f64]]`
  --> main.byn:10:52
   |
10 |     print(rows[0, 1], rows[:, 0], "ab"[0, 1], rows[...])
   |                                                    ^^^ not an array
   = note: `...` stands for the dimensions of an array that are not written

error: `...` in a subscript is not built yet
  --> main.byn:11:16
   |
11 |     print(grid[..., 0], grid[0][...])
   |                ^^^ not built yet
   = note: write the `:` it stands for: `grid[:, 0]`

error: `...` in a subscript is not built yet
  --> main.byn:11:33
   |
11 |     print(grid[..., 0], grid[0][...])
   |                                 ^^^ not built yet
   = note: write the `:` it stands for: `grid[0][:]`

error: a value of type `Quantity[f64, m]` cannot be indexed
  --> main.byn:13:11
   |
13 |     print(length[0], len(length))
   |           ^^^^^^^^^ not a sequence
   = note: it is one quantity; an array of them, `Array([1.0, 2.0]) * u.m`, has items

error: a value of type `Quantity[f64, m]` has no length
  --> main.byn:13:26
   |
13 |     print(length[0], len(length))
   |                          ^^^^^^ not a sequence
   = note: `len` takes a `str`, a `list`, a `dict`, an array or a frame

error: `time` is a module and cannot be called
  --> main.byn:14:11
   |
14 |     print(time(), math(2.0), random())
   |           ^^^^^^ a module
   = note: call the one inside it, `time.time(...)`, or import that: `from time import time`

error: `math` is a module and cannot be called
  --> main.byn:14:19
   |
14 |     print(time(), math(2.0), random())
   |                   ^^^^^^^^^ a module
   = note: call a function of it: `math.name(...)`

error: `random` is a module and cannot be called
  --> main.byn:14:30
   |
14 |     print(time(), math(2.0), random())
   |                              ^^^^^^^^ a module
   = note: every random number comes from a generator you make with its seed: `rng = random.Random(42)`, then `rng.random(...)` gives Python's numbers for that seed"#;
    assert_eq!(check(program), expected);
}
