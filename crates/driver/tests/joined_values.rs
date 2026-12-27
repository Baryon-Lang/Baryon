//! What joining dicts and tuples refuses (roadmap 1.9.2253), each with its full message.
//! `tests/build/joined_values.rs` runs what they do.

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

/// `|=` changes the dict on its left; both dicts have one type; values that copy only when asked
/// are not copied; and the number of a tuple's items is part of its type.
#[test]
fn what_a_join_refuses_says_what_to_write() {
    let program = r#"
def add(d: dict[str, int], more: dict[str, int]):
    d |= more


def main():
    d = {"a": 1}
    print(d | {"b": "c"})
    print({"b": "c", **d})
    print({**[1], "b": 2})
    lists = {"a": [1]}
    print({**lists, "b": [2]})
    lists |= {"b": [2]}
    n = 3
    print((0,) * n)
    pair = (1, 2)
    pair += (3,)
    print((1, [2]) + (3,))
    text: str = (1, 2) + (3,)
    for i in prange(3):
        d |= {"z": i}
"#;
    assert_eq!(check_one(program), REFUSED);
}

/// What the check says of the program of [`what_a_join_refuses_says_what_to_write`].
const REFUSED: &str = r#"error: `d` is a read-only parameter, so it cannot be changed
 --> main.byn:2:5
  |
2 |     d |= more
  |     ^ changed here
  = note: to change the caller's value, declare `d: InOut[dict[str, int]]`; to change a copy, start with `work = d.copy()`

error: dict values must share one type, found `i64` and `str`
 --> main.byn:7:21
  |
7 |     print(d | {"b": "c"})
  |                     ^^^ a different type
  = note: a dict maps every key to one type; for facts about one thing, write a class with a field for each: `class Star(Struct):`

error: expected `dict[str, str]`, found `dict[str, i64]`
 --> main.byn:8:24
  |
8 |     print({"b": "c", **d})
  |                        ^ `**` adds a dict of the same type, `dict[str, str]`

error: `**` takes the entries of a dict, found `list[i64]`
 --> main.byn:9:14
  |
9 |     print({**[1], "b": 2})
  |              ^^^ not a dict

error: `**` of a `dict[str, list[i64]]` would copy values that own memory
  --> main.byn:11:12
   |
11 |     print({**lists, "b": [2]})
   |            ^^^^^^^ not copied unasked
   = note: copy the dict and set the other keys: `both = other.copy()`, then `both[k] = v`

error: `|` of two dicts would copy values that own memory
  --> main.byn:12:5
   |
12 |     lists |= {"b": [2]}
   |     ^^^^^^^^^^^^^^^^^^^ not copied unasked
   = note: `a.update(b)` copies them into `a`

error: a tuple is repeated a small number of times, written out
  --> main.byn:14:11
   |
14 |     print((0,) * n)
   |           ^^^^^^^^ the number of items is part of the type
   = note: write the number, `(0, 0) * 3`, or repeat a list: `[0, 0] * n`

error: `+=` gives `tuple[i64, i64, i64]`, but the target has type `tuple[i64, i64]`
  --> main.byn:16:5
   |
16 |     pair += (3,)
   |     ^^^^^^^^^^^^ would change the target's type
   = note: a variable keeps one type for its whole scope; convert the value, or use a new name

error: `+` of tuples would copy an item of type `list[i64]`, which owns memory
  --> main.byn:17:11
   |
17 |     print((1, [2]) + (3,))
   |           ^^^^^^^^^^^^^^^ not copied unasked
   = note: unpack the tuples, and write the new one out: `a, b = pair`, then `(a, b, c)`

error: expected `str`, found `tuple[i64, i64, i64]`
  --> main.byn:18:17
   |
18 |     text: str = (1, 2) + (3,)
   |                 ^^^^^^^^^^^^^ the annotation says `str`

error: iterations of this parallel loop all write `d`
  --> main.byn:20:9
   |
20 |         d |= {"z": i}
   |         ^ not a reduction
  ::: main.byn:19:14
   |
19 |     for i in prange(3):
   |              --------- iterations run in parallel
   = note: several iterations run at once, so none may add to a shared collection; make an array before the loop, `results = Array.zeros(n)`, and let each iteration write its own element, `results[i] = ...`
   = note: to keep a value for one iteration, assign a new variable inside the loop"#;
