//! Reads of a narrowed optional that a field move frees before them (roadmap 1.9.1180 and
//! 1.9.1183, Neon's issues #1615 and #1618): in a key, an index, a slice or a view's arguments
//! of a later argument, and beside a field moved into a display. Each built a program that read
//! freed memory. Other uses beside such a move are in `narrowed_field_moves.rs`.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
fn check_one(text: &str) -> String {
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

/// The program of [`a_key_or_index_after_a_narrowed_field_move_is_refused`].
const KEYS: &str = r#"class Node(Struct):
    name: str
    tag: str
    idx: i64
    i: i64
    j: i64


def foo(x: Owned[str], y: str) -> str:
    return x + ":" + y


def bar(x: Owned[str], y: f64) -> str:
    return x


def baz(x: Owned[str], y: Array[f64, 2]) -> str:
    return x


def qux(y: str, x: Owned[str]) -> str:
    return x + y


def keyed(n: Owned[Node | None], d: dict[str, str]):
    if n is not None:
        print(foo(n.name, d[n.name]))


def other_key(n: Owned[Node | None], d: dict[str, str]):
    if n is not None:
        print(foo(n.name, d[n.tag]))


def sliced(n: Owned[Node | None], xs: str):
    if n is not None:
        print(foo(n.name, xs[len(n.name) - 9:]))


def indexed(n: Owned[Node | None], arr: Array[f64, 1]):
    if n is not None:
        print(bar(n.name, arr[n.idx]))


def viewed(n: Owned[Node | None]):
    arr = Array.zeros(4)
    if n is not None:
        print(baz(n.name, arr.reshape((n.i, n.j))))


def before(n: Owned[Node | None], d: dict[str, str]):
    if n is not None:
        print(qux(d[n.tag], n.name))
"#;

/// A later argument that is a place of another variable reads the moved one in its key, index,
/// slice or view arguments, `foo(n.name, d[n.name])` (roadmap 1.9.1180, Neon's issue #1615).
/// The overlap rule compares only the places' roots, so it let them through. The same key read
/// before the move still builds.
#[test]
fn a_key_or_index_after_a_narrowed_field_move_is_refused() {
    let program = KEYS;
    assert_eq!(
        check_one(program),
        "\
error: `n` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:27:29
   |
27 |         print(foo(n.name, d[n.name]))
   |                             ^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call

error: `n` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:32:29
   |
32 |         print(foo(n.name, d[n.tag]))
   |                             ^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call

error: `n` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:37:34
   |
37 |         print(foo(n.name, xs[len(n.name) - 9:]))
   |                                  ^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call

error: `n` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:42:31
   |
42 |         print(bar(n.name, arr[n.idx]))
   |                               ^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call

error: `n` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:48:45
   |
48 |         print(baz(n.name, arr.reshape((n.i, n.j))))
   |                                             ^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call

error: `n` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:48:40
   |
48 |         print(baz(n.name, arr.reshape((n.i, n.j))))
   |                                        ^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call"
    );
}

/// A field of a narrowed variable moved into a display takes and frees the whole value where
/// the display stands, so another use of the variable in the statement read freed memory, or
/// printed the wrong text (roadmap 1.9.1183, Neon's issue #1618): here beside a use in a call's
/// arguments and in `print`. A display that is the statement's only use still builds.
#[test]
fn a_narrowed_field_moved_into_a_display_beside_an_argument_is_refused() {
    let program = r#"class Node(Struct):
    name: str
    tag: str


def foo(a: str, b: str) -> str:
    return a + ":" + b


def primary(n: Owned[Node | None]):
    if n is not None:
        print(foo(n.tag, [n.name, "x"][1]))


def tupled(n: Owned[Node | None]):
    if n is not None:
        print(foo(n.tag, (n.name, "x")[1]))


def dicted(n: Owned[Node | None]):
    if n is not None:
        print(foo(n.tag, {"k": n.name, "m": "x"}["m"]))


def printed(n: Owned[Node | None]):
    if n is not None:
        print(n.tag, [n.name, "x"][1])


def alone(n: Owned[Node | None]):
    if n is not None:
        xs = [n.name, "x"]
        print(xs[1])
"#;
    assert_eq!(
        check_one(program),
        "\
error: `n.name` is moved into a display in this statement, and with it all of `n`, which the \
statement also uses
  --> main.byn:12:19
   |
12 |         print(foo(n.tag, [n.name, \"x\"][1]))
   |                   ^^^^^ `n.tag` is used here
  ::: main.byn:12:27
   |
12 |         print(foo(n.tag, [n.name, \"x\"][1]))
   |                           ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, \
move a copy: `n.name.copy()`

error: `n.name` is moved into a display in this statement, and with it all of `n`, which the \
statement also uses
  --> main.byn:17:19
   |
17 |         print(foo(n.tag, (n.name, \"x\")[1]))
   |                   ^^^^^ `n.tag` is used here
  ::: main.byn:17:27
   |
17 |         print(foo(n.tag, (n.name, \"x\")[1]))
   |                           ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, \
move a copy: `n.name.copy()`

error: `n.name` is moved into a display in this statement, and with it all of `n`, which the \
statement also uses
  --> main.byn:22:19
   |
22 |         print(foo(n.tag, {\"k\": n.name, \"m\": \"x\"}[\"m\"]))
   |                   ^^^^^ `n.tag` is used here
  ::: main.byn:22:32
   |
22 |         print(foo(n.tag, {\"k\": n.name, \"m\": \"x\"}[\"m\"]))
   |                                ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, \
move a copy: `n.name.copy()`

error: `n.name` is moved into a display in this statement, and with it all of `n`, which the \
statement also uses
  --> main.byn:27:15
   |
27 |         print(n.tag, [n.name, \"x\"][1])
   |               ^^^^^ `n.tag` is used here
  ::: main.byn:27:23
   |
27 |         print(n.tag, [n.name, \"x\"][1])
   |                       ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, \
move a copy: `n.name.copy()`"
    );
}

/// The same as [`a_narrowed_field_moved_into_a_display_beside_an_argument_is_refused`], beside
/// a use in arithmetic, a comparison, a chain of comparisons, an f-string and a method's
/// receiver (roadmap 1.9.1183, Neon's issue #1618).
#[test]
fn a_narrowed_field_moved_into_a_display_in_an_expression_is_refused() {
    let program = r#"class Node(Struct):
    name: str
    tag: str


def foo(a: str, b: str) -> str:
    return a + ":" + b


def added(n: Owned[Node | None]):
    if n is not None:
        print(n.tag + [n.name, "_ok"][1])


def compared(n: Owned[Node | None]):
    if n is not None:
        print(n.tag == [n.name, "tag_heap2"][1])


def chained(n: Owned[Node | None]):
    if n is not None:
        print("a" < n.tag < [n.name, "z"][1])


def formatted(n: Owned[Node | None]):
    if n is not None:
        print(f"{n.tag}_{[n.name, 'ok'][1]}")


def method(n: Owned[Node | None]):
    if n is not None:
        print(n.tag.startswith([n.name, "t"][1]))
"#;
    assert_eq!(
        check_one(program),
        "\
error: `n.name` is moved into a display in this statement, and with it all of `n`, which the \
statement also uses
  --> main.byn:12:15
   |
12 |         print(n.tag + [n.name, \"_ok\"][1])
   |               ^^^^^ `n.tag` is used here
  ::: main.byn:12:24
   |
12 |         print(n.tag + [n.name, \"_ok\"][1])
   |                        ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, \
move a copy: `n.name.copy()`

error: `n.name` is moved into a display in this statement, and with it all of `n`, which the \
statement also uses
  --> main.byn:17:15
   |
17 |         print(n.tag == [n.name, \"tag_heap2\"][1])
   |               ^^^^^ `n.tag` is used here
  ::: main.byn:17:25
   |
17 |         print(n.tag == [n.name, \"tag_heap2\"][1])
   |                         ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, \
move a copy: `n.name.copy()`

error: `n.name` is moved into a display in this statement, and with it all of `n`, which the \
statement also uses
  --> main.byn:22:21
   |
22 |         print(\"a\" < n.tag < [n.name, \"z\"][1])
   |                     ^^^^^ `n.tag` is used here
  ::: main.byn:22:30
   |
22 |         print(\"a\" < n.tag < [n.name, \"z\"][1])
   |                              ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, \
move a copy: `n.name.copy()`

error: `n.name` is moved into a display in this statement, and with it all of `n`, which the \
statement also uses
  --> main.byn:27:18
   |
27 |         print(f\"{n.tag}_{[n.name, 'ok'][1]}\")
   |                  ^^^^^ `n.tag` is used here
  ::: main.byn:27:27
   |
27 |         print(f\"{n.tag}_{[n.name, 'ok'][1]}\")
   |                           ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, \
move a copy: `n.name.copy()`

error: `n.name` is moved into a display in this statement, and with it all of `n`, which the \
statement also uses
  --> main.byn:32:15
   |
32 |         print(n.tag.startswith([n.name, \"t\"][1]))
   |               ^^^^^ `n.tag` is used here
  ::: main.byn:32:33
   |
32 |         print(n.tag.startswith([n.name, \"t\"][1]))
   |                                 ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, \
move a copy: `n.name.copy()`"
    );
}

/// A display item that picks the moved field in a conditional, `[n.name if flag else "x"]`,
/// moves it as surely as `[n.name]` when the condition holds, here before the slice's bounds
/// read `n` (roadmap 1.9.1185, Neon's issue #1623); a nested conditional is the same. A slice
/// with bounds of their own still builds.
#[test]
fn a_narrowed_field_picked_in_a_display_conditional_is_refused() {
    let program = r#"class Node(Struct):
    name: str
    i: i64
    j: i64

def main():
    xs: list[str] = ["a", "b"]
    flag = True
    n: Node | None = Node("head_" + "heap1", 0, 1)
    if n is not None:
        xs[n.i:n.j] = [n.name if flag else "x"]
    m: Node | None = Node("head_" + "heap2", 0, 1)
    if m is not None:
        xs[m.i:m.j] = ["x" if flag else ("y" if flag else m.name)]
    k: Node | None = Node("head_" + "heap3", 0, 1)
    if k is not None:
        xs[k.i:k.j] = [k.name]
    ok: Node | None = Node("head_" + "heap4", 0, 1)
    if ok is not None:
        xs[0:1] = [ok.name if flag else "x"]
    print(xs[0])
"#;
    assert_eq!(
        check_one(program),
        "\
error: `n.name` is moved into a display in this statement, and with it all of `n`, which the \
statement also uses
  --> main.byn:11:12
   |
11 |         xs[n.i:n.j] = [n.name if flag else \"x\"]
   |            ^^^ `n.i` is used here
  ::: main.byn:11:24
   |
11 |         xs[n.i:n.j] = [n.name if flag else \"x\"]
   |                        ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, \
move a copy: `n.name.copy()`

error: `m.name` is moved into a display in this statement, and with it all of `m`, which the \
statement also uses
  --> main.byn:14:12
   |
14 |         xs[m.i:m.j] = [\"x\" if flag else (\"y\" if flag else m.name)]
   |            ^^^ `m.i` is used here
  ::: main.byn:14:59
   |
14 |         xs[m.i:m.j] = [\"x\" if flag else (\"y\" if flag else m.name)]
   |                                                           ------ this moves all of `m`
   = note: moving a field out of `m` after a check for `None` takes the whole value; to keep `m`, \
move a copy: `m.name.copy()`

error: `k.name` is moved into a display in this statement, and with it all of `k`, which the \
statement also uses
  --> main.byn:17:12
   |
17 |         xs[k.i:k.j] = [k.name]
   |            ^^^ `k.i` is used here
  ::: main.byn:17:24
   |
17 |         xs[k.i:k.j] = [k.name]
   |                        ------ this moves all of `k`
   = note: moving a field out of `k` after a check for `None` takes the whole value; to keep `k`, \
move a copy: `k.name.copy()`"
    );
}
