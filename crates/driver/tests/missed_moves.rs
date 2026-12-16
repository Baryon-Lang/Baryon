//! Moves the checker once missed (roadmap 1.9.924, 1.9.931, 1.9.932, 1.9.934, 1.9.873, 1.9.1009 and
//! 1.9.1095 to 1.9.1100): an annotated assignment that read its own name after binding it, a field
//! deep inside a struct with `__del__`, two fields of a narrowed optional, a store into or another
//! use of a narrowed value a field move took, a spread argument beside the tuple it spreads, and an
//! operand a comparison chain would compute twice. Each built a program that freed a value twice or
//! read one after it was freed.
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

/// `x: str = x` reads `x` before it binds it, as Python does, so the read is checked against the
/// state before the assignment (roadmap 1.9.932, Neon's issue #1288): after a move it is a read of
/// a moved value, and on a fresh name a read before any assignment.
#[test]
fn an_annotated_assignment_reads_its_value_first() {
    let program = r#"def consume(s: Owned[str]):
    print(len(s))


def moved():
    x = f"{len('ab')}ab"
    consume(x)
    x: str = x
    print(x)


def fresh():
    y: str = y
    print(y)


def main():
    moved()
    fresh()
"#;
    assert_eq!(
        check_one(program),
        "\
error: `x` was moved
 --> main.byn:8:14
  |
8 |     x: str = x
  |              ^ read after the move
 ::: main.byn:7:13
  |
7 |     consume(x)
  |             - `x` moved here
  = note: to keep both, move a copy: `x.copy()`

error: `y` is read before it is assigned
  --> main.byn:13:14
   |
13 |     y: str = y
   |              ^ read here"
    );
}

/// `__del__` runs on the whole value, so no field anywhere inside a struct that has it may move
/// out, however deep (roadmap 1.9.924, Neon's issue #1269): `o.inner.s` and, through an embedded
/// field, `w.inner.s`.
#[test]
fn a_field_inside_a_field_of_a_del_struct_cannot_be_moved() {
    let program = r#"class Inner(Struct):
    s: str


class Outer(Struct):
    inner: Inner

    def __del__(self: InOut[Self]):
        print("del:", self.inner.s)


class Wrapped(Struct):
    inner: Embed[Inner]

    def __del__(self: InOut[Self]):
        print("del:", self.inner.s)


def main():
    o = Outer(Inner("hello".copy()))
    x = o.inner.s
    w = Wrapped(Inner("hi".copy()))
    y = w.inner.s
    print("moved:", x, y)
"#;
    assert_eq!(
        check_one(program),
        "\
error: a field cannot be moved out of a value whose class has `__del__`
  --> main.byn:21:9
   |
21 |     x = o.inner.s
   |         ^^^^^^^^^ moved out here
   = note: `__del__` runs on the whole value when it is dropped (decision 0063); move a copy instead: `o.inner.s.copy()`

error: a field cannot be moved out of a value whose class has `__del__`
  --> main.byn:23:9
   |
23 |     y = w.inner.s
   |         ^^^^^^^^^ moved out here
   = note: `__del__` runs on the whole value when it is dropped (decision 0063); move a copy instead: `w.inner.s.copy()`"
    );
}

/// Moving a field out of a narrowed `T | None` takes the whole value out of the variable, so a
/// second argument of the same call cannot move or read another field of it (roadmap 1.9.931,
/// Neon's issue #1287). Two fields of a plain struct still move together.
#[test]
fn two_fields_of_a_narrowed_optional_cannot_both_move() {
    let program = r#"class Pair(Struct):
    a: str
    b: str


class Node(Struct):
    a: str
    b: str
    next: Node | None


def take_two(x: Owned[str], y: Owned[str]):
    print(x, y)


def main():
    ob: Pair | None = Pair(f"{'a'}{'1'}", f"{'b'}{'2'}")
    if ob is not None:
        take_two(ob.a, ob.b)
    n: Node | None = Node(f"{'a'}{'1'}", f"{'b'}{'2'}", None)
    if n is not None:
        take_two(n.a, n.b)
    p = Pair(f"{'a'}{'1'}", f"{'b'}{'2'}")
    take_two(p.a, p.b)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `ob.a` is moved by this call and also passed to it
  --> main.byn:19:24
   |
19 |         take_two(ob.a, ob.b)
   |                        ^^^^ `ob.b` is in `ob`, which moving `ob.a` takes whole
  ::: main.byn:19:18
   |
19 |         take_two(ob.a, ob.b)
   |                  ---- `ob.a` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `ob.b.copy()`

error: `n.a` is moved by this call and also passed to it
  --> main.byn:22:23
   |
22 |         take_two(n.a, n.b)
   |                       ^^^ `n.b` is in `n`, which moving `n.a` takes whole
  ::: main.byn:22:18
   |
22 |         take_two(n.a, n.b)
   |                  --- `n.a` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `n.b.copy()`"
    );
}

/// `cb(t, *t)` passes `t` and its elements, so a callee that moves or changes `t` would free or
/// change what the spread elements still refer to (roadmap 1.9.934, Neon's issue #1290). Reading
/// both is fine.
#[test]
fn a_spread_argument_overlaps_the_ones_before_it() {
    let program = r#"def call_moved(cb: Callable[[Owned[tuple[Array[f64, 1], i64]], Array[f64, 1], i64], f64]) -> f64:
    t = (Array.ones(100), 7)
    return cb(t, *t)


def call_changed(
    cb: Callable[[InOut[tuple[Array[f64, 1], str]], Array[f64, 1], str], f64],
    t: InOut[tuple[Array[f64, 1], str]],
) -> f64:
    return cb(t, *t)


def call_read(cb: Callable[[tuple[Array[f64, 1], str], Array[f64, 1], str], f64]) -> f64:
    t = (Array.ones(3), f"s{1}")
    return cb(t, *t)


def main():
    pass
"#;
    assert_eq!(
        check_one(program),
        "\
error: `t` is moved by this call and also passed to it
 --> main.byn:3:19
  |
3 |     return cb(t, *t)
  |                   ^ `t` again
 ::: main.byn:3:15
  |
3 |     return cb(t, *t)
  |               - `t` is passed as `Owned`
  = note: a value this call moves cannot also be read through another argument; pass a copy: `t.copy()`

error: `t` is changed by this call and also passed to it
  --> main.byn:10:19
   |
10 |     return cb(t, *t)
   |                   ^ `t` again
  ::: main.byn:10:15
   |
10 |     return cb(t, *t)
   |               - `t` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `t.copy()`"
    );
}

/// A comparison chain lowers an `in` or `is` link on its own, so an operand shared with the next
/// link that is not a plain variable, a field or a constant would be computed twice, and an
/// `Owned` argument in it moved twice (roadmap 1.9.873, Neon's issue #1326). Plain operands are
/// fine.
#[test]
fn a_chain_with_in_or_is_computes_a_shared_operand_once() {
    let program = r#"def consume_to_int(s: Owned[str]) -> i64:
    print(s)
    return 1


def take_opt(s: Owned[str]) -> str | None:
    return s + "_ok"


def main() -> None:
    s: str = "hello_" + "world"
    print(0 < consume_to_int(s) in [1, 2])
    t: str = "hello_" + "world"
    other: str | None = "hello_" + "world_ok"
    print(None is not take_opt(t) == other)
    xs = [1, 2]
    n = 1
    print(0 < n in xs, 0 < len(xs) < 3)
"#;
    assert_eq!(
        check_one(program),
        "\
error: a chain with `in` or `is` would compute this operand twice
  --> main.byn:12:15
   |
12 |     print(0 < consume_to_int(s) in [1, 2])
   |               ^^^^^^^^^^^^^^^^^ shared by two comparisons
   = note: compute it once into a variable first: `value = consume_to_int(s)`

error: a chain with `in` or `is` would compute this operand twice
  --> main.byn:15:23
   |
15 |     print(None is not take_opt(t) == other)
   |                       ^^^^^^^^^^^ shared by two comparisons
   = note: compute it once into a variable first: `value = take_opt(t)`"
    );
}

/// Moving a field out of a narrowed optional takes the whole value (roadmap 1.9.1009, Neon's
/// issue #1381), so `p.a = take_s(p.b)` stored into a value the move had already freed.
#[test]
fn storing_into_a_narrowed_value_a_field_move_took_is_refused() {
    let program = r#"class Pair(Struct):
    a: str
    b: str


class Node(Struct):
    label: str
    extra: str
    nxt: Node | None


def take_s(s: Owned[str]) -> str:
    return s + "!"


def main():
    p: Pair | None = Pair("aa_" + "111", "bb_" + "222")
    if p is not None:
        p.a = take_s(p.b)
    n: Node | None = Node("aa_" + "111", "bb_" + "222", None)
    if n is not None:
        n.label = take_s(n.extra)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `p.b` is moved by a call in this statement, and with it all of `p`, which the statement also uses
  --> main.byn:19:9
   |
19 |         p.a = take_s(p.b)
   |         ^^^ `p.a` is used here
  ::: main.byn:19:15
   |
19 |         p.a = take_s(p.b)
   |               ----------- this call moves all of `p`
   = note: moving a field out of `p` after a check for `None` takes the whole value; to keep `p`, move a copy: `p.b.copy()`

error: `n.extra` is moved by a call in this statement, and with it all of `n`, which the statement also uses
  --> main.byn:22:9
   |
22 |         n.label = take_s(n.extra)
   |         ^^^^^^^ `n.label` is used here
  ::: main.byn:22:19
   |
22 |         n.label = take_s(n.extra)
   |                   --------------- this call moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, move a copy: `n.extra.copy()`"
    );
}

/// A field moved out of a narrowed optional takes the whole value, so every other part of the
/// variable used in the same statement is refused, wherever the checker meets it (roadmap
/// 1.9.1095 to 1.9.1098 and 1.9.1100, Neon's issues #1510 to #1513 and #1515): a change while
/// the field is held in a display, a nested move beside a direct argument, an `InOut`
/// argument before the move, a changed receiver, and an `InOut` argument before a nested
/// move. Each built a program that freed a value twice. A borrow beside a change, with no
/// move, still builds.
#[test]
fn every_use_beside_a_narrowed_field_move_is_refused() {
    let program = r#"class Pair(Struct):
    a: str
    b: str


class Holder(Struct):
    a: str
    xs: list[str]


def look(xs: list[str]) -> str:
    return xs[0] + "_new"


def take(x: Owned[str]) -> str:
    return x + "!"


def take_two(x: Owned[str], y: Owned[str]):
    print(x, y)


def push(xs: InOut[list[str]], s: Owned[str]):
    xs.append(s)


def change(x: InOut[str], y: i64) -> i64:
    x = "new"
    return y


def grow(x: InOut[str], y: str):
    x = x + y


def held(p: Owned[Pair | None]):
    if p is not None:
        p.b = look([p.a])


def nested(p: Owned[Pair | None]):
    if p is not None:
        take_two(p.a, take(p.b))


def changed_first(h: Owned[Holder | None]):
    if h is not None:
        push(h.xs, h.a)


def receiver(h: Owned[Holder | None]):
    if h is not None:
        h.xs.append(h.a)


def changed_before_nested(p: Owned[Pair | None]):
    if p is not None:
        print(change(p.a, len(take(p.b))))


def borrowed(p: Owned[Pair | None]):
    if p is not None:
        grow(p.a, p.b)
        print(take(p.a))
"#;
    assert_eq!(
        check_one(program),
        "\
error: `p.b` is changed in this statement while a value made from it is held
  --> main.byn:38:9
   |
38 |         p.b = look([p.a])
   |         ^^^ `p.b` is changed here
  ::: main.byn:38:21
   |
38 |         p.b = look([p.a])
   |                     --- `p.a` is moved into a value held to the end of the statement
   = note: the change would replace what that value still holds; compute it in a statement of its own: `value = look([p.a])`

error: `p.b` is moved by a call in this statement, and with it all of `p`, which the statement also uses
  --> main.byn:43:18
   |
43 |         take_two(p.a, take(p.b))
   |                  ^^^ `p.a` is used here
  ::: main.byn:43:23
   |
43 |         take_two(p.a, take(p.b))
   |                       --------- this call moves all of `p`
   = note: moving a field out of `p` after a check for `None` takes the whole value; to keep `p`, move a copy: `p.b.copy()`

error: `h.a` is moved by this call and also passed to it
  --> main.byn:48:14
   |
48 |         push(h.xs, h.a)
   |              ^^^^ `h.xs` is in `h`, which moving `h.a` takes whole
  ::: main.byn:48:20
   |
48 |         push(h.xs, h.a)
   |                    --- `h.a` is passed as `Owned`
   = note: moving a field out of `h` after a check for `None` takes the whole value; to keep `h`, move a copy: `h.a.copy()`

error: `h.xs` is changed by this call and also passed to it
  --> main.byn:53:21
   |
53 |         h.xs.append(h.a)
   |                     ^^^ `h.a` is moved here
  ::: main.byn:53:9
   |
53 |         h.xs.append(h.a)
   |         ---- `h.xs` is changed here
   = note: the call would change a value it also takes; pass a copy: `h.a.copy()`

error: `p.b` is moved by a call in this statement, and with it all of `p`, which the statement also uses
  --> main.byn:58:22
   |
58 |         print(change(p.a, len(take(p.b))))
   |                      ^^^ `p.a` is used here
  ::: main.byn:58:31
   |
58 |         print(change(p.a, len(take(p.b))))
   |                               --------- this call moves all of `p`
   = note: moving a field out of `p` after a check for `None` takes the whole value; to keep `p`, move a copy: `p.b.copy()`"
    );
}
