//! A field of an embedded struct is one place whichever name reaches it (roadmap 1.9.148,
//! decision 0031): with `inner: Embed[Inner]`, `o.items` and `o.inner.items` are the same list
//! to exclusivity, the loop borrow, the statement rule of decision 0075, the parallel-loop rule
//! and moves out of a value with `__del__`. Before, the checker compared the names written, so
//! each form below built and read freed memory, raced, or skipped `__del__`.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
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

/// Each rule that compares places, reached through an embedded field by its short name.
#[test]
fn an_embedded_field_is_one_place_by_either_name() {
    let program = r#"
class Inner(Struct):
    items: list[str]
    name: str


class Outer(Struct):
    inner: Embed[Inner]
    label: str


class Grid(Struct):
    f: Array[f64, 1]


class Sim(Struct):
    g: Embed[Grid]


class Kept(Struct):
    items: list[str]

    def __del__(self: InOut[Self]):
        print(len(self.items))


class Holder(Struct):
    kept: Embed[Kept]


def grow(inner: InOut[Inner], s: str) -> i64:
    inner.items.append(s.copy())
    return len(s)


def shrink(inner: InOut[Inner]) -> i64:
    inner.items.pop()
    return 0


def swap_name(inner: InOut[Inner], name: str):
    inner.name = name.copy()


def main():
    o = Outer(Inner(["a", "b", "c", "d", "e"], "nm"), "lb")
    print(grow(o.inner, o.items[4]))
    swap_name(o.inner, o.name)
    for x in o.items:
        o.inner = Inner(["z"], "q")
    print(o.items[shrink(o.inner) + 4])
    s = Sim(Grid(Array.zeros(8)))
    for i in prange(1, 8):
        s.f[i] = s.g.f[i - 1] + 1.0
    h = Holder(Kept(["a"]))
    taken = h.items
    print(len(taken))
"#;
    assert_eq!(check_one(program), EXPECTED);
}

/// What [`an_embedded_field_is_one_place_by_either_name`] reports.
const EXPECTED: &str = r#"error: `o.inner` is changed by this call and also passed to it
  --> main.byn:46:25
   |
46 |     print(grow(o.inner, o.items[4]))
   |                         ^^^^^^^^^^ `o.items[4]` is part of `o.inner`
  ::: main.byn:46:16
   |
46 |     print(grow(o.inner, o.items[4]))
   |                ------- `o.inner` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `o.items[4].copy()`

error: `o.inner` is changed by this call and also passed to it
  --> main.byn:47:24
   |
47 |     swap_name(o.inner, o.name)
   |                        ^^^^^^ `o.name` is part of `o.inner`
  ::: main.byn:47:15
   |
47 |     swap_name(o.inner, o.name)
   |               ------- `o.inner` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `o.name.copy()`

error: `o.items` cannot be changed while a loop goes over it
  --> main.byn:49:9
   |
49 |         o.inner = Inner(["z"], "q")
   |         ^^^^^^^ changed here
  ::: main.byn:48:14
   |
48 |     for x in o.items:
   |              ------- the loop goes over `o.items` here
   = note: loop over the indices instead: `for i in range(len(o.items)):`

error: `o.inner` is changed by a call in this statement and is also used in it
  --> main.byn:50:11
   |
50 |     print(o.items[shrink(o.inner) + 4])
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `o.items[shrink(o.inner) + 4]` is used here
  ::: main.byn:50:19
   |
50 |     print(o.items[shrink(o.inner) + 4])
   |                   --------------- this call changes `o.inner`
   = note: the rest of the statement may see `o.inner` before or after the call; compute one of them in a statement of its own: `value = shrink(o.inner)`

error: an iteration of this parallel loop may read an element of `s.f` that another iteration writes
  --> main.byn:53:18
   |
53 |         s.f[i] = s.g.f[i - 1] + 1.0
   |                  ^^^^^^^^^^^^ indexed by `i - 1`, not by the loop variable `i`
  ::: main.byn:52:14
   |
52 |     for i in prange(1, 8):
   |              ------------ iterations run in parallel
   = note: an array the loop writes may be read only at the loop variable's index; read a copy made before the loop instead

error: a field cannot be moved out of a value whose class has `__del__`
  --> main.byn:55:13
   |
55 |     taken = h.items
   |             ^^^^^^^ moved out here
   = note: `__del__` runs on the whole value when it is dropped (decision 0063); move a copy instead: `h.items.copy()`"#;
