//! Moves the checker once missed (roadmap 1.9.924, 1.9.931, 1.9.932, 1.9.934, 1.9.873, 1.9.1009,
//! 1.9.1085 and 1.9.1152): an annotated assignment that read its own name after binding it, a field
//! deep inside a struct with `__del__`, two fields of a narrowed optional, a store into a narrowed
//! value a field move took, a spread argument beside the tuple it spreads, an operand a comparison
//! chain would compute twice, a move before a spread that raises, and a key read from a narrowed
//! value its statement moves first. Each built a program that freed a value twice or read one after
//! it was freed.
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

/// The arguments before a `*` spread are checked before the spread, in the order the call
/// computes them (roadmap 1.9.1085, Neon's issue #1494): the checker checked the spread first,
/// so an error it raised was taken to leave `xs` in place, and the handler's `eat(xs)` freed
/// the list `[xs]` had already freed.
#[test]
fn a_spread_raises_after_the_arguments_before_it_move() {
    let program = r#"class Oops(Exception):
    msg: str


def fail() -> Raises[i64, Oops]:
    raise Oops("boom")


def eat(xs: Owned[list[i64]]) -> None:
    print(len(xs))


def take(xs: Owned[list[list[i64]]], n: i64) -> None:
    print(len(xs), n)


def main() -> None:
    cb: Callable[[Owned[list[list[i64]]], i64], None] = take
    xs = [10, 20, 30, 40]
    try:
        cb([xs], *(fail(),))
    except Oops:
        eat(xs)
"#;
    let expected = [
        "error: `xs` was moved\n",
        "  --> main.byn:23:13\n",
        "   |\n",
        "23 |         eat(xs)\n",
        "   |             ^^ read after the move\n",
        "  ::: main.byn:21:13\n",
        "   |\n",
        "21 |         cb([xs], *(fail(),))\n",
        "   |             -- `xs` moved here\n",
        "   = note: to keep both, move a copy: `xs.copy()`",
    ];
    assert_eq!(check_one(program), expected.concat());
}

/// A statement with a call computes its value before its target, and moving a narrowed value
/// takes and frees it, so a key or index read from it after the move read freed memory
/// (roadmap 1.9.1152, Neon's issue #1571). Without a call the key comes first, so `p` and the
/// plain `d[n.name] = n` are not refused.
#[test]
fn a_key_read_from_a_narrowed_value_moved_first_is_refused() {
    let program = r#"class Node(Struct):
    name: str
    k: int
    next: Node | None


def up(s: str) -> str:
    return s.upper()


def main():
    d: dict[str, Node] = {}
    n: Node | None = Node("aa_" + "111", 0, None)
    if n is not None:
        d[up(n.name)] = n
    xs: list[Node] = [Node("bb", 0, None)]
    m: Node | None = Node("cc_" + "222", 0, None)
    if m is not None:
        xs[abs(m.k)] = m
    lists: dict[str, list[Node]] = {}
    o: Node | None = Node("dd_" + "333", 0, None)
    if o is not None:
        lists[o.name] = [o, Node(up("x"), 0, None)]
    p = Node("ee_" + "444", 0, None)
    d[up(p.name)] = p
"#;
    assert_eq!(
        check_one(program),
        "\
error: `n` is moved by this statement, and its target reads it after the move
  --> main.byn:15:14
   |
15 |         d[up(n.name)] = n
   |              ^^^^^^ `n.name` is read here
  ::: main.byn:15:25
   |
15 |         d[up(n.name)] = n
   |                         - `n` is moved here, first
   = note: a statement with a call computes its value before its target, as Python does, and after a check for `None` the move takes all of `n`; read the key in a statement of its own first: `key = n.name`

error: `m` is moved by this statement, and its target reads it after the move
  --> main.byn:19:16
   |
19 |         xs[abs(m.k)] = m
   |                ^^^ `m.k` is read here
  ::: main.byn:19:24
   |
19 |         xs[abs(m.k)] = m
   |                        - `m` is moved here, first
   = note: a statement with a call computes its value before its target, as Python does, and after a check for `None` the move takes all of `m`; read the key in a statement of its own first: `key = m.k`

error: `o` is moved by this statement, and its target reads it after the move
  --> main.byn:23:15
   |
23 |         lists[o.name] = [o, Node(up(\"x\"), 0, None)]
   |               ^^^^^^ `o.name` is read here
  ::: main.byn:23:26
   |
23 |         lists[o.name] = [o, Node(up(\"x\"), 0, None)]
   |                          - `o` is moved here, first
   = note: a statement with a call computes its value before its target, as Python does, and after a check for `None` the move takes all of `o`; read the key in a statement of its own first: `key = o.name`"
    );
}

/// The same read is refused when both the key and the value hold a property read, whose value
/// runs first (roadmap 1.9.2102). With one in the key alone, `d[n.tag] = n`, the key is read
/// before the move, so the statement is allowed.
#[test]
fn a_key_property_beside_a_value_property_is_refused_after_a_move() {
    let program = r#"class Node(Struct):
    name: str
    next: Node | None

    @property
    def tag(self) -> str:
        return self.name + "!"


def main():
    pairs: dict[str, tuple[Node, str]] = {}
    nodes: dict[str, Node] = {}
    other = Node("bb", None)
    n: Node | None = Node("aa", None)
    if n is not None:
        pairs[n.tag] = (n, other.tag)
    m: Node | None = Node("cc", None)
    if m is not None:
        nodes[m.tag] = m
"#;
    assert_eq!(
        check_one(program),
        "\
error: `n` is moved by this statement, and its target reads it after the move
  --> main.byn:16:15
   |
16 |         pairs[n.tag] = (n, other.tag)
   |               ^^^^^ `n.tag` is read here
  ::: main.byn:16:25
   |
16 |         pairs[n.tag] = (n, other.tag)
   |                         - `n` is moved here, first
   = note: a statement with a call computes its value before its target, as Python does, and after a check for `None` the move takes all of `n`; read the key in a statement of its own first: `key = n.tag`"
    );
}
