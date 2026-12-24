//! Sets in the type checker (roadmap 1.7.97): what checks clean and the full text of each error a
//! `set` can give.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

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

/// Every operation of roadmap 1.7.97 checks clean: displays typed from their first element, an
/// annotation or a parameter, `set()` where the type is written, and sets in other values.
#[test]
fn sets_check_clean() {
    let program = r#"
def shared(a: set[str], b: set[str]) -> set[str]:
    return a & b


def fill(s: InOut[set[int]], n: int):
    s.add(n)


def main():
    a = {1, 2}
    fill(a, 3)
    small: set[u8] = {1, 200}
    names: set[str] = set()
    names |= {"x"} ^ {"y"}
    pairs = {(1, "a")}
    held: dict[str, set[int]] = {"k": {n for n in a if n > 1}}
    held["k"].add(4)
    print(a - {1}, 3 in a, a <= {1, 2, 3}, len(small), shared(names, set()), pairs, held)
    maybe: set[int] | None = set([1, 2])
    print(maybe is None, sorted(a), list(names))
"#;
    assert_eq!(check_one(program), "");
}

/// An element that no `dict` key can be, elements of two types, and an empty set with no type.
#[test]
fn elements_are_what_a_key_can_be() {
    let program = r#"
def main():
    a = {1.5}
    b = {[1], [2]}
    c = {1, "a"}
    d = set()
    e: set[f64] = set()
    f: set[int, int] = set()
    g: set = {1}
    h: set[int] = {}
    i = set([0.5])
    j = set(3)
"#;
    let expected = r#"error: `f64` cannot be an element of a set
 --> main.byn:2:10
  |
2 |     a = {1.5}
  |          ^^^ a float element
  = note: floats are not compared exactly: `0.1 + 0.2` is not `0.3`. Bin the value to an integer first, such as `int(x / width)`

error: `list[i64]` cannot be an element of a set
 --> main.byn:3:10
  |
3 |     b = {[1], [2]}
  |          ^^^ not an element type
  = note: an element is an integer, `bool`, `str`, enum, or a tuple of them

error: the elements of a set must share one type, found `i64` and `str`
 --> main.byn:4:13
  |
4 |     c = {1, "a"}
  |             ^^^ a different type

error: an empty set needs its type written
 --> main.byn:5:9
  |
5 |     d = set()
  |         ^^^^^ the element type is unknown
  = note: for example `seen: set[str] = set()`

error: `f64` cannot be an element of a set
 --> main.byn:6:12
  |
6 |     e: set[f64] = set()
  |            ^^^ a float element
  = note: floats are not compared exactly: `0.1 + 0.2` is not `0.3`. Bin the value to an integer first, such as `int(x / width)`

error: `set` takes 1 type argument, found 2
 --> main.byn:7:8
  |
7 |     f: set[int, int] = set()
  |        ^^^^^^^^^^^^^ wrong number of arguments
  = note: for example `set[str]`

error: `set` needs type arguments
 --> main.byn:8:8
  |
8 |     g: set = {1}
  |        ^^^ no type arguments
  = note: for example `set[str]`

error: `{}` is an empty dict, not an empty set
 --> main.byn:9:19
  |
9 |     h: set[int] = {}
  |                   ^^ a dict
  = note: write an empty set as `set()`

error: `f64` cannot be an element of a set
  --> main.byn:10:13
   |
10 |     i = set([0.5])
   |             ^^^^^ a float element
   = note: floats are not compared exactly: `0.1 + 0.2` is not `0.3`. Bin the value to an integer first, such as `int(x / width)`

error: `set` of `i64` is not built yet
  --> main.byn:11:13
   |
11 |     j = set(3)
   |             ^ not built yet
   = note: a set of one value is `{x}`; loop over a file or an iterator class and call `add`"#;
    assert_eq!(check_one(program), expected);
}

/// `dict[K, None]`, which says no more than a set of its keys does, points to the set.
#[test]
fn a_set_of_none_values_is_not_written_as_a_dict() {
    let program = r"
def main():
    d: dict[str, None] = {}
";
    let expected = r"error: a dict cannot hold only `None`
 --> main.byn:2:18
  |
2 |     d: dict[str, None] = {}
  |                  ^^^^ no values to hold
  = note: a `set[str]` holds the keys alone";
    assert_eq!(check_one(program), expected);
}

/// Operators and comparisons between a set and anything else.
#[test]
fn operators_need_two_sets_of_one_type() {
    let program = r#"
def main():
    s = {1, 2}
    t = {"a"}
    print(s | t)
    print(s + s)
    print(s <= t)
    print(s == [1, 2])
    print("a" in s)
    s.add("a")
    s -= 1
"#;
    let expected = r#"error: `|` cannot combine `set[i64]` and `set[str]`
 --> main.byn:4:11
  |
4 |     print(s | t)
  |           ^^^^^ no such operation

error: `+` cannot combine `set[i64]` and `set[i64]`
 --> main.byn:5:11
  |
5 |     print(s + s)
  |           ^^^^^ no such operation

error: `<=` cannot compare `set[i64]` and `set[str]`
 --> main.byn:6:12
  |
6 |     print(s <= t)
  |            ^^^^^ different types

error: `==` cannot compare `set[i64]` and `list[i64]`
 --> main.byn:7:12
  |
7 |     print(s == [1, 2])
  |            ^^^^^^^^^^ different types

error: expected `i64`, found `str`
 --> main.byn:8:11
  |
8 |     print("a" in s)
  |           ^^^ the set's elements are `i64`

error: expected `i64`, found `str`
 --> main.byn:9:11
  |
9 |     s.add("a")
  |           ^^^ the set's elements are `i64`

error: `-` cannot combine `set[i64]` and `i64`
  --> main.byn:10:5
   |
10 |     s -= 1
   |     ^^^^^^ no such operation"#;
    assert_eq!(check_one(program), expected);
}

/// A method that names an operator takes one set, a method Baryon leaves out shows those it has,
/// and a set has no index.
#[test]
fn python_s_other_methods_name_what_to_write() {
    let program = r"
def main():
    s = {1, 2}
    s.union([3])
    s.issubset({3}, {4})
    s.pop(0)
    print(s[0])
    s[0] = 1
    del s[1]
    for x, y in zip(s, s):
        print(x, y)
";
    let expected = r"error: `union` takes a set, found `list[i64]`
 --> main.byn:3:13
  |
3 |     s.union([3])
  |             ^^^ not a set
  = note: make a set of it: `union(set([3]))`

error: `issubset` takes one set
 --> main.byn:4:5
  |
4 |     s.issubset({3}, {4})
  |     ^^^^^^^^^^^^^^^^^^^^ wrong number of arguments
  = note: write `a.issubset(b)`

error: `set[i64]` has no method `pop` taking these arguments
 --> main.byn:5:5
  |
5 |     s.pop(0)
  |     ^^^^^^^^ not defined
  = note: a set has `add`, `remove`, `discard`, `pop`, `update`, `clear`, `copy`, `union`, `intersection`, `difference`, `symmetric_difference`, `issubset`, `issuperset` and `isdisjoint`

error: a set has no index
 --> main.byn:6:11
  |
6 |     print(s[0])
  |           ^^^^ a set is not read by position
  = note: put its elements in order first: `sorted(s)[0]`

error: a set has no index
 --> main.byn:7:5
  |
7 |     s[0] = 1
  |     ^^^^ a set is not read by position
  = note: put its elements in order first: `sorted(s)[0]`

error: `del` removes a dict entry, not an element of a set
 --> main.byn:8:9
  |
8 |     del s[1]
  |         ^^^^ not a dict
  = note: remove an element with `s.remove(x)`

error: `zip` of a `set` is not built yet
 --> main.byn:9:21
  |
9 |     for x, y in zip(s, s):
  |                     ^ not built yet
  = note: put its elements in a list first: `sorted(s)`, or `list(s)` in the order they were added

error: `zip` of a `set` is not built yet
 --> main.byn:9:24
  |
9 |     for x, y in zip(s, s):
  |                        ^ not built yet
  = note: put its elements in a list first: `sorted(s)`, or `list(s)` in the order they were added";
    assert_eq!(check_one(program), expected);
}

/// A set that the call changes is not its argument, and a loop's set does not change.
#[test]
fn a_set_is_not_changed_while_it_is_read() {
    let program = r"
def main():
    s = {1, 2}
    s |= s
    s.update(s)
    for x in s:
        s.discard(x)
    t = s
    print(s)
";
    let expected = r"error: `s` is changed by this call and also passed to it
 --> main.byn:3:10
  |
3 |     s |= s
  |          ^ `s` again
 ::: main.byn:3:5
  |
3 |     s |= s
  |     - `s` is passed as `InOut`
  = note: a value this call changes cannot also be read through another argument; pass a copy: `s.copy()`

error: `s` is changed by this call and also passed to it
 --> main.byn:4:14
  |
4 |     s.update(s)
  |              ^ `s` again
 ::: main.byn:4:5
  |
4 |     s.update(s)
  |     - `s` is passed as `InOut`
  = note: a value this call changes cannot also be read through another argument; pass a copy: `s.copy()`

error: `s` cannot be changed while a loop goes over it
 --> main.byn:6:9
  |
6 |         s.discard(x)
  |         ^ changed here
 ::: main.byn:5:14
  |
5 |     for x in s:
  |              - the loop goes over `s` here
  = note: loop over a copy instead: `for x in s.copy():`

error: `s` was moved
 --> main.byn:8:11
  |
8 |     print(s)
  |           ^ read after the move
 ::: main.byn:7:9
  |
7 |     t = s
  |         - `s` moved here
  = note: a value has one owner, so once it is moved `s` no longer holds it; to keep both, move a copy: `t = s.copy()`";
    assert_eq!(check_one(program), expected);
}
