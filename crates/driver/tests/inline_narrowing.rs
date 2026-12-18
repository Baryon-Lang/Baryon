//! Fields of an optional narrowed inside one expression, `m.a if m is not None else "x"` or
//! `m is not None and len([m.a]) > 0` (roadmap 1.9.1188, Neon's issue #1637). Such an
//! expression ends its own narrowing, so the checks that a field move takes the whole value
//! missed it, while lowering still took the whole value out of `m`: `Pair(m.a if ..., m.b if
//! ...)` freed it twice. Each check now goes by the type recorded for `m` where it is read.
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

/// The program of [`a_field_of_an_optional_narrowed_inline_takes_the_whole_value`].
const PROGRAM: &str = r#"class Node(Struct):
    a: str
    b: str
    idx: i64
    next: Node | None


class Flat(Struct):
    a: str
    b: str


class Pair(Struct):
    x: str
    y: str


def fresh() -> Node | None:
    return Node("aa", "bb", 0, None)


def flat() -> Flat | None:
    return Flat("aa", "bb")


def take_two(x: Owned[str], y: Owned[str]):
    print(x, y)


def id_i(x: i64) -> i64:
    return x


def built():
    m = fresh()
    p = Pair(m.a if m is not None else "x", m.b if m is not None else "y")
    print(p.x)


def on_the_stack():
    s = flat()
    p = Pair(s.a if s is not None else "x", s.b if s is not None else "y")
    print(p.x)


def called():
    m = fresh()
    take_two(m.a if m is not None else "x", m.b if m is not None else "y")


def stored(xs: InOut[list[str]], d: InOut[dict[str, str]]):
    m = fresh()
    xs[m.idx if m is not None else id_i(0)] = m.a if m is not None else "x"
    n = fresh()
    d[(n.b + "_") if n is not None else "k"] = n.a if n is not None else "x".upper()


def displayed(xs: InOut[list[str]]):
    flags = Array([False, None, True])
    m = fresh()
    flags[m.idx if m is not None else 0] = m is not None and len([m.a]) > 0
    n = fresh()
    xs[n.idx if n is not None else 0 : 1] = [n.a if n is not None else "x"]


def still_built():
    m = fresh()
    p = Pair(m.a.copy() if m is not None else "x", m.b if m is not None else "y")
    print(p.x, p.y)
    q = fresh()
    print(q is not None and len(q.a) > 0)
"#;

/// What the check reports for [`PROGRAM`].
const EXPECTED: &str = r#"error: `m.a` is moved by this call and also passed to it
  --> main.byn:36:45
   |
36 |     p = Pair(m.a if m is not None else "x", m.b if m is not None else "y")
   |                                             ^^^ `m.b` is in `m`, which moving `m.a` takes whole
  ::: main.byn:36:14
   |
36 |     p = Pair(m.a if m is not None else "x", m.b if m is not None else "y")
   |              --- `m.a` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `m.b.copy()`

error: `s.a` is moved by this call and also passed to it
  --> main.byn:42:45
   |
42 |     p = Pair(s.a if s is not None else "x", s.b if s is not None else "y")
   |                                             ^^^ `s.b` is in `s`, which moving `s.a` takes whole
  ::: main.byn:42:14
   |
42 |     p = Pair(s.a if s is not None else "x", s.b if s is not None else "y")
   |              --- `s.a` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `s.b.copy()`

error: `m.a` is moved by this call and also passed to it
  --> main.byn:48:45
   |
48 |     take_two(m.a if m is not None else "x", m.b if m is not None else "y")
   |                                             ^^^ `m.b` is in `m`, which moving `m.a` takes whole
  ::: main.byn:48:14
   |
48 |     take_two(m.a if m is not None else "x", m.b if m is not None else "y")
   |              --- `m.a` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `m.b.copy()`

error: `m.a` is moved by this statement, and with it all of `m`, which its target reads after the move
  --> main.byn:53:8
   |
53 |     xs[m.idx if m is not None else id_i(0)] = m.a if m is not None else "x"
   |        ^^^^^ `m.idx` is read here
  ::: main.byn:53:47
   |
53 |     xs[m.idx if m is not None else id_i(0)] = m.a if m is not None else "x"
   |                                               --- `m.a` is moved here, first
   = note: a statement with a call computes its value before its target, as Python does, and after a check for `None` the move takes all of `m`; read the key in a statement of its own first: `key = m.idx`

error: `n.a` is moved by this statement, and with it all of `n`, which its target reads after the move
  --> main.byn:55:8
   |
55 |     d[(n.b + "_") if n is not None else "k"] = n.a if n is not None else "x".upper()
   |        ^^^ `n.b` is read here
  ::: main.byn:55:48
   |
55 |     d[(n.b + "_") if n is not None else "k"] = n.a if n is not None else "x".upper()
   |                                                --- `n.a` is moved here, first
   = note: a statement with a call computes its value before its target, as Python does, and after a check for `None` the move takes all of `n`; read the key in a statement of its own first: `key = n.b`

error: `m.a` is moved into a display in this statement, and with it all of `m`, which the statement also uses
  --> main.byn:61:11
   |
61 |     flags[m.idx if m is not None else 0] = m is not None and len([m.a]) > 0
   |           ^^^^^ `m.idx` is used here
  ::: main.byn:61:67
   |
61 |     flags[m.idx if m is not None else 0] = m is not None and len([m.a]) > 0
   |                                                                   --- this moves all of `m`
   = note: moving a field out of `m` after a check for `None` takes the whole value; to keep `m`, move a copy: `m.a.copy()`

error: `n.a` is moved into a display in this statement, and with it all of `n`, which the statement also uses
  --> main.byn:63:8
   |
63 |     xs[n.idx if n is not None else 0 : 1] = [n.a if n is not None else "x"]
   |        ^^^^^ `n.idx` is used here
  ::: main.byn:63:46
   |
63 |     xs[n.idx if n is not None else 0 : 1] = [n.a if n is not None else "x"]
   |                                              --- this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, move a copy: `n.a.copy()`"#;

/// A field moved out of an optional narrowed inside a conditional expression or an `and`
/// takes the whole value, as after `if m is not None:`: beside another field of it in a struct,
/// on the stack too, or in a call; before a key or index a call computes later; and in a
/// display. A copy of the field, and a narrowed read that moves nothing, still build.
#[test]
fn a_field_of_an_optional_narrowed_inline_takes_the_whole_value() {
    assert_eq!(check_one(PROGRAM), EXPECTED);
}
