//! Moves along every path a body can take: a value moved before a call or `raise` fails is
//! moved in the `except` that catches it and after it (roadmap 1.9.110); a loop's next pass
//! starts with what was moved at the end of the body and at each `continue`, and reads it
//! unless every path assigns the variable first (roadmap 1.9.110); after a loop, a move before
//! a `break` counts too; and a `match` guard that moves a value and then fails leaves it moved
//! for the later cases (roadmap 1.9.115). Each of these compiled before and read freed memory.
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

/// A handler, and the code after the `try`, see what the body moved before it failed.
#[test]
fn moves_before_a_failure_count_in_its_handler() {
    let program = r"
class Err(Exception):
    code: i64


def eat(x: Owned[Array[f64, 1]]):
    print(x.sum())


def fail() -> Raises[None, Err]:
    raise Err(1)


def eat_and_fail(a: Owned[Array[f64, 1]]) -> Raises[Array[f64, 1], Err]:
    print(a.sum())
    raise Err(1)


def eat_false(x: Owned[Array[f64, 1]]) -> bool:
    return False


def f962():
    x = Array.ones(4)
    try:
        x = eat_and_fail(x)
    except Err:
        print(x[0])


def f962b():
    a = Array.ones(4)
    try:
        eat(a)
        fail()
        return
    except Err:
        pass
    print(a[0])
";
    assert_eq!(
        check_one(program),
        r"error: `x` was moved
  --> main.byn:27:15
   |
27 |         print(x[0])
   |               ^ read after the move
  ::: main.byn:25:26
   |
25 |         x = eat_and_fail(x)
   |                          - `x` moved here
   = note: a value has one owner, so once it is moved `x` no longer holds it; to keep both, move a copy: `x = eat_and_fail(x.copy())`

error: `a` was moved
  --> main.byn:38:11
   |
38 |     print(a[0])
   |           ^ read after the move
  ::: main.byn:33:13
   |
33 |         eat(a)
   |             - `a` moved here
   = note: a value has one owner, so once it is moved `a` no longer holds it; to keep both, move a copy: `eat(a.copy())`"
    );
}

/// A move that a conditional assignment, a `continue` or a `break` leaves in place, in `for`
/// and `while`.
#[test]
fn moves_a_later_pass_reads_are_reported() {
    let program = r"
class Err(Exception):
    code: i64


def eat(x: Owned[Array[f64, 1]]):
    print(x.sum())


def fail() -> Raises[None, Err]:
    raise Err(1)


def eat_and_fail(a: Owned[Array[f64, 1]]) -> Raises[Array[f64, 1], Err]:
    print(a.sum())
    raise Err(1)


def eat_false(x: Owned[Array[f64, 1]]) -> bool:
    return False


def f963a():
    x = Array.ones(4)
    for i in range(2):
        y = x
        print(y.sum())
        if i == 99:
            x = Array.zeros(4)


def f963b():
    x = Array.ones(4)
    for i in range(2):
        y = x
        print(y.sum())
        if i == 0:
            continue
        x = Array.zeros(4)


def f963w():
    x = Array.ones(4)
    i = 0
    while i < 2:
        i += 1
        if i == 1:
            eat(x)
            continue
        x = Array.zeros(4)


def fbreak():
    x = Array.ones(4)
    for i in range(2):
        if i == 0:
            eat(x)
            break
    print(x[0])
";
    assert_eq!(
        check_one(program),
        r"error: `x` is moved in one pass of the loop and read in the next
  --> main.byn:25:13
   |
25 |         y = x
   |             ^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; move a copy: `y = x.copy()`, or give `x` a new value on every path before the next pass

error: `x` is moved in one pass of the loop and read in the next
  --> main.byn:34:13
   |
34 |         y = x
   |             ^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; move a copy: `y = x.copy()`, or give `x` a new value on every path before the next pass

error: `x` is moved in one pass of the loop and read in the next
  --> main.byn:47:17
   |
47 |             eat(x)
   |                 ^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; move a copy: `eat(x.copy())`, or give `x` a new value on every path before the next pass

error: `x` was moved
  --> main.byn:58:11
   |
58 |     print(x[0])
   |           ^ read after the move
  ::: main.byn:56:17
   |
56 |             eat(x)
   |                 - `x` moved here
   = note: a value has one owner, so once it is moved `x` no longer holds it; to keep both, move a copy: `eat(x.copy())`"
    );
}

/// A guard that moved a value and then was false.
#[test]
fn moves_in_a_failed_guard_count_in_later_cases() {
    let program = r#"
class Err(Exception):
    code: i64


def eat(x: Owned[Array[f64, 1]]):
    print(x.sum())


def fail() -> Raises[None, Err]:
    raise Err(1)


def eat_and_fail(a: Owned[Array[f64, 1]]) -> Raises[Array[f64, 1], Err]:
    print(a.sum())
    raise Err(1)


def eat_false(x: Owned[Array[f64, 1]]) -> bool:
    return False


def f971():
    a = Array.ones(4)
    n = 1
    match n:
        case 1 if eat_false(a):
            print("case1")
        case _:
            print("default", a[0])
"#;
    assert_eq!(
        check_one(program),
        r#"error: `a` was moved
  --> main.byn:29:30
   |
29 |             print("default", a[0])
   |                              ^ read after the move
  ::: main.byn:26:29
   |
26 |         case 1 if eat_false(a):
   |                             - `a` moved here
   = note: a value has one owner, so once it is moved `a` no longer holds it; to keep both, move a copy: `case 1 if eat_false(a.copy()):`"#
    );
}

/// Moves the next pass or the handler never reads: the variable is assigned on every path
/// first, before a `continue` or a `break` included, or the handler assigns it.
#[test]
fn moves_that_are_made_whole_again_check_clean() {
    let program = r"
class Err(Exception):
    code: i64


def eat(x: Owned[Array[f64, 1]]):
    print(x.sum())


def fail() -> Raises[None, Err]:
    raise Err(1)


def eat_and_fail(a: Owned[Array[f64, 1]]) -> Raises[Array[f64, 1], Err]:
    print(a.sum())
    raise Err(1)


def eat_false(x: Owned[Array[f64, 1]]) -> bool:
    return False


def loop0():
    x = Array.ones(4)
    for i in range(2):
        x = Array.zeros(4)
        eat(x)


def loop1():
    x = Array.ones(4)
    for i in range(2):
        eat(x)
        x = Array.zeros(4)


def loop2():
    x = Array.ones(4)
    for i in range(2):
        eat(x)
        if i == 0:
            x = Array.zeros(4)
        else:
            x = Array.ones(4)


def loop3():
    x = Array.ones(4)
    for i in range(2):
        eat(x)
        if i == 0:
            x = Array.zeros(4)
            continue
        x = Array.ones(4)


def loop4():
    x = Array.ones(4)
    for i in range(2):
        if i == 0:
            eat(x)
            x = Array.zeros(4)


def loop5():
    x = Array.ones(4)
    for i in range(2):
        eat(x)
        x = Array.zeros(4)
        if i == 1:
            break
    print(x[0])


def loop6():
    x = Array.ones(4)
    k = 0
    while k < 3:
        k += 1
        eat(x)
        x = Array.ones(4)


def tries():
    x = Array.ones(4)
    try:
        x = eat_and_fail(x)
    except Err:
        x = Array.zeros(4)
    print(x[0])
    y = Array.ones(4)
    try:
        fail()
        eat(y)
    except Err:
        print(y[0])


def guards(n: i64):
    a = Array.ones(4)
    match n:
        case 1 if n > 0:
            eat(a)
        case _:
            print(a[0])
";
    assert_eq!(check_one(program), "");
}

/// A `while` condition runs before the loop can end, so what it moves stays moved after the
/// loop even when the body never falls through (roadmap 1.9.1168, Neon's issue #1597). Before,
/// the move was dropped with the body's, and the read after the loop saw freed memory.
#[test]
fn a_move_in_a_while_condition_counts_after_a_body_that_returns() {
    let program = r"
def main():
    x = [10, 20, 30]
    while (x, 1)[1] == 999:
        return
    print(x[0])
";
    assert_eq!(
        check_one(program),
        "\
error: `x` was moved
 --> main.byn:5:11
  |
5 |     print(x[0])
  |           ^ read after the move
 ::: main.byn:3:12
  |
3 |     while (x, 1)[1] == 999:
  |            - `x` moved here
  = note: a value has one owner, so once it is moved `x` no longer holds it; to keep both, move a copy: `while (x.copy(), 1)[1] == 999:`"
    );
}
