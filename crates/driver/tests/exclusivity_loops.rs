//! Exclusivity in loops, end to end, through every stage up to the type checker: a loop may
//! not change the collection it walks, and a loop variable that borrows an element ends its
//! borrow with the loop.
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

/// A loop over the indices that changes elements, a loop that reads non-copy elements and
/// copies one to keep, a loop over one field that changes another, and a loop over a
/// temporary.
#[test]
fn loops_that_leave_their_collection_alone_check_clean() {
    let program = r"
class Atoms(Struct):
    positions: Array[f64, 1]
    forces: Array[f64, 1]


def run(atoms: InOut[Atoms], rows: InOut[list[Array[f64, 1]]], n: i64) -> f64:
    total = 0.0
    for i in range(len(rows)):
        rows[i][0] = 0.0
    kept: list[Array[f64, 1]] = []
    for row in rows:
        total += row.sum()
        kept.append(row.copy())
    for x in atoms.positions:
        atoms.forces[0] += x
    for k in range(n):
        rows.append(atoms.forces.copy())
    return total
";
    assert_eq!(check_one(program), "");
}

/// Appending to, assigning an element of, and moving the collection a loop goes over, from
/// its body and from a nested loop's body; and changing and moving a loop variable that
/// borrows a non-copy element.
#[test]
fn loops_that_change_their_collection_are_reported() {
    let program = r"
def keep(values: Owned[list[Array[f64, 1]]]):
    pass


def run(rows: InOut[list[Array[f64, 1]]], values: InOut[list[f64]]):
    for v in values:
        values.append(v * 2.0)
        values[0] = 1.0
    for row in rows:
        for v in values:
            rows.append(row.copy())
        row[0] = 1.0
        kept = row
    for row in rows:
        keep(rows)
";
    assert_eq!(
        check_one(program),
        r"error: `values` cannot be changed while a loop goes over it
 --> main.byn:7:9
  |
7 |         values.append(v * 2.0)
  |         ^^^^^^ changed here
 ::: main.byn:6:14
  |
6 |     for v in values:
  |              ------ the loop goes over `values` here
  = note: loop over the indices instead: `for i in range(len(values)):`

error: `values` cannot be changed while a loop goes over it
 --> main.byn:8:9
  |
8 |         values[0] = 1.0
  |         ^^^^^^^^^ changed here
 ::: main.byn:6:14
  |
6 |     for v in values:
  |              ------ the loop goes over `values` here
  = note: loop over the indices instead: `for i in range(len(values)):`

error: `rows` cannot be changed while a loop goes over it
  --> main.byn:11:13
   |
11 |             rows.append(row.copy())
   |             ^^^^ changed here
  ::: main.byn:9:16
   |
 9 |     for row in rows:
   |                ---- the loop goes over `rows` here
   = note: loop over the indices instead: `for i in range(len(rows)):`

error: `row` borrows an element of `rows`, so it cannot be changed
  --> main.byn:12:9
   |
12 |         row[0] = 1.0
   |         ^^^^^^ changed here
   = note: work on a copy, `row.copy()`, or loop over the indices to change the element: `for i in range(len(rows)):`

error: `row` borrows an element of `rows`, so it cannot be moved
  --> main.byn:13:16
   |
13 |         kept = row
   |                ^^^ moved here
   = note: to keep the element, keep a copy: `row.copy()`

error: `rows` cannot be moved while a loop goes over it
  --> main.byn:15:14
   |
15 |         keep(rows)
   |              ^^^^ moved here
  ::: main.byn:14:16
   |
14 |     for row in rows:
   |                ---- the loop goes over `rows` here
   = note: loop over the indices instead: `for i in range(len(rows)):`"
    );
}

/// A loop variable that borrows an element holds nothing once its loop ends (roadmap 1.13.9):
/// a read of it before it is assigned again is reported, on any path that skips the
/// assignment. Assigning it before or after the loop, reading a copy kept inside it, and a
/// variable of a copy type, which keeps its last value as in Python, all check clean.
#[test]
fn loop_variables_that_borrow_end_with_their_loop() {
    let program = r#"
def run(names: list[str], pairs: list[tuple[str, f64]], grid: list[list[f64]]) -> f64:
    name = "none"
    print(name)
    for name in names:
        print(name)
    print(name)
    weight = 0.0
    for label, weight in pairs:
        print(weight)
    print(label, weight)
    for row in grid:
        print(len(row))
    if len(grid) > 1:
        row = [0.0]
    print(row)
    last = ""
    for name in names:
        last = name.copy()
    name = last.copy()
    print(name, last)
    total = 0.0
    x = 0.0
    for x in [1.0, 2.0]:
        total += x
    return total + x
"#;
    assert_eq!(
        check_one(program),
        "error: `name` is read after its loop ended
 --> main.byn:6:11
  |
6 |     print(name)
  |           ^^^^ read after the loop
 ::: main.byn:4:9
  |
4 |     for name in names:
  |         ---- `name` borrows each element only while the loop runs
  = note: to keep an element, copy it inside the loop: `last = name.copy()`

error: `label` is read after its loop ended
  --> main.byn:10:11
   |
10 |     print(label, weight)
   |           ^^^^^ read after the loop
  ::: main.byn:8:9
   |
 8 |     for label, weight in pairs:
   |         ----- `label` borrows each element only while the loop runs
   = note: to keep an element, copy it inside the loop: `last = label.copy()`

error: `row` is read after its loop ended
  --> main.byn:15:11
   |
15 |     print(row)
   |           ^^^ read after the loop
  ::: main.byn:11:9
   |
11 |     for row in grid:
   |         --- `row` borrows each element only while the loop runs
   = note: to keep an element, copy it inside the loop: `last = row.copy()`"
    );
}
