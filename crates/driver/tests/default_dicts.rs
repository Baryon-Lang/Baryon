//! What `collections.defaultdict` and `collections.deque` refuse (roadmap 1.7.112), each with its
//! full message.

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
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

/// Reading a `defaultdict` by index adds the missing key, so a read-only parameter cannot be, a
/// loop over it cannot, and a factory gives the type the values have.
#[test]
fn what_a_defaultdict_refuses_says_what_to_write() {
    let program = r#"
from collections import defaultdict


def show(d: defaultdict[str, list[int]]) -> int:
    return len(d["a"])


def main():
    d: defaultdict[str, list[int]] = defaultdict(list)
    for k in d:
        d["z"].append(len(k))
    n: defaultdict[str, int] = defaultdict(list)
    m = defaultdict(int)
"#;
    assert_eq!(check_one(program), REFUSED);
}

/// With the types written in the call, what makes a value is still checked against them.
#[test]
fn written_types_are_checked_against_what_makes_a_value() {
    let program = r#"
from collections import defaultdict


def main():
    groups = defaultdict[str, list[int]](list)
    groups["a"].append(1)
    names = defaultdict[str, set[str]](list)
"#;
    let expected = r"error: `defaultdict(list)` makes a `list`, but the values here are `set[str]`
 --> main.byn:7:40
  |
7 |     names = defaultdict[str, set[str]](list)
  |                                        ^^^^ makes another type
  = note: name what makes one, such as `defaultdict(lambda: [0, 0])`";
    assert_eq!(check_one(program), expected);
}

/// What [`what_a_defaultdict_refuses_says_what_to_write`] reports.
const REFUSED: &str = r#"error: `d` is a read-only parameter, so it cannot be changed
 --> main.byn:5:16
  |
5 |     return len(d["a"])
  |                ^ changed here
  = note: to change the caller's value, declare `d: InOut[defaultdict[str, list[int]]]`; to change a copy, start with `work = d.copy()`

error: `d` cannot be changed while a loop goes over it
  --> main.byn:11:9
   |
11 |         d["z"].append(len(k))
   |         ^ changed here
  ::: main.byn:10:14
   |
10 |     for k in d:
   |              - the loop goes over `d` here
   = note: loop over a copy instead: `for k in d.copy():`

error: `d` cannot be changed while a loop goes over it
  --> main.byn:11:9
   |
11 |         d["z"].append(len(k))
   |         ^^^^^^ changed here
  ::: main.byn:10:14
   |
10 |     for k in d:
   |              - the loop goes over `d` here
   = note: loop over a copy instead: `for k in d.copy():`

error: `defaultdict(list)` makes a `list`, but the values here are `i64`
  --> main.byn:12:44
   |
12 |     n: defaultdict[str, int] = defaultdict(list)
   |                                            ^^^^ makes another type
   = note: name what makes one, such as `defaultdict(lambda: [0, 0])`

error: `defaultdict` does not say what its keys and values are
  --> main.byn:13:9
   |
13 |     m = defaultdict(int)
   |         ^^^^^^^^^^^^^^^^ types not known here
   = note: write them on the variable, for example `d: defaultdict[str, int] = defaultdict(int)`"#;

/// A `defaultdict` read by index in a parallel or vector loop would be changed by every iteration
/// at once, two different keys changing one table (roadmap 1.7.129). It is refused as a variable, a
/// field and an item of a list the loop variable does not choose.
#[test]
fn a_parallel_loop_refuses_to_add_keys() {
    let program = r"
from collections import defaultdict


class Box(Struct):
    groups: defaultdict[int, list[int]]


def main():
    g: defaultdict[int, list[int]] = defaultdict(list)
    a = Array([0.0, 0.0, 0.0, 0.0])
    for i in prange(4):
        a[i] = float(len(g[i]))
    for i in simd(range(4)):
        a[i] = float(len(g[i]))
    box = Box(g.copy())
    for i in prange(4):
        a[i] = float(len(box.groups[i]))
    several = [g.copy()]
    for i in prange(4):
        a[i] = float(len(several[0][i]))
";
    assert_eq!(check_one(program), REFUSED_IN_PARALLEL);
}

/// What only reads a `defaultdict` stays allowed in a parallel loop, and so does indexing one that
/// belongs to the iteration, `several[i][k]`.
#[test]
fn a_parallel_loop_may_read_without_adding() {
    let program = r"
from collections import defaultdict


def main():
    g: defaultdict[int, list[int]] = defaultdict(list)
    several = [g.copy(), g.copy()]
    a = Array([0.0, 0.0])
    for i in prange(2):
        if i in g and g.get(i) is not None:
            a[i] = float(len(g))
        a[i] += float(len(several[i][7]))
";
    assert_eq!(check_one(program), "");
}

/// What [`a_parallel_loop_refuses_to_add_keys`] reports.
const REFUSED_IN_PARALLEL: &str = r"error: iterations of this parallel loop all write `g`
  --> main.byn:12:26
   |
12 |         a[i] = float(len(g[i]))
   |                          ^ not a reduction
  ::: main.byn:11:14
   |
11 |     for i in prange(4):
   |              --------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop
   = note: reading `g[k]` adds a missing `k` to a `defaultdict`; `g.get(k)` and `k in g` add nothing

error: iterations of this vector loop all write `g`
  --> main.byn:14:26
   |
14 |         a[i] = float(len(g[i]))
   |                          ^ not a reduction
  ::: main.byn:13:14
   |
13 |     for i in simd(range(4)):
   |              -------------- iterations run several at a time
   = note: a shared variable is written in a vector loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop
   = note: reading `g[k]` adds a missing `k` to a `defaultdict`; `g.get(k)` and `k in g` add nothing

error: iterations of this parallel loop all write `box.groups`
  --> main.byn:17:26
   |
17 |         a[i] = float(len(box.groups[i]))
   |                          ^^^^^^^^^^ not a reduction
  ::: main.byn:16:14
   |
16 |     for i in prange(4):
   |              --------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop
   = note: reading `box.groups[k]` adds a missing `k` to a `defaultdict`; `box.groups.get(k)` and `k in box.groups` add nothing

error: an iteration of this parallel loop may read an element of `several` that another iteration writes
  --> main.byn:20:26
   |
20 |         a[i] = float(len(several[0][i]))
   |                          ^^^^^^^^^^^^^ indexed by `0`, not by the loop variable `i`
  ::: main.byn:19:14
   |
19 |     for i in prange(4):
   |              --------- iterations run in parallel
   = note: an array the loop writes may be read only at the loop variable's index; read a copy made before the loop instead

error: iterations of this parallel loop may write the same element of `several`
  --> main.byn:20:26
   |
20 |         a[i] = float(len(several[0][i]))
   |                          ^^^^^^^^^^ indexed by `0`, not by the loop variable `i`
  ::: main.byn:19:14
   |
19 |     for i in prange(4):
   |              --------- iterations run in parallel
   = note: each element of a shared array may be written only at the loop variable's index
   = note: or compute each element's total in its own iteration, or use `range` for this loop";

/// Each new key gets a copy of what the factory gave, so a value with no copy is refused where the
/// factory is given (issue #2936).
#[test]
fn a_value_with_no_copy_is_refused_at_the_factory() {
    let program = r"
from collections import defaultdict


class Handle(Struct):
    n: int

    def __del__(self: InOut[Self]):
        print(self.n)


def main():
    d: defaultdict[int, list[Handle]] = defaultdict(list)
    e: defaultdict[int, Handle] = defaultdict(lambda: Handle(3))
";
    assert_eq!(
        check_one(program),
        "\
error: a `defaultdict` copies the value a new key starts with, and `list[Handle]` has no copy
  --> main.byn:12:53
   |
12 |     d: defaultdict[int, list[Handle]] = defaultdict(list)
   |                                                     ^^^^ a value with no copy
   = note: `Handle` has a `__del__`, which would run once for each copy; give `Handle` a method `def copy(self) -> Handle` that says what a copy is; or use a `dict`, and `if key not in d:` before `d[key] = ...`

error: a `defaultdict` copies the value a new key starts with, and `Handle` has no copy
  --> main.byn:13:47
   |
13 |     e: defaultdict[int, Handle] = defaultdict(lambda: Handle(3))
   |                                               ^^^^^^^^^^^^^^^^^ a value with no copy
   = note: `Handle` has a `__del__`, which would run once for each copy; give `Handle` a method `def copy(self) -> Handle` that says what a copy is; or use a `dict`, and `if key not in d:` before `d[key] = ...`"
    );
}
