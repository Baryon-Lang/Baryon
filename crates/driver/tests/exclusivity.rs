//! Exclusivity and read-only parameters, end to end, through every stage up to the type
//! checker: no argument of a call refers to a value the call changes or moves, and a
//! read-only parameter that is not a copy type is never changed.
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

/// Disjoint fields, the same place read twice, a temporary next to a changed place, copy
/// types passed `Owned` twice, an `InOut` method on an `InOut` parameter, a read-only
/// copy-type parameter changed locally, and the `copy` every struct and `str` has.
#[test]
fn calls_that_keep_their_arguments_apart_check_clean() {
    let program = r"
class Atoms(Struct):
    positions: Array[f64, 1]
    forces: Array[f64, 1]

    def clear(self: InOut[Self]):
        self.forces[0] = 0.0


class Point(Struct, Copy):
    x: f64
    y: f64


def integrate(positions: InOut[Array[f64, 1]], forces: Array[f64, 1]):
    positions[0] += forces[0]


def dot(a: Array[f64, 1], b: Array[f64, 1]) -> f64:
    return a[0] * b[0]


def scale(values: InOut[Array[f64, 1]], factor: f64):
    values[0] *= factor


def step(atoms: InOut[Atoms], n: i64) -> f64:
    integrate(atoms.positions, atoms.forces)
    scale(atoms.forces, atoms.positions[0] + 1.0)
    atoms.clear()
    n = abs(n)
    point = Point(1.0, 2.0)
    point = Point(point.x, point.x)
    snapshot = atoms.copy()
    label = 'step'
    kept = label.copy()
    return dot(atoms.forces, snapshot.forces) + point.y + f64(n) + f64(len(kept))
";
    assert_eq!(check_one(program), "");
}

/// A struct changed by a call that also reads its field, the same array passed twice, two
/// elements of one array (indices are not compared), and a value moved by a call that also
/// reads it.
#[test]
fn arguments_that_overlap_a_changed_or_moved_one_are_reported() {
    let program = r"
class Atoms(Struct):
    positions: Array[f64, 1]
    forces: Array[f64, 1]


def integrate(atoms: InOut[Atoms], forces: Array[f64, 1]):
    pass


def axpy(y: InOut[Array[f64, 1]], x: Array[f64, 1]):
    pass


def swap(a: InOut[f64], b: InOut[f64]):
    pass


def keep(values: Owned[Array[f64, 1]], other: Array[f64, 1]):
    pass


def calls(atoms: InOut[Atoms], u: InOut[Array[f64, 1]]):
    integrate(atoms, atoms.forces)
    axpy(u, u)
    swap(u[0], u[1])
    work = u.copy()
    keep(work, work)
";
    assert_eq!(
        check_one(program),
        r"error: `atoms` is changed by this call and also passed to it
  --> main.byn:23:22
   |
23 |     integrate(atoms, atoms.forces)
   |                      ^^^^^^^^^^^^ `atoms.forces` is part of `atoms`
  ::: main.byn:23:15
   |
23 |     integrate(atoms, atoms.forces)
   |               ----- `atoms` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `atoms.forces.copy()`

error: `u` is changed by this call and also passed to it
  --> main.byn:24:13
   |
24 |     axpy(u, u)
   |             ^ `u` again
  ::: main.byn:24:10
   |
24 |     axpy(u, u)
   |          - `u` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `u.copy()`

error: `u[0]` is changed by this call and also passed to it
  --> main.byn:25:16
   |
25 |     swap(u[0], u[1])
   |                ^^^^ `u[1]` may be the same as `u[0]`: indices are not compared
  ::: main.byn:25:10
   |
25 |     swap(u[0], u[1])
   |          ---- `u[0]` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; read it into a variable first: `value = u[1]`

error: `work` is moved by this call and also passed to it
  --> main.byn:27:16
   |
27 |     keep(work, work)
   |                ^^^^ `work` again
  ::: main.byn:27:10
   |
27 |     keep(work, work)
   |          ---- `work` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `work.copy()`"
    );
}

/// A read-only parameter assigned, added to, passed as `InOut`, appended to, given to a
/// method that changes it, and assigned a new value; and `self` changed by a read-only method.
#[test]
fn changes_to_read_only_parameters_are_reported() {
    let program = r"
class Atoms(Struct):
    positions: Array[f64, 1]
    forces: Array[f64, 1]

    def clear(self: InOut[Self]):
        self.forces[0] = 0.0

    def total(self) -> f64:
        self.forces[0] = 1.0
        return self.forces.sum()


def axpy(y: InOut[Array[f64, 1]], x: Array[f64, 1]):
    pass


def changes(u: Array[f64, 1], values: list[f64], atoms: Atoms):
    u[0] = 1.0
    u += 1.0
    axpy(u, u.copy())
    values.append(1.0)
    atoms.clear()
    u = Array(values)
";
    assert_eq!(
        check_one(program),
        r"error: `self` is a read-only parameter, so it cannot be changed
 --> main.byn:9:9
  |
9 |         self.forces[0] = 1.0
  |         ^^^^^^^^^^^^^^ changed here
  = note: to change the struct, declare the method's first parameter `self: InOut[Self]`

error: `u` is a read-only parameter, so it cannot be changed
  --> main.byn:18:5
   |
18 |     u[0] = 1.0
   |     ^^^^ changed here
   = note: to change the caller's value, declare `u: InOut[Array[f64, 1]]`; to change a copy, start with `work = u.copy()`

error: `u` is a read-only parameter, so it cannot be changed
  --> main.byn:19:5
   |
19 |     u += 1.0
   |     ^ changed here
   = note: to change the caller's value, declare `u: InOut[Array[f64, 1]]`; to change a copy, start with `work = u.copy()`

error: `u` is a read-only parameter, so it cannot be changed
  --> main.byn:20:10
   |
20 |     axpy(u, u.copy())
   |          ^ changed here
   = note: to change the caller's value, declare `u: InOut[Array[f64, 1]]`; to change a copy, start with `work = u.copy()`

error: `values` is a read-only parameter, so it cannot be changed
  --> main.byn:21:5
   |
21 |     values.append(1.0)
   |     ^^^^^^ changed here
   = note: to change the caller's value, declare `values: InOut[list[f64]]`; to change a copy, start with `work = values.copy()`

error: `atoms` is a read-only parameter, so it cannot be changed
  --> main.byn:22:5
   |
22 |     atoms.clear()
   |     ^^^^^ changed here
   = note: to change the caller's value, declare `atoms: InOut[Atoms]`; to change a copy, start with `work = atoms.copy()`

error: `u` is a read-only parameter, so it cannot be changed
  --> main.byn:23:5
   |
23 |     u = Array(values)
   |     ^ changed here
   = note: to change the caller's value, declare `u: InOut[Array[f64, 1]]`; to change a copy, start with `work = u.copy()`"
    );
}

/// `a.fill(value)` changes the array, so it needs a changeable receiver, as `append` does; an
/// `InOut` parameter and a local are fine.
#[test]
fn filling_a_read_only_array_is_reported() {
    let program = r"
Vec3 = Fixed[f64, (3,)]


def clear(u: InOut[Array[f64, 1]], v: Array[f64, 1]):
    u.fill(0.0)
    w = Vec3.zeros()
    w.fill(1.0)
    v.fill(0.0)
";
    assert_eq!(
        check_one(program),
        r"error: `v` is a read-only parameter, so it cannot be changed
 --> main.byn:8:5
  |
8 |     v.fill(0.0)
  |     ^ changed here
  = note: to change the caller's value, declare `v: InOut[Array[f64, 1]]`; to change a copy, start with `work = v.copy()`"
    );
}

/// A list comprehension moves its value into the new list, and each `for` clause borrows its
/// collection and element as a `for` statement does. So keeping a borrowed `str` element is the
/// loop's error, with its `.copy()` fix, rather than two lists owning one string; a variable
/// from outside moved on every pass is the loop's error too; and a copy, or a value computed
/// from the element, is fine. A tuple target borrows each part that is not a copy type, in a
/// loop or a comprehension, and copies the rest. An element read by index, `xs[0]`, cannot be
/// moved out into the new list either.
#[test]
fn comprehensions_move_their_value_into_the_list() {
    let program = r"
def run(words: list[str]) -> list[str]:
    again = [w for w in words]
    name = words[0].copy()
    many = [name for _ in range(2)]
    copies = [w.copy() for w in words if len(w) > 1]
    lengths = [len(w) for w in words]
    species = [(w.copy(), 1.0) for w in words]
    total = 0.0
    for name, mass in species:
        copies.append(name)
        total += mass
    kept = [n for n, m in species if m > total]
    twice = [words[0] for _ in range(2)]
    return copies
";
    assert_eq!(
        check_one(program),
        "error: `w` borrows an element of `words`, so it cannot be moved
 --> main.byn:2:14
  |
2 |     again = [w for w in words]
  |              ^ moved here
  = note: to keep the element, keep a copy: `again = [w.copy() for w in words]`

error: `name` is moved in one pass of the loop and read in the next
 --> main.byn:4:13
  |
4 |     many = [name for _ in range(2)]
  |             ^^^^ moved here, inside a loop
  = note: the first pass moves the value on, so the next has none; move a copy: `many = [name.copy() for _ in range(2)]`, or give `name` a new value on every path before the next pass

error: `name` borrows an element of `species`, so it cannot be moved
  --> main.byn:10:23
   |
10 |         copies.append(name)
   |                       ^^^^ moved here
   = note: to keep the element, keep a copy: `copies.append(name.copy())`

error: `n` borrows an element of `species`, so it cannot be moved
  --> main.byn:12:13
   |
12 |     kept = [n for n, m in species if m > total]
   |             ^ moved here
   = note: to keep the element, keep a copy: `kept = [n.copy() for n, m in species if m > total]`

error: `words[0]` belongs to `words`, so it cannot be moved out
  --> main.byn:13:14
   |
13 |     twice = [words[0] for _ in range(2)]
   |              ^^^^^^^^ moved out of an element
   = note: move a copy instead: `twice = [words[0].copy() for _ in range(2)]`"
    );
}

/// `a if c else b` keeps whichever branch runs, so each branch is moved as an assignment would
/// move it: an element read by index cannot be moved out, and a variable moved in either branch
/// cannot be read after. Before, neither branch moved, so the result and the original both owned
/// one string and it was freed twice.
#[test]
fn conditional_expressions_move_their_branches() {
    let program = r"
def run(words: list[str], fallback: str) -> str:
    first = words[0] if len(words) > 0 else fallback.copy()
    name = words[1].copy()
    other = name if len(words) > 1 else first
    print(name)
    return other
";
    assert_eq!(
        check_one(program),
        "error: `words[0]` belongs to `words`, so it cannot be moved out
 --> main.byn:2:13
  |
2 |     first = words[0] if len(words) > 0 else fallback.copy()
  |             ^^^^^^^^ moved out of an element
  = note: move a copy instead: `first = words[0].copy() if len(words) > 0 else fallback.copy()`

error: `name` was moved
 --> main.byn:5:11
  |
5 |     print(name)
  |           ^^^^ read after the move
 ::: main.byn:4:13
  |
4 |     other = name if len(words) > 1 else first
  |             ---- `name` moved here
  = note: a value has one owner, so once it is moved `name` no longer holds it; to keep both, move a copy: `other = name.copy() if len(words) > 1 else first`"
    );
}

/// An `InOut` argument has exactly its parameter's type (roadmap 1.9.29). A `str` only fits a
/// `str | None`, and a `Circle` a `Circle | Square`: the function may assign `None` or a
/// `Square`, which the caller's variable cannot hold, and the layouts differ, so the call
/// overwrote the caller's value with the wrong shape. A variable declared with the parameter's
/// type passes.
#[test]
fn an_in_out_argument_has_its_parameters_exact_type() {
    let program = r#"
class Circle(Struct):
    r: f64


class Square(Struct):
    side: f64


Shape = Circle | Square


def reset(x: InOut[str | None]):
    x = None


def grow(n: InOut[f64 | None]):
    n = 2.0


def square(s: InOut[Shape]):
    s = Square(1.0)


def main():
    a = "ab" + "cd"
    reset(a)
    b: str | None = "x" + "y"
    reset(b)
    k = 1.0
    grow(k)
    c = Circle(1.0)
    square(c)
    xs = ["p"]
    reset(xs[0])
"#;
    assert_eq!(
        check_one(program),
        "\
error: `x` is changed by the call, so it must have type `str | None`, found `str`
  --> main.byn:26:11
   |
26 |     reset(a)
   |           ^ type `str`
   = note: the function may give it any `str | None`; declare the variable with that type: `a: str | None`

error: `n` is changed by the call, so it must have type `f64 | None`, found `f64`
  --> main.byn:30:10
   |
30 |     grow(k)
   |          ^ type `f64`
   = note: the function may give it any `f64 | None`; declare the variable with that type: `k: f64 | None`

error: `s` is changed by the call, so it must have type `Circle | Square`, found `Circle`
  --> main.byn:32:12
   |
32 |     square(c)
   |            ^ type `Circle`
   = note: the function may give it any `Circle | Square`; declare the variable with that type: `c: Circle | Square`

error: `x` is changed by the call, so it must have type `str | None`, found `str`
  --> main.byn:34:11
   |
34 |     reset(xs[0])
   |           ^^^^^ type `str`"
    );
}

/// A branch of a conditional argument is checked as an argument of its own (roadmap 1.9.111,
/// Neon's 1.9.960): `a if c else b` next to `a` moved, or next to `a` changed, would move or
/// free `a` twice when the branch is taken.
#[test]
fn a_branch_of_a_conditional_argument_overlaps_like_an_argument() {
    let moved = r"
def take_two(x: Owned[Array[f64, 1]], y: Owned[Array[f64, 1]]):
    print(x.sum() + y.sum())


def main(c: bool):
    a = Array.ones((4,))
    b = Array.zeros((4,))
    take_two(a, a if c else b)
";
    assert_eq!(
        check_one(moved),
        "error: `a` is moved by this call and also passed to it
 --> main.byn:8:17
  |
8 |     take_two(a, a if c else b)
  |                 ^ `a` again
 ::: main.byn:8:14
  |
8 |     take_two(a, a if c else b)
  |              - `a` is passed as `Owned`
  = note: a value this call moves cannot also be read through another argument; pass a copy: `a.copy()`"
    );
    let changed = r"
def take_mix(x: InOut[Array[f64, 1]], y: Owned[Array[f64, 1]]):
    x = Array.zeros((4,))
    print(y.sum())


def main(c: bool):
    a = Array.ones((4,))
    b = Array.zeros((4,))
    take_mix(a, b if c else a)
";
    assert_eq!(
        check_one(changed),
        "error: `a` is changed by this call and also passed to it
 --> main.byn:9:29
  |
9 |     take_mix(a, b if c else a)
  |                             ^ `a` again
 ::: main.byn:9:14
  |
9 |     take_mix(a, b if c else a)
  |              - `a` is passed as `InOut`
  = note: a value this call changes cannot also be read through another argument; pass a copy: `a.copy()`"
    );
}

/// A loop gives away the characters of a text, each a new `str`, and lends the elements of a list
/// beside them (roadmap 1.7.120).
#[test]
fn a_loop_over_a_text_and_a_list_lends_only_the_elements() {
    let program = "\
def run(names: list[str]) -> list[str]:
    kept = [c for c in names[0]]
    for c, name in zip(\"xy\", names):
        kept.append(c)
        kept.append(name)
    return kept
";
    assert_eq!(
        check_one(program),
        "error: `name` borrows an element of `zip(\"xy\", names)`, so it cannot be moved
 --> main.byn:5:21
  |
5 |         kept.append(name)
  |                     ^^^^ moved here
  = note: to keep the element, keep a copy: `kept.append(name.copy())`"
    );
}
