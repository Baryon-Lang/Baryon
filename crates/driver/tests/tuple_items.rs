//! Changing one item of a tuple is an error, as in Python (roadmap 1.7.121.10), and so are the
//! parts of one that cannot be read (roadmap 1.9.2257). Each error is tested by its full text,
//! which shows the form that builds.

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline, which only lets a test start
/// it on its own line, is dropped.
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

/// `=`, `+=`, an unpacking and an `InOut` argument each report the item they would change.
#[test]
fn an_item_of_a_tuple_cannot_be_changed() {
    let program = r#"
def double(x: InOut[int]):
    x *= 2


def main():
    t = (1, 2)
    t[0] = 8
    t[-1] += 1
    t[0], n = 5, 6
    double(t[1])
    named = ("a", 1)
    named[0] = "b"
    rows = [(1, 2)]
    rows[0][1] = 3
    one = (1,)
    one[0] = 2
"#;
    let expected = r#"
error: an item of a tuple cannot be changed
 --> main.byn:7:5
  |
7 |     t[0] = 8
  |     ^^^^ a tuple never changes
  = note: write a new tuple: `t = (value, t[1])`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
 --> main.byn:8:5
  |
8 |     t[-1] += 1
  |     ^^^^^ a tuple never changes
  = note: write a new tuple: `t = (t[0], value)`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
 --> main.byn:9:5
  |
9 |     t[0], n = 5, 6
  |     ^^^^ a tuple never changes
  = note: write a new tuple: `t = (value, t[1])`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:10:12
   |
10 |     double(t[1])
   |            ^^^^ a tuple never changes
   = note: write a new tuple: `t = (t[0], value)`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:12:5
   |
12 |     named[0] = "b"
   |     ^^^^^^^^ a tuple never changes
   = note: write a new tuple: `first, second = pair`, then `pair = (value, second)`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:14:5
   |
14 |     rows[0][1] = 3
   |     ^^^^^^^^^^ a tuple never changes
   = note: write a new tuple: `first, second = pair`, then `pair = (value, second)`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:16:5
   |
16 |     one[0] = 2
   |     ^^^^^^ a tuple never changes
   = note: write a new tuple: `one = (value,)`; or use a `Struct`, whose fields can change"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// An `InOut` parameter could only put another value in the place of a quantity, of a `T | None`
/// or union of numbers, text and enums, or of a function's `T`, so each is an error; what may
/// hold a list or a struct may change inside.
#[test]
fn an_item_with_nothing_inside_is_not_lent_for_changes() {
    let program = r#"
from astrobaryon import units as u


class Side(Enum):
    Left = 1


class Color(Enum):
    Red = 1


class Star(Struct):
    mass: f64


def measure(x: InOut[Quantity[u.m]]):
    x = 3.0 * u.m


def fill(x: InOut[f64 | None]):
    x = 3.0


def rename(x: InOut[str | None]):
    x = "new"


def choose(x: InOut[Side | Color]):
    x = Color.Red


def put[T: Copy](x: InOut[T], value: T):
    x = value


def put_first[T: Copy](t: InOut[tuple[T, int]], value: T):
    put(t[0], value)


def grow(xs: InOut[list[int] | None]):
    if xs is not None:
        xs.append(1)


def heavier(star: InOut[Star | None]):
    if star is not None:
        star.mass = 2.0


def main():
    mass: f64 | None = None
    name: str | None = None
    either: Side | Color = Side.Left
    q = (2.0 * u.m, 1)
    measure(q[0])
    m = (mass, 5)
    fill(m[0])
    n = (name, 5)
    rename(n[0])
    e = (either, 5)
    choose(e[0])
    xs: list[int] | None = [1]
    star: Star | None = Star(1.0)
    held = (xs, star)
    grow(held[0])
    heavier(held[1])
"#;
    let expected = r"
error: an item of a tuple cannot be changed
  --> main.byn:37:9
   |
37 |     put(t[0], value)
   |         ^^^^ a tuple never changes
   = note: write a new tuple: `t = (value, t[1])`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:55:13
   |
55 |     measure(q[0])
   |             ^^^^ a tuple never changes
   = note: write a new tuple: `q = (value, q[1])`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:57:10
   |
57 |     fill(m[0])
   |          ^^^^ a tuple never changes
   = note: write a new tuple: `m = (value, m[1])`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:59:12
   |
59 |     rename(n[0])
   |            ^^^^ a tuple never changes
   = note: write a new tuple: `first, second = pair`, then `pair = (value, second)`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:61:12
   |
61 |     choose(e[0])
   |            ^^^^ a tuple never changes
   = note: write a new tuple: `e = (value, e[1])`; or use a `Struct`, whose fields can change";
    assert_eq!(check_one(program), expected.trim_start());
}

/// What an item holds may change, and so may a whole tuple.
#[test]
fn what_a_tuple_holds_can_change() {
    let program = r#"
class Star(Struct):
    mass: f64


def grow(xs: InOut[list[int]]):
    xs.append(4)


def main():
    t = ("a", [1, 2], Star(1.0))
    t[1].append(3)
    t[1][0] = 9
    t[2].mass = 2.0
    grow(t[1])
    print(t)
    pair = (1, 2)
    pair = (8, pair[1])
    name, count = ("a", 1)
    named = (name, count + 1)
    rows = [pair]
    rows[0] = (3, 4)
    print(pair, named, rows)
"#;
    assert_eq!(check_one(program), "");
}

/// A position known only when the program runs needs items of one type that copy unasked, and the
/// numbers of a slice are constants within the tuple; a bytes literal says what stands in for it
/// (roadmap 1.9.2257).
#[test]
fn what_reading_a_part_of_a_tuple_refuses_says_what_to_write() {
    let program = r#"
def f(i: int):
    t = (1, "a")
    print(t[i])
    print(t[i:])
    u = ([1], [2])
    print(u[i], u[1:])
    v = (1, 2, 3)
    print(v[5:], v[:-4], v[::0])
    w = b"abc"
    x = b"\x89PNG"
    print(w, x)
"#;
    let expected = r#"
error: an item of a tuple of several types needs a position written out
 --> main.byn:3:13
  |
3 |     print(t[i])
  |             ^ known only when the program runs
  = note: write the number, `t[0]`, or unpack the tuple: `a, b = t`

error: a slice of a tuple takes numbers known when the program is built
 --> main.byn:4:13
  |
4 |     print(t[i:])
  |             ^ the number of items is part of the type
  = note: write the number, `t[1:]`, or use a list, whose length may change

error: `u[i]` would copy an item of type `list[i64]`, which owns memory
 --> main.byn:6:11
  |
6 |     print(u[i], u[1:])
  |           ^^^^ not copied unasked
  = note: keep the items in a list, whose items are read in place: `[a, b]`

error: a slice of a tuple would copy an item of type `list[i64]`, which owns memory
 --> main.byn:6:17
  |
6 |     print(u[i], u[1:])
  |                 ^^^^^ not copied unasked
  = note: unpack the tuple, and write the new one out: `a, b, c = t`, then `(b, c)`

error: a slice of a tuple reaches past its end
 --> main.byn:8:13
  |
8 |     print(v[5:], v[:-4], v[::0])
  |             ^ the tuple holds 3 items

error: a slice of a tuple reaches past its end
 --> main.byn:8:21
  |
8 |     print(v[5:], v[:-4], v[::0])
  |                     ^^ the tuple holds 3 items

error: the step of a slice cannot be 0
 --> main.byn:8:28
  |
8 |     print(v[5:], v[:-4], v[::0])
  |                            ^^^ a step of 0

error: there is no type `bytes` yet
 --> main.byn:9:9
  |
9 |     w = b"abc"
  |         ^^^^^^ a bytes literal
  = note: bytes are an `Array[u8, 1]`: write `"abc".encode()`

error: there is no type `bytes` yet
  --> main.byn:10:9
   |
10 |     x = b"\x89PNG"
   |         ^^^^^^^^^^ a bytes literal
   = note: bytes are an `Array[u8, 1]`: write a text's as `text.encode()`, and any others as numbers, `Array([137, 80]).astype(u8)`
"#;
    assert_eq!(check_one(program), expected.trim());
}
