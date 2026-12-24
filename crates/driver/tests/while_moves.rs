//! Moves in a `while` body (roadmap 1.9.120): the next pass, the condition and the code after
//! the loop see what the body moved, as they do for a `for` body. Each of these compiled before
//! and read or freed memory twice. A body that leaves the loop on every path after a move has
//! no next pass, so its move is read only after the loop (roadmap 1.9.127).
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

/// The forms of issue #775: a move by a call, an append, a struct with `__del__`, a
/// `while True` with `break`, an optional the condition reads, a conditional reassignment that
/// misses a path, a nested `while`, an `except` in the body, and a read after the loop; and
/// `reassigned`, which assigns the variable again after the move and is clean.
const PROGRAM: &str = r#"
class Err(Exception):
    code: i64


class Token(Struct):
    n: i64

    def __del__(self: InOut[Self]):
        print("del", self.n)


class Res(Struct):
    id: i64


def eat(s: Owned[str]) -> bool:
    return len(s) > 1000


def eat_token(k: Owned[Token]) -> i64:
    return k.n


def eat_res(r: Owned[Res]):
    print(r.id)


def fail() -> Raises[None, Err]:
    raise Err(1)


def mk(i: i64) -> str:
    return f"heap string number {i}"


def call():
    s = mk(1)
    i = 0
    while i < 2:
        eat(s)
        i += 1


def append():
    s = mk(1)
    xs: list[str] = []
    i = 0
    while i < 2:
        xs.append(s)
        i += 1


def destructor():
    k = Token(1)
    n = 0
    i = 0
    while i < 2:
        n += eat_token(k)
        i += 1


def forever():
    s = mk(1)
    i = 0
    while True:
        eat(s)
        i += 1
        if i > 1:
            break


def condition():
    o: Res | None = Res(1)
    i = 0
    while o is not None:
        eat_res(o)
        i += 1
        if i > 1:
            break


def sometimes():
    s = mk(1)
    i = 0
    while i < 3:
        if i == 2:
            s = mk(9)
        eat(s)
        i += 1


def nested():
    s = mk(1)
    i = 0
    while i < 2:
        j = 0
        while j < 1:
            eat(s)
            j += 1
        i += 1


def handler():
    s = mk(1)
    i = 0
    while i < 2:
        try:
            fail()
        except Err:
            eat(s)
        i += 1


def after():
    s = mk(1)
    i = 0
    while i < 1:
        z = s
        i += 1
    print(s)


def reassigned():
    s = mk(1)
    i = 0
    while i < 2:
        eat(s)
        s = mk(i)
        i += 1
    print(s)


def main():
    call()
"#;

/// What [`PROGRAM`] reports: one error for each form, a nested `while` reported by both loops,
/// as a nested `for` is (idea I.83).
const EXPECTED: &str = r"error: `s` is moved in one pass of the loop and read in the next
  --> main.byn:40:13
   |
40 |         eat(s)
   |             ^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; move a copy: `eat(s.copy())`, or give `s` a new value on every path before the next pass

error: `s` is moved in one pass of the loop and read in the next
  --> main.byn:49:19
   |
49 |         xs.append(s)
   |                   ^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; move a copy: `xs.append(s.copy())`, or give `s` a new value on every path before the next pass

error: `k` is moved in one pass of the loop and read in the next
  --> main.byn:58:24
   |
58 |         n += eat_token(k)
   |                        ^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; a copy of `Token` cannot be made; restructure so the value has one owner, or give `k` a new value on every path before the next pass

error: `s` is moved in one pass of the loop and read in the next
  --> main.byn:66:13
   |
66 |         eat(s)
   |             ^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; move a copy: `eat(s.copy())`, or give `s` a new value on every path before the next pass

error: `o` is moved in one pass of the loop and read in the next
  --> main.byn:76:17
   |
76 |         eat_res(o)
   |                 ^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; move a copy: `eat_res(o.copy())`, or give `o` a new value on every path before the next pass

error: `s` is moved in one pass of the loop and read in the next
  --> main.byn:88:13
   |
88 |         eat(s)
   |             ^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; move a copy: `eat(s.copy())`, or give `s` a new value on every path before the next pass

error: `s` is moved in one pass of the loop and read in the next
  --> main.byn:98:17
   |
98 |             eat(s)
   |                 ^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; move a copy: `eat(s.copy())`, or give `s` a new value on every path before the next pass

error: `s` is moved in one pass of the loop and read in the next
  --> main.byn:98:17
   |
98 |             eat(s)
   |                 ^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; move a copy: `eat(s.copy())`, or give `s` a new value on every path before the next pass

error: `s` is moved in one pass of the loop and read in the next
   --> main.byn:110:17
    |
110 |             eat(s)
    |                 ^ moved here, inside a loop
    = note: the first pass moves the value on, so the next has none; move a copy: `eat(s.copy())`, or give `s` a new value on every path before the next pass

error: `s` is moved in one pass of the loop and read in the next
   --> main.byn:118:13
    |
118 |         z = s
    |             ^ moved here, inside a loop
    = note: the first pass moves the value on, so the next has none; move a copy: `z = s.copy()`, or give `s` a new value on every path before the next pass

error: `s` was moved
   --> main.byn:120:11
    |
120 |     print(s)
    |           ^ read after the move
   ::: main.byn:118:13
    |
118 |         z = s
    |             - `s` moved here
    = note: a value has one owner, so once it is moved `s` no longer holds it; to keep both, move a copy: `z = s.copy()`";

/// A move in a `while` body is seen by the next pass, the condition and the code after the loop.
#[test]
fn a_move_in_a_while_body_is_seen_by_the_next_pass() {
    assert_eq!(check_one(PROGRAM), EXPECTED);
}

/// Loops whose body leaves on every path after a move (issue #786): there is no next pass, so
/// each is clean, in a `while` and a `for`, by `break` and by `return`. The last function reads
/// the value after the loop, which is the plain move error.
const LEAVING: &str = r#"
def eat(s: Owned[str]) -> bool:
    return len(s) > 1000


def mk(i: i64) -> str:
    return f"heap string number {i}"


def forever_break():
    s = mk(1)
    while True:
        eat(s)
        break


def while_return() -> bool:
    s = mk(1)
    i = 0
    while i < 3:
        eat(s)
        return True
    return False


def for_break():
    s = mk(1)
    for q in range(3):
        eat(s)
        break


def for_return():
    s = mk(1)
    for q in range(3):
        eat(s)
        return


def read_after():
    s = mk(1)
    while True:
        eat(s)
        break
    print(s)


def main():
    forever_break()
"#;

/// A move before a `break` or `return` that ends every pass is not read by a next pass
/// (roadmap 1.9.127).
#[test]
fn a_move_before_leaving_the_loop_is_not_read_by_a_next_pass() {
    assert_eq!(
        check_one(LEAVING),
        r"error: `s` was moved
  --> main.byn:44:11
   |
44 |     print(s)
   |           ^ read after the move
  ::: main.byn:42:13
   |
42 |         eat(s)
   |             - `s` moved here
   = note: a value has one owner, so once it is moved `s` no longer holds it; to keep both, move a copy: `eat(s.copy())`"
    );
}
