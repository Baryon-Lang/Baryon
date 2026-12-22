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

/// A loop over `enumerate`, `zip` or `reversed` of a collection, however the calls nest,
/// borrows that collection as the bare loop does (roadmap 1.9.98), so the body cannot replace
/// it, which would leave the loop reading a freed or shorter buffer. The error is the bare
/// loop's. A dict's views are refused inside them as well (roadmap 1.9.2074).
#[test]
fn loops_over_wrapped_collections_are_reported() {
    assert_eq!(check_one(WRAPPED), WRAPPED_DIAGNOSTICS);
}

/// The program of [`loops_over_wrapped_collections_are_reported`].
const WRAPPED: &str = r#"
class Box(Struct):
    names: list[str]


def clear(xs: InOut[list[str]]):
    xs = ["z"]


def run(ss: InOut[list[str]], ts: list[str], box: InOut[Box], a: InOut[Array[f64, 1]]):
    for i, s in enumerate(ss):
        clear(ss)
    for x, s in zip(ts, ss):
        ss = ["z"]
    for s in reversed(ss):
        clear(ss)
    for i, (x, s) in enumerate(zip(ts, reversed(ss)), start=1):
        clear(ss)
    for i, name in enumerate(box.names):
        clear(box.names)
    for i, v in enumerate(a):
        a = Array([1.0])
    for i, s in enumerate(ss):
        clear(box.names)


def tally(d: InOut[dict[str, i64]], m: InOut[Array[f64, 2]]):
    for i, (k, v) in enumerate(d.items()):
        d["c"] = 3
    for i, row in enumerate(m.T):
        m = Array([[5.0]])
"#;

/// What [`loops_over_wrapped_collections_are_reported`] reports.
const WRAPPED_DIAGNOSTICS: &str = r#"error: `ss` cannot be changed while a loop goes over it
  --> main.byn:11:15
   |
11 |         clear(ss)
   |               ^^ changed here
  ::: main.byn:10:27
   |
10 |     for i, s in enumerate(ss):
   |                           -- the loop goes over `ss` here
   = note: loop over the indices instead: `for i in range(len(ss)):`

error: `ss` cannot be changed while a loop goes over it
  --> main.byn:13:9
   |
13 |         ss = ["z"]
   |         ^^ changed here
  ::: main.byn:12:25
   |
12 |     for x, s in zip(ts, ss):
   |                         -- the loop goes over `ss` here
   = note: loop over the indices instead: `for i in range(len(ss)):`

error: `ss` cannot be changed while a loop goes over it
  --> main.byn:15:15
   |
15 |         clear(ss)
   |               ^^ changed here
  ::: main.byn:14:23
   |
14 |     for s in reversed(ss):
   |                       -- the loop goes over `ss` here
   = note: loop over the indices instead: `for i in range(len(ss)):`

error: `ss` cannot be changed while a loop goes over it
  --> main.byn:17:15
   |
17 |         clear(ss)
   |               ^^ changed here
  ::: main.byn:16:49
   |
16 |     for i, (x, s) in enumerate(zip(ts, reversed(ss)), start=1):
   |                                                 -- the loop goes over `ss` here
   = note: loop over the indices instead: `for i in range(len(ss)):`

error: `box.names` cannot be changed while a loop goes over it
  --> main.byn:19:15
   |
19 |         clear(box.names)
   |               ^^^^^^^^^ changed here
  ::: main.byn:18:30
   |
18 |     for i, name in enumerate(box.names):
   |                              --------- the loop goes over `box.names` here
   = note: loop over the indices instead: `for i in range(len(box.names)):`

error: `a` cannot be changed while a loop goes over it
  --> main.byn:21:9
   |
21 |         a = Array([1.0])
   |         ^ changed here
  ::: main.byn:20:27
   |
20 |     for i, v in enumerate(a):
   |                           - the loop goes over `a` here
   = note: loop over the indices instead: `for i in range(len(a)):`

error: `enumerate` of a `dict` is not built yet
  --> main.byn:27:32
   |
27 |     for i, (k, v) in enumerate(d.items()):
   |                                ^^^^^^^^^ not built yet
   = note: put its keys in a list first: `[key.copy() for key in d]`, or `[key for key in d]` where the keys are numbers

error: `d` cannot be changed while a loop goes over it
  --> main.byn:28:9
   |
28 |         d["c"] = 3
   |         ^^^^^^ changed here
  ::: main.byn:27:32
   |
27 |     for i, (k, v) in enumerate(d.items()):
   |                                - the loop goes over `d` here
   = note: loop over a copy instead: `for k in d.copy():`

error: a loop over an array of rank 2 or more is not built yet
  --> main.byn:29:29
   |
29 |     for i, row in enumerate(m.T):
   |                             ^^^ its rows
   = note: count the rows: `for i in range(a.shape[0])`, and read `a[i, :]`

error: `m.T` cannot be changed while a loop goes over it
  --> main.byn:30:9
   |
30 |         m = Array([[5.0]])
   |         ^ changed here
  ::: main.byn:29:29
   |
29 |     for i, row in enumerate(m.T):
   |                             --- the loop goes over `m.T` here
   = note: loop over the indices instead: `for i in range(len(m.T)):`"#;

/// Setting a field of `self` inside `__init__` is a change like any other, so a loop over the
/// field refuses it (roadmap 1.9.1161, Neon's issue #1588). Before, the store skipped the
/// loop's borrow: the loop went on over freed text and a freed list. Setting a field that no
/// loop walks, and reading a field to set it again, stay clean.
#[test]
fn a_field_set_again_in_init_while_a_loop_goes_over_it_is_reported() {
    let program = r#"
class Holder(Struct):
    text: str
    xs: list[str]
    n: i64

    def __init__(self) -> None:
        self.text = "hello " + "heap_text"
        for ch in self.text:
            self.text = "z"
            print("text ch:", ch)
        self.xs = ["first " + "heap_1"]
        self.n = 0
        for x in self.xs:
            self.n = self.n + len(x)
        for elem in self.xs:
            self.xs = ["only " + "heap_3"]
            print("list elem:", elem)
        self.text = self.text + "!"


def main() -> None:
    h = Holder()
    print(len(h.text), len(h.xs), h.n)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `self.text` cannot be changed while a loop goes over it
 --> main.byn:9:13
  |
9 |             self.text = \"z\"
  |             ^^^^^^^^^ changed here
 ::: main.byn:8:19
  |
8 |         for ch in self.text:
  |                   --------- the loop goes over `self.text` here
  = note: loop over the indices instead: `for i in range(len(self.text)):`

error: `self.xs` cannot be changed while a loop goes over it
  --> main.byn:16:13
   |
16 |             self.xs = [\"only \" + \"heap_3\"]
   |             ^^^^^^^ changed here
  ::: main.byn:15:21
   |
15 |         for elem in self.xs:
   |                     ------- the loop goes over `self.xs` here
   = note: loop over the indices instead: `for i in range(len(self.xs)):`"
    );
}

/// A narrowed field moved takes its whole variable, so moving `ob.ys` inside a loop over
/// `ob.xs` frees the list the loop walks (roadmap 1.9.1167, Neon's issue #1596). Before, the
/// loop's borrow was checked against overlapping places only, and the loop read freed text.
#[test]
fn a_narrowed_field_moved_in_a_loop_over_another_is_reported() {
    let program = r#"
class Box(Struct):
    xs: list[str]
    ys: list[i64]


def main():
    ob: Box | None = Box(["hello world 12345678901234567890", "second"], [1, 2, 3])
    if ob is not None:
        for v in ob.xs:
            z = ob.ys
            print(v, len(z))
            break
"#;
    assert_eq!(
        check_one(program),
        "\
error: `ob.ys` cannot be moved while a loop goes over `ob.xs`
  --> main.byn:10:17
   |
10 |             z = ob.ys
   |                 ^^^^^ moved here
  ::: main.byn:9:18
   |
 9 |         for v in ob.xs:
   |                  ----- the loop goes over `ob.xs` here
   = note: `ob` was narrowed from `None`, so moving a field of it takes all of `ob`; move a copy instead: `ob.ys.copy()`"
    );
}
