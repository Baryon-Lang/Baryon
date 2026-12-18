//! Uses of a narrowed optional beside a field move that takes its whole value (roadmap 1.9.1095
//! to 1.9.1098, 1.9.1100, 1.9.1176, 1.9.1181, 1.9.1182 and 1.9.1187, Neon's issues #1510 to
//! #1513, #1515, #1609, #1616, #1617 and #1636), which the checker once missed. Each built a
//! program that freed a value twice or read freed memory. Keys, indices and displays are in
//! `narrowed_field_reads.rs`.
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

/// A later argument that computes a value from another field of a narrowed optional whose
/// field an earlier `Owned` argument moved, `foo(ob.a, ob.b + "x")`, read the freed value
/// (roadmap 1.9.1176, Neon's issue #1609): a binary operation, an f-string, a conditional, a
/// borrowed parameter, a constructor and a method call. The same value computed before the
/// move still builds.
#[test]
fn a_computed_argument_after_a_narrowed_field_move_is_refused() {
    let program = r#"class Node(Struct):
    a: str
    b: str


def foo(x: Owned[str], y: Owned[str]):
    print(x, y)


def bar(x: Owned[str], y: str):
    print(x, y)


def joined(ob: Owned[Node | None]):
    if ob is not None:
        foo(ob.a, ob.b + "_suffix")


def borrowed(ob: Owned[Node | None]):
    if ob is not None:
        bar(ob.a, ob.b + "_suffix")


def formatted(ob: Owned[Node | None]):
    if ob is not None:
        foo(ob.a, f"{ob.b}_end")


def chosen(ob: Owned[Node | None]):
    if ob is not None:
        foo(ob.a, "yes" if ob.b == "b" else "no")


def built(ob: Owned[Node | None]):
    if ob is not None:
        p = Node(ob.a, ob.b + "_suffix")


def called(ob: Owned[Node | None]):
    if ob is not None:
        foo(ob.a, ob.b.upper())


def before(ob: Owned[Node | None]):
    if ob is not None:
        foo(ob.b + "_prefix", ob.a)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `ob` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:16:19
   |
16 |         foo(ob.a, ob.b + \"_suffix\")
   |                   ^^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call

error: `ob` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:21:19
   |
21 |         bar(ob.a, ob.b + \"_suffix\")
   |                   ^^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call

error: `ob` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:26:22
   |
26 |         foo(ob.a, f\"{ob.b}_end\")
   |                      ^^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call

error: `ob` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:31:28
   |
31 |         foo(ob.a, \"yes\" if ob.b == \"b\" else \"no\")
   |                            ^^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call

error: `ob` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:36:24
   |
36 |         p = Node(ob.a, ob.b + \"_suffix\")
   |                        ^^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call

error: `ob` is moved by an earlier argument of this call, so this one cannot use it
  --> main.byn:41:19
   |
41 |         foo(ob.a, ob.b.upper())
   |                   ^^ used after the earlier argument
   = note: a field of a variable narrowed from `None` moves all of it where it stands; compute \
this argument before the call"
    );
}

/// `d.get(key, default)` and `d.pop(key, default)` compute the default before they look the
/// key up, so a default that moves a field of a narrowed optional may not sit beside a key
/// that reads another part of it (roadmap 1.9.1181, Neon's issue #1616): the move freed the
/// value before the lookup read the key. `setdefault` copies its key first, and fields of a
/// variable that was never optional do not overlap, so those still build.
#[test]
fn a_dict_default_that_moves_what_the_key_reads_is_refused() {
    let program = r#"class Node(Struct):
    name: str
    tag: str
    sub: dict[str, str]


def fresh() -> Node | None:
    return Node("head", "tag", {"k": "tag"})


def get_default(d: dict[str, str]):
    n = fresh()
    if n is not None:
        print(d.get(n.tag, n.name))


def pop_default(d: InOut[dict[str, str]]):
    n = fresh()
    if n is not None:
        print(d.pop(n.tag, n.name))


def nested_key(d: dict[str, str]):
    n = fresh()
    if n is not None:
        print(d.get(n.sub["k"], n.name))


def still_built(d: InOut[dict[str, str]]):
    n = fresh()
    if n is not None:
        print(d.setdefault(n.tag.copy(), n.name))
    m = Node("a", "b", {})
    print(d.get(m.tag, m.name))
    k = Node("a", "b", {})
    print(d.pop(k.tag, k.name))

"#;
    let expected = r#"error: `n.name` is moved by this call and also passed to it
  --> main.byn:14:21
   |
14 |         print(d.get(n.tag, n.name))
   |                     ^^^^^ `n.tag` is in `n`, which moving `n.name` takes whole
  ::: main.byn:14:28
   |
14 |         print(d.get(n.tag, n.name))
   |                            ------ `n.name` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `n.tag.copy()`

error: `n.name` is moved by this call and also passed to it
  --> main.byn:20:21
   |
20 |         print(d.pop(n.tag, n.name))
   |                     ^^^^^ `n.tag` is in `n`, which moving `n.name` takes whole
  ::: main.byn:20:28
   |
20 |         print(d.pop(n.tag, n.name))
   |                            ------ `n.name` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `n.tag.copy()`

error: `n.name` is moved by this call and also passed to it
  --> main.byn:26:21
   |
26 |         print(d.get(n.sub["k"], n.name))
   |                     ^^^^^^^^^^ `n.sub["k"]` is in `n`, which moving `n.name` takes whole
  ::: main.byn:26:33
   |
26 |         print(d.get(n.sub["k"], n.name))
   |                                 ------ `n.name` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `n.sub["k"].copy()`"#;
    assert_eq!(check_one(program), expected);
}

/// A dict default that moves a field of a narrowed optional cannot also look up in a dict the
/// optional holds, `n.d.get("k", n.name)` (roadmap 1.9.1187, Neon's issue #1636): the default
/// freed the value before the lookup read the dict. A plain struct keeps its fields apart.
#[test]
fn a_dict_default_that_moves_the_dict_it_looks_in_is_refused() {
    let program = r#"class Node(Struct):
    name: str
    d: dict[str, str]
    next: Node | None


def fresh() -> Node | None:
    return Node("head", {"k": "v"}, None)


def get_default():
    n = fresh()
    if n is not None:
        print(n.d.get("k", n.name))


def pop_default():
    n = fresh()
    if n is not None:
        print(n.d.pop("x", n.name))


def still_built(d: dict[str, str]):
    m = Node("a", {"k": "v"}, None)
    print(m.d.get("k", m.name))
    n = fresh()
    if n is not None:
        print(d.get("k", n.name))
"#;
    let expected = r#"error: `n.name` is moved by this call and also passed to it
  --> main.byn:14:15
   |
14 |         print(n.d.get("k", n.name))
   |               ^^^ `n.d` is in `n`, which moving `n.name` takes whole
  ::: main.byn:14:28
   |
14 |         print(n.d.get("k", n.name))
   |                            ------ `n.name` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `n.d.copy()`

error: `n.name` is moved by this call and also passed to it
  --> main.byn:20:15
   |
20 |         print(n.d.pop("x", n.name))
   |               ^^^ `n.d` is in `n`, which moving `n.name` takes whole
  ::: main.byn:20:28
   |
20 |         print(n.d.pop("x", n.name))
   |                            ------ `n.name` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `n.d.copy()`"#;
    assert_eq!(check_one(program), expected);
}

/// A read-only argument that moves a field of a narrowed optional into a display takes the
/// whole value, so no other argument may read another part of it (roadmap 1.9.1182, Neon's
/// issue #1617): the move freed the value before the call read the other argument, and
/// `fillna` reads its dict's values column by column, not as written. The display check of
/// roadmap 1.9.1183 refuses both. A move of a plain variable into such a display still builds:
/// the display holds it to the statement's end.
#[test]
fn a_read_only_display_that_takes_a_narrowed_value_whole_is_refused() {
    let program = r#"class Row(Struct):
    a: str | None
    b: str | None


class Node(Struct):
    name: str
    tag: str


def fresh() -> Node | None:
    return Node("head", "tag")


def two(x: str, y: str):
    print(x, y)


def fill(df: DataFrame[Row]):
    n = fresh()
    if n is not None:
        print(len(df.fillna({"b": n.tag, "a": [n.name, "x"][1]})))


def read_only(df: DataFrame[Row]):
    n = fresh()
    if n is not None:
        two(n.tag, [n.name, "x"][1])


def still_built(df: DataFrame[Row]):
    s = "x"
    print(len(df.fillna({"b": s, "a": [s, "x"][1]})))
    t = "y"
    two(t, [t, "x"][1])
"#;
    let expected = r#"error: `n.name` is moved into a display in this statement, and with it all of `n`, which the statement also uses
  --> main.byn:22:35
   |
22 |         print(len(df.fillna({"b": n.tag, "a": [n.name, "x"][1]})))
   |                                   ^^^^^ `n.tag` is used here
  ::: main.byn:22:48
   |
22 |         print(len(df.fillna({"b": n.tag, "a": [n.name, "x"][1]})))
   |                                                ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, move a copy: `n.name.copy()`

error: `n.name` is moved into a display in this statement, and with it all of `n`, which the statement also uses
  --> main.byn:28:13
   |
28 |         two(n.tag, [n.name, "x"][1])
   |             ^^^^^ `n.tag` is used here
  ::: main.byn:28:21
   |
28 |         two(n.tag, [n.name, "x"][1])
   |                     ------ this moves all of `n`
   = note: moving a field out of `n` after a check for `None` takes the whole value; to keep `n`, move a copy: `n.name.copy()`"#;
    assert_eq!(check_one(program), expected);
}
