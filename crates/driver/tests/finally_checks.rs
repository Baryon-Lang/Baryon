//! The compile errors of `try` with `finally` (roadmap 1.7.96), and what the checker knows in
//! the block and after it: a variable is assigned in the block when every way out assigned it,
//! moved when any way moved it, and each way goes on with what the block changed. The programs
//! that run are in `build/finally.rs`.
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

/// Asserts that checking `program` gives exactly `expected`, whose first newline is dropped.
fn gives(program: &str, expected: &str) {
    assert_eq!(
        check_one(program),
        expected.strip_prefix('\n').unwrap_or(expected)
    );
}

/// `return`, `break` and `continue` that leave the block, each reported on its word; a
/// loop inside the block may use its own.
#[test]
fn a_jump_out_of_the_block_is_refused() {
    gives(
        "
def jumps(n: int) -> int:
    for i in range(n):
        try:
            print(i)
        finally:
            for j in range(3):
                if j == 1:
                    break
            else:
                continue
            if i > 1:
                break
    try:
        print(n)
    finally:
        while n > 0:
            return n
    return 0
",
        "
error: `continue` cannot leave a `finally` block
  --> main.byn:10:17
   |
10 |                 continue
   |                 ^^^^^^^^ leaves the block
   = note: it would hide the error or the result that is on its way out; Python 3.14 warns about it
   = note: put it after the `try` statement, or in the `try` body

error: `break` cannot leave a `finally` block
  --> main.byn:12:17
   |
12 |                 break
   |                 ^^^^^ leaves the block
   = note: it would hide the error or the result that is on its way out; Python 3.14 warns about it
   = note: put it after the `try` statement, or in the `try` body

error: `return` cannot leave a `finally` block
  --> main.byn:17:13
   |
17 |             return n
   |             ^^^^^^ leaves the block
   = note: it would hide the error or the result that is on its way out; Python 3.14 warns about it
   = note: put it after the `try` statement, or in the `try` body",
    );
}

/// Python would raise whichever error is on its way out, so which one the program means is unclear.
#[test]
fn a_bare_raise_in_the_block_is_refused() {
    gives(
        r#"
class Oops(Exception):
    pass


def again() -> Raises[None, Oops]:
    try:
        raise Oops()
    except Oops:
        try:
            print("inside")
        finally:
            raise
"#,
        "
error: a bare `raise` cannot be in a `finally` block
  --> main.byn:12:13
   |
12 |             raise
   |             ^^^^^ Python would raise whichever error is on its way out
   = note: an error on its way out goes on by itself after the block",
    );
}

/// A value moved on one way into the block, here by the `return`, cannot be read in it.
#[test]
fn the_block_sees_what_any_way_out_moved() {
    gives(
        r#"
def taken(n: int) -> list[str]:
    words = ["a"]
    try:
        if n > 0:
            return words
    finally:
        print(len(words))
    return ["b"]
"#,
        "
error: `words` was moved
 --> main.byn:7:19
  |
7 |         print(len(words))
  |                   ^^^^^ read after the move
 ::: main.byn:5:20
  |
5 |             return words
  |                    ----- `words` moved here
  = note: a value has one owner, so once it is moved `words` no longer holds it; to keep both, move a copy: `return words.copy()`",
    );
}

/// `total` has no value when the call fails, and the error points at the `try`.
#[test]
fn the_block_reads_only_what_every_way_out_assigned() {
    gives(
        "
class Oops(Exception):
    pass


def fails(n: int) -> Raises[int, Oops]:
    if n > 0:
        raise Oops()
    return n


def reads() -> Raises[None, Oops]:
    try:
        total = fails(1)
    finally:
        print(total)
",
        "
error: `total` may not be assigned here
  --> main.byn:15:15
   |
15 |         print(total)
   |               ^^^^^ read here
  ::: main.byn:13:9
   |
13 |         total = fails(1)
   |         ---------------- not assigned when an error stops the `try` first
   = note: give it a value before the branch or loop, or assign it on every path that reaches this read",
    );
}

/// A handler further out and the code after a `break` both run after the block, which moved
/// `words`.
#[test]
fn what_the_block_moves_is_gone_on_every_way_past_it() {
    gives(
        r#"
class Oops(Exception):
    pass


def eat(words: Owned[list[str]]):
    print(len(words))


def fails() -> Raises[None, Oops]:
    raise Oops()


def handler():
    words = ["a"]
    try:
        try:
            fails()
        finally:
            eat(words)
    except Oops:
        print(len(words))


def after_break():
    words = ["a"]
    while True:
        try:
            break
        finally:
            eat(words)
    print(len(words))
"#,
        "
error: `words` was moved
  --> main.byn:21:19
   |
21 |         print(len(words))
   |                   ^^^^^ read after the move
  ::: main.byn:19:17
   |
19 |             eat(words)
   |                 ----- `words` moved here
   = note: a value has one owner, so once it is moved `words` no longer holds it; to keep both, move a copy: `eat(words.copy())`

error: `words` was moved
  --> main.byn:31:15
   |
31 |     print(len(words))
   |               ^^^^^ read after the move
  ::: main.byn:30:17
   |
30 |             eat(words)
   |                 ----- `words` moved here
   = note: a value has one owner, so once it is moved `words` no longer holds it; to keep both, move a copy: `eat(words.copy())`",
    );
}

/// Values made again in the block, assigned before anything can fail or in the block itself, an
/// error caught inside, a file closed, a `None` check that returns, and a field set in the block.
#[test]
fn what_every_way_out_agrees_on_checks_clean() {
    gives(
        "
class Oops(Exception):
    pass


def eat(words: Owned[list[str]]):
    print(len(words))


def fails(n: int) -> Raises[int, Oops]:
    if n > 0:
        raise Oops()
    return n


def made_again(n: int) -> Raises[None, Oops]:
    words = [\"a\"]
    for i in range(n):
        try:
            eat(words)
            if i == 1:
                break
            print(fails(i))
        finally:
            words = [\"b\"]
    print(len(words))


def assigned_first() -> int:
    try:
        total = 3
    finally:
        print(total)
    return total


def assigned_in_the_block() -> Raises[int, Oops]:
    try:
        print(fails(0))
    finally:
        total = 4
    return total


def caught_inside():
    words = [\"a\"]
    try:
        try:
            eat(words)
            print(fails(1))
        except Oops:
            print(\"caught\")
        words = [\"b\"]
    finally:
        print(len(words))


def closed(path: str) -> Raises[str, OSError | ValueError]:
    f = open(path)
    try:
        return f.read()
    finally:
        f.close()


def narrowed(name: str | None) -> str:
    try:
        if name is None:
            return \"none\"
    finally:
        print(\"checked\")
    return name.copy()


class Pair(Struct):
    left: int
    right: int

    def __init__(self, n: int):
        try:
            self.left = n
            if n > 3:
                return
        finally:
            self.right = n
",
        "",
    );
}

/// `else` knows what the body assigned, a clause and what follows do not, and its errors are not
/// caught by the clauses beside it (roadmap 1.7.121.7).
#[test]
fn else_goes_on_from_the_body() {
    gives(
        r#"
def later(text: str) -> int:
    try:
        number = int(text)
    except ValueError:
        print(text)
    else:
        doubled = number * 2
        print(int("x"))
    return doubled


def moved(words: Owned[list[str]]):
    try:
        print(int("1" + words[0]))
    except ValueError:
        print(words)
    else:
        kept = words
        print(kept)
    print(words)


def ends(text: str) -> int:
    try:
        return int(text)
    except ValueError:
        print(text)
    else:
        print("never")
"#,
        r#"
error: `int` can fail with `ValueError`, which is not handled here
 --> main.byn:8:15
  |
8 |         print(int("x"))
  |               ^^^^^^^^ can fail with `ValueError`
  = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[i64, ValueError]`

error: `doubled` may not be assigned here
 --> main.byn:9:12
  |
9 |     return doubled
  |            ^^^^^^^ read here
 ::: main.byn:4:12
  |
4 |     except ValueError:
  |            ---------- not assigned when this handler runs
  = note: give it a value before the branch or loop, or assign it on every path that reaches this read

error: `words` was moved
  --> main.byn:20:11
   |
20 |     print(words)
   |           ^^^^^ read after the move
  ::: main.byn:18:16
   |
18 |         kept = words
   |                ----- `words` moved here
   = note: a value has one owner, so once it is moved `words` no longer holds it; to keep both, move a copy: `kept = words.copy()`

error: `ends` can reach its end without returning a value
  --> main.byn:23:5
   |
23 | def ends(text: str) -> int:
   |     ^^^^ returns `i64`
   = note: add a `return` at the end, or make every branch end in `return` or `raise`"#,
    );
}
