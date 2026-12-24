//! Definite assignment and missing returns, end to end, through every stage up to the type
//! checker.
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

/// Assigned in every branch, in a `try` and its handler, in every case of a `match`, before a
/// loop, and functions that end in `return`, `raise`, an `if` whose branches all return, an
/// exhaustive `match` of returns, or `while True` with no `break`.
#[test]
fn assigned_variables_and_returns_check_clean() {
    let program = r"
class Boundary(Enum):
    PERIODIC = 1
    REFLECTING = 2


class SolverError(Exception):
    step: i64


def classify(energy: f64) -> str:
    if energy < 0.0:
        label = 'bound'
    elif energy == 0.0:
        label = 'threshold'
    else:
        label = 'free'
    return label


def by_case(boundary: Boundary) -> f64:
    match boundary:
        case Boundary.PERIODIC:
            factor = 1.0
        case Boundary.REFLECTING:
            factor = -1.0
    return factor


def solve(n: i64) -> Raises[f64, SolverError]:
    if n < 0:
        raise SolverError(n)
    return 1.0


def guarded(n: i64) -> f64:
    try:
        result = solve(n)
    except SolverError:
        result = 0.0
    total = 0.0
    for step in range(n):
        total += result
    return total


def iterate(n: i64) -> i64:
    count = 0
    while True:
        count += 1
        if count > n:
            return count


def fails(n: i64) -> Raises[f64, SolverError]:
    raise SolverError(n)
";
    assert_eq!(check_one(program), "");
}

/// A branch that skips the assignment, a loop that may run zero times, a handler that skips
/// it, a read before any assignment, a declared but unassigned variable, and a function that
/// can reach its end.
#[test]
fn unassigned_reads_and_missing_returns_are_reported() {
    let program = r"
def classify(energy: f64) -> str:
    if energy < 0.0:
        label = 'bound'
    return label


def looped(n: i64) -> i64:
    for step in range(n):
        last = step
    return last


def early(n: i64) -> i64:
    total = count + n
    count = 1
    width: i64
    return total + width


def falls(n: i64) -> i64:
    if n > 0:
        return n
";
    assert_eq!(
        check_one(program),
        "\
error: `label` may not be assigned here
 --> main.byn:4:12
  |
4 |     return label
  |            ^^^^^ read here
 ::: main.byn:2:8
  |
2 |     if energy < 0.0:
  |        ------------ not assigned when this is false
  = note: give it a value before the branch or loop, or assign it on every path that reaches this read

error: `last` may not be assigned here
  --> main.byn:10:12
   |
10 |     return last
   |            ^^^^ read here
  ::: main.byn:8:17
   |
 8 |     for step in range(n):
   |                 -------- not assigned if the loop runs zero times
   = note: give it a value before the branch or loop, or assign it on every path that reaches this read

error: `count` is read before it is assigned
  --> main.byn:14:13
   |
14 |     total = count + n
   |             ^^^^^ read here

error: `width` is read before it is assigned
  --> main.byn:17:20
   |
17 |     return total + width
   |                    ^^^^^ read here

error: `falls` can reach its end without returning a value
  --> main.byn:20:5
   |
20 | def falls(n: i64) -> i64:
   |     ^^^^^ returns `i64`
   = note: add a `return` at the end, or make every branch end in `return` or `raise`"
    );
}

/// A number literal assigned to a field or an element takes the place's type, as it does for
/// an annotated variable: `p.count = 5` on an `i32` field is an `i32`. Before this, the literal
/// kept its default type, and `p.w = 1.5` on an `f32` field was "expected `f32`, found `f64`".
/// A value of the wrong kind is still reported.
#[test]
fn literals_assigned_to_fields_and_elements_take_their_type() {
    let program = "
class P(Struct, Copy):
    count: i32
    w: f32


def fill(p: InOut[P], xs: InOut[Array[i32, 1]], fs: InOut[Array[f32, 1]]):
    p.count = 5
    p.w = 1.5
    xs[1] = -9
    fs[1] = 2
    p.count = 0.5
";
    assert_eq!(
        check_one(program),
        "\
error: expected `i32`, found `f64`
  --> main.byn:11:15
   |
11 |     p.count = 0.5
   |               ^^^ the target holds `i32`"
    );
}

/// After `while True:`, a variable is assigned when every `break` of that loop is reached with
/// it assigned (roadmap 1.7.81); a `break` of a loop inside it does not count. One that comes
/// before the assignment is named in the error. Before, no assignment in the loop counted.
#[test]
fn while_true_leaves_what_every_break_has_assigned() {
    let program = "
def squares(limit: i64) -> i64:
    n = 0
    while True:
        n += 1
        square = n * n
        for i in range(n):
            if i > 3:
                break
            inner = i
        if square > limit:
            found = n
            break
        elif n > 9:
            found = 9
            break
    print(inner)
    return square + found


def early(limit: i64) -> i64:
    n = 0
    while True:
        if n > limit:
            break
        last = n
        n += 1
    return last


def some(limit: i64) -> i64:
    n = 0
    while True:
        n += 1
        if n % 7 == 0:
            big = n
            break
        if n > limit:
            break
    return big
";
    assert_eq!(
        check_one(program),
        "\
error: `inner` is read before it is assigned
  --> main.byn:16:11
   |
16 |     print(inner)
   |           ^^^^^ read here

error: `last` may not be assigned here
  --> main.byn:27:12
   |
27 |     return last
   |            ^^^^ read here
  ::: main.byn:24:13
   |
24 |             break
   |             ----- not assigned when this `break` ends the loop
   = note: give it a value before the branch or loop, or assign it on every path that reaches this read

error: `big` may not be assigned here
  --> main.byn:39:12
   |
39 |     return big
   |            ^^^ read here
  ::: main.byn:38:13
   |
38 |             break
   |             ----- not assigned when this `break` ends the loop
   = note: give it a value before the branch or loop, or assign it on every path that reaches this read"
    );
}

/// After a loop with an `else`, a variable is assigned when the `else` and every `break` assign
/// it, and a move at a `break` reaches the code after the loop but not the `else` (roadmap
/// 1.7.64).
#[test]
fn a_loop_else_and_every_break_must_assign() {
    let program = r"
def eat(text: Owned[str]) -> None:
    pass


def some(n: i64) -> i64:
    for i in range(n):
        if i == 3:
            found = i
            break
        late = i
    else:
        print(late)
    return found


def moved(words: list[str]) -> None:
    text = 'a'.upper()
    for word in words:
        if word == 'x':
            eat(text)
            break
    else:
        print(text)
    print(text)
";
    assert_eq!(
        check_one(program),
        "\
error: `late` may not be assigned here
  --> main.byn:12:15
   |
12 |         print(late)
   |               ^^^^ read here
  ::: main.byn:6:14
   |
 6 |     for i in range(n):
   |              -------- not assigned if the loop runs zero times
   = note: give it a value before the branch or loop, or assign it on every path that reaches this read

error: `found` may not be assigned here
  --> main.byn:13:12
   |
13 |     return found
   |            ^^^^^ read here
  ::: main.byn:12:9
   |
12 |         print(late)
   |         ----------- not assigned in this `else`
   = note: give it a value before the branch or loop, or assign it on every path that reaches this read

error: `text` was moved
  --> main.byn:24:11
   |
24 |     print(text)
   |           ^^^^ read after the move
  ::: main.byn:20:17
   |
20 |             eat(text)
   |                 ---- `text` moved here
   = note: a value has one owner, so once it is moved `text` no longer holds it; to keep both, move a copy: `eat(text.copy())`"
    );
}

/// A loop's `else` is not inside the loop: a `break` there ends the loop around it, and is an
/// error with none. A `prange` loop has no `else`.
#[test]
fn a_loop_else_is_outside_its_loop() {
    let program = r"
def main():
    total = 0
    for i in range(3):
        total += i
    else:
        break
    for i in prange(3):
        total += i
    else:
        print(total)
    for i in prange(3):
        for j in range(3):
            total += j
        else:
            break
";
    assert_eq!(
        check_one(program),
        "\
error: `break` is outside a loop
 --> main.byn:6:9
  |
6 |         break
  |         ^^^^^ no loop around it
  = note: a loop's `else` runs after the loop, so it is not inside it

error: a `prange` or `simd` loop cannot have an `else`
  --> main.byn:10:9
   |
10 |         print(total)
   |         ^^^^^^^^^^^^ in the loop's `else`
   = note: no `break` can end such a loop early, so its `else` would always run; write these lines after the loop

error: a parallel loop cannot end early
  --> main.byn:15:13
   |
15 |             break
   |             ^^^^^ leaves the loop
  ::: main.byn:11:14
   |
11 |     for i in prange(3):
   |              --------- iterations run in parallel
   = note: every iteration runs; skip the rest of one with `continue`, or use `range` for a loop that stops early"
    );
}
