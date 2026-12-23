//! Keywords the built-in constructors, `min`, `max`, `Array`'s creation functions, `range`, `zip`
//! and the methods of lists and arrays do not take (issues #1875 and #1990 to #1992): each is an
//! error where it is written. `Array([1.0], dtype=f32)` passed the checker as an array of `f64`,
//! `min(1, 2, default=0)` compared the 0 too, and a misspelled `dtype=` of `Array.zeros` was
//! dropped without a word. The rendered diagnostics are compared in full.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `text` as the `main.byn` of a package and returns every diagnostic, rendered and
/// joined by blank lines. An empty string means the package is clean.
fn check(text: &str) -> String {
    let text = text.strip_prefix('\n').unwrap_or(text);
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

/// `Array(values)` takes no `dtype=`, and the message says how to convert; no other keyword
/// either.
#[test]
fn an_array_of_a_list_takes_no_keyword() {
    let program = r"
def main():
    a = Array([1.0, 2.0], dtype=f32)
    b = Array([1.0], nonsense=3)
    print(a, b)
";
    assert_eq!(
        check(program),
        "\
error: `Array(...)` has no parameter `dtype`
 --> main.byn:2:27
  |
2 |     a = Array([1.0, 2.0], dtype=f32)
  |                           ^^^^^ not a parameter
  = note: convert the array it makes, `Array(values).astype(f32)`

error: `Array(...)` has no parameter `nonsense`
 --> main.byn:3:22
  |
3 |     b = Array([1.0], nonsense=3)
  |                      ^^^^^^^^ not a parameter
  = note: pass its arguments by position"
    );
}

/// `min` and `max` of several values compare those alone, so `default=`, which is for one
/// sequence (roadmap 1.7.57), is an error rather than one more value; `list` and `str` take no keyword.
#[test]
fn a_keyword_is_not_one_more_value() {
    let program = r#"
def main():
    print(min(1, 2, default=0), max(1, 2, default=9))
    print(list([1], key=2), str(1, encoding="a"))
"#;
    assert_eq!(
        check(program),
        r#"error: `min` with `key=` or `default=` takes one sequence
 --> main.byn:2:11
  |
2 |     print(min(1, 2, default=0), max(1, 2, default=9))
  |           ^^^^^^^^^^^^^^^^^^^^ wrong number of arguments
  = note: `default=` is for a list that may be empty; leave it out here

error: `max` with `key=` or `default=` takes one sequence
 --> main.byn:2:33
  |
2 |     print(min(1, 2, default=0), max(1, 2, default=9))
  |                                 ^^^^^^^^^^^^^^^^^^^^ wrong number of arguments
  = note: `default=` is for a list that may be empty; leave it out here

error: `list(...)` has no parameter `key`
 --> main.byn:3:21
  |
3 |     print(list([1], key=2), str(1, encoding="a"))
  |                     ^^^ not a parameter
  = note: pass its arguments by position

error: `str(...)` has no parameter `encoding`
 --> main.byn:3:36
  |
3 |     print(list([1], key=2), str(1, encoding="a"))
  |                                    ^^^^^^^^ not a parameter
  = note: pass its arguments by position"#
    );
}

/// `Array.zeros`, `Array.ones` and `Array.fill` take `dtype=`, once, and no other keyword.
#[test]
fn a_misspelled_dtype_is_an_error() {
    let program = r"
def main():
    a = Array.zeros(3, dtype=f32)
    b = Array.ones(3, dtyp=f32)
    c = Array.fill(3, 0.5, order=1)
    d = Array.zeros(3, f32, dtype=i32)
    print(a, b, c, d)
";
    assert_eq!(
        check(program),
        "\
error: `Array.ones(...)` has no parameter `dtyp`
 --> main.byn:3:23
  |
3 |     b = Array.ones(3, dtyp=f32)
  |                       ^^^^ not a parameter
  = note: it takes the shape by position, then `dtype=`

error: `Array.fill(...)` has no parameter `order`
 --> main.byn:4:28
  |
4 |     c = Array.fill(3, 0.5, order=1)
  |                            ^^^^^ not a parameter
  = note: it takes the shape and the value by position, then `dtype=`

error: `Array.zeros(...)` is given `dtype` twice
 --> main.byn:5:29
  |
5 |     d = Array.zeros(3, f32, dtype=i32)
  |                             ^^^^^ given again here"
    );
}

/// An argument after the `dtype` is an error that points at it; it was dropped without a word
/// (roadmap 1.9.2049, issue #1958).
#[test]
fn an_argument_after_the_dtype_is_an_error() {
    let program = r#"
def main():
    a = Array.zeros(2, f32, f64)
    b = Array.fill(2, 1.0, f32, "x")
    c = Array[f32, 1].ones(2, f32, 7)
    print(a, b, c, Array.fill(2, 1.0, f32))
"#;
    assert_eq!(
        check(program),
        "\
error: `Array.zeros(...)` takes 2 arguments, found 3
 --> main.byn:2:29
  |
2 |     a = Array.zeros(2, f32, f64)
  |                             ^^^ one argument too many

error: `Array.fill(...)` takes 3 arguments, found 4
 --> main.byn:3:33
  |
3 |     b = Array.fill(2, 1.0, f32, \"x\")
  |                                 ^^^ one argument too many

error: `Array.ones(...)` takes 2 arguments, found 3
 --> main.byn:4:36
  |
4 |     c = Array[f32, 1].ones(2, f32, 7)
  |                                    ^ one argument too many"
    );
}

/// A `dtype=` that disagrees with the class or with the type the array is for is an error, where
/// the other type won without a word; one that agrees is allowed (issue #1900).
#[test]
fn a_dtype_that_disagrees_is_an_error() {
    let program = r"
def main():
    a = Array[f64, 1].zeros(4, dtype=i32)
    b = Array[i32, 1].fill(4, 2, f64)
    c = Array[f32].ones(4, dtype=f32)
    d: Array[f64, 1] = Array.zeros(4, dtype=i32)
    e: Array[f64, 2] = Array.ones((2, 2), f64)
    print(a, b, c, d, e)
";
    assert_eq!(
        check(program),
        "\
error: `dtype` is `i32`, but the class says `f64`
 --> main.byn:2:38
  |
2 |     a = Array[f64, 1].zeros(4, dtype=i32)
  |                                      ^^^ element types differ
  = note: the class already gives the element type: leave `dtype` out

error: `dtype` is `f64`, but the class says `i32`
 --> main.byn:3:34
  |
3 |     b = Array[i32, 1].fill(4, 2, f64)
  |                                  ^^^ element types differ
  = note: the class already gives the element type: leave `dtype` out

error: expected `Array[f64, 1]`, found `Array[i32, 1]`
 --> main.byn:5:24
  |
5 |     d: Array[f64, 1] = Array.zeros(4, dtype=i32)
  |                        ^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `Array[f64, 1]`"
    );
}

/// `range`, `prange` and `zip` refuse a keyword and a wrong number of arguments. `range` dropped
/// a keyword without a word, and the rest passed the checker and failed to build (issues #1990
/// and #1991).
#[test]
fn a_loop_over_range_or_zip_takes_the_arguments_python_takes() {
    let program = r#"
def main():
    for i in range(1, 5, foo=2):
        print(i)
    for i in range(1, 5, 1, 99):
        print(i)
    for i, j in enumerate(range()):
        print(i, j)
    print([i for i in range(stop=3)])
    for a, b in zip([1], [2], foo=1):
        print(a, b)
    for a, b in zip([1, 2], [3], strict=True):
        print(a, b)
    for i in zip():
        print(1)
    for k in {"a": 1}.keys(foo=1):
        print(k)
"#;
    assert_eq!(
        check(program),
        "\
error: `range` takes no keyword arguments
 --> main.byn:2:26
  |
2 |     for i in range(1, 5, foo=2):
  |                          ^^^ a keyword argument

error: `range` takes one to three integers, found 4
 --> main.byn:4:14
  |
4 |     for i in range(1, 5, 1, 99):
  |              ^^^^^^^^^^^^^^^^^^ wrong number of arguments
  = note: write `range(stop)`, `range(start, stop)` or `range(start, stop, step)`

error: `range` takes one to three integers, found 0
 --> main.byn:6:27
  |
6 |     for i, j in enumerate(range()):
  |                           ^^^^^^^ wrong number of arguments
  = note: write `range(stop)`, `range(start, stop)` or `range(start, stop, step)`

error: `range` takes no keyword arguments
 --> main.byn:8:29
  |
8 |     print([i for i in range(stop=3)])
  |                             ^^^^ a keyword argument

error: `zip` takes no keyword arguments
 --> main.byn:9:31
  |
9 |     for a, b in zip([1], [2], foo=1):
  |                               ^^^ a keyword argument

error: `zip` with `strict=` is not built yet
  --> main.byn:11:34
   |
11 |     for a, b in zip([1, 2], [3], strict=True):
   |                                  ^^^^^^ not built yet
   = note: `zip` stops at the end of the shortest; compare the lengths with `len` first

error: `zip` takes at least one sequence
  --> main.byn:13:14
   |
13 |     for i in zip():
   |              ^^^^^ no sequence
   = note: for example `zip(names, values)`

error: `dict.keys` takes no keyword arguments
  --> main.byn:15:14
   |
15 |     for k in {\"a\": 1}.keys(foo=1):
   |              ^^^^^^^^^^^^^^^^^^^^ a keyword argument"
    );
}

/// The methods of lists, `Array` and `Fixed` whose arguments are positions refuse a keyword; each
/// passed the checker and failed to build (issue #1992).
#[test]
fn a_method_of_a_list_or_an_array_takes_no_keyword() {
    let program = r"
def main():
    xs = [1, 2]
    xs.append(2, foo=3)
    xs.append(value=2)
    print(xs.pop(foo=3))
    print(xs.copy(foo=3))
    a = Array([1.0, 2.0])
    a.fill(9.0, foo=3)
    print(a.copy(foo=3), a.dot(a, foo=3))
    v = Fixed[f64, (3,)].fill(1.0, nonsense=3)
    w = Fixed[f64, (2,)].zeros()
    print(v, w.round(foo=3))
";
    assert_eq!(
        check(program),
        "\
error: `list.append` takes no keyword arguments
 --> main.byn:3:18
  |
3 |     xs.append(2, foo=3)
  |                  ^^^ a keyword argument

error: `list.append` takes no keyword arguments
 --> main.byn:4:15
  |
4 |     xs.append(value=2)
  |               ^^^^^ a keyword argument

error: `list.pop` takes no keyword arguments
 --> main.byn:5:18
  |
5 |     print(xs.pop(foo=3))
  |                  ^^^ a keyword argument

error: `list.copy` takes no keyword arguments
 --> main.byn:6:19
  |
6 |     print(xs.copy(foo=3))
  |                   ^^^ a keyword argument

error: `Array.fill` takes no keyword arguments
 --> main.byn:8:17
  |
8 |     a.fill(9.0, foo=3)
  |                 ^^^ a keyword argument

error: `Array.copy` takes no keyword arguments
 --> main.byn:9:18
  |
9 |     print(a.copy(foo=3), a.dot(a, foo=3))
  |                  ^^^ a keyword argument

error: `Array.dot` takes no keyword arguments
 --> main.byn:9:35
  |
9 |     print(a.copy(foo=3), a.dot(a, foo=3))
  |                                   ^^^ a keyword argument

error: `Fixed.fill` takes no keyword arguments
  --> main.byn:10:36
   |
10 |     v = Fixed[f64, (3,)].fill(1.0, nonsense=3)
   |                                    ^^^^^^^^ a keyword argument

error: `Fixed.round` takes no keyword arguments
  --> main.byn:12:22
   |
12 |     print(v, w.round(foo=3))
   |                      ^^^ a keyword argument"
    );
}

/// A function a built-in class does not have is an error, also when its type arguments are written;
/// the checker let each through, whatever its result was used for (issue #1992).
#[test]
fn a_built_in_class_has_only_its_own_functions() {
    let program = r"
def main():
    a: str = Fixed.zeros(3)
    b: str = Fixed[f64, (2,)].zeros()
    c = list.nonsense(1)
    d = dict[str, int].fromkeys(4)
    e = Array[f64, 1].nonsense(3)
    f = int.from_bytes(3)
    print(a, b, c, d, e, f)
";
    assert_eq!(
        check(program),
        "\
error: `Fixed` has no function `zeros`
 --> main.byn:2:14
  |
2 |     a: str = Fixed.zeros(3)
  |              ^^^^^^^^^^^^^^ not defined
  = note: name its element type and shape: `Fixed[f64, (3,)].zeros()`

error: expected `str`, found `Fixed[f64, (2,)]`
 --> main.byn:3:14
  |
3 |     b: str = Fixed[f64, (2,)].zeros()
  |              ^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `str`

error: `list` has no function `nonsense`
 --> main.byn:4:9
  |
4 |     c = list.nonsense(1)
  |         ^^^^^^^^^^^^^^^^ not defined
  = note: call a method on a value: `value.method()`

error: `dict` has no function `fromkeys`
 --> main.byn:5:9
  |
5 |     d = dict[str, int].fromkeys(4)
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^ not defined
  = note: call a method on a value: `value.method()`

error: `Array` has no function `nonsense`
 --> main.byn:6:9
  |
6 |     e = Array[f64, 1].nonsense(3)
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^ not defined
  = note: with its type written it has `zeros`, `ones` and `fill`; call others on `Array`

error: `int` has no function `from_bytes`
 --> main.byn:7:9
  |
7 |     f = int.from_bytes(3)
  |         ^^^^^^^^^^^^^^^^^ not defined
  = note: call a method on a value: `value.method()`"
    );
}

/// What `min` and `max` refuse with `key=` and `default=` (roadmap 1.7.57): another keyword, a
/// sequence they do not take, a key that is no function, a default of another type, and an
/// element that owns memory, which would be copied unasked.
#[test]
fn min_and_max_say_what_their_keywords_take() {
    let program = r#"
class Named(Struct):
    name: str
    size: f64


def size(n: Named) -> f64:
    return n.size


def main():
    named = [Named("a", 1.0)]
    print(max(named, key=size).name)
    print(max([1, 2], reverse=True), min(3, default=0), max(1, 2, key=abs))
    print(min([1.5], default="none"), max([1j, 2j]), max(named))
    print(min(["a"], key=named), max([1j, 2j], key=abs), min({"a": 1}, default=None))
    print(min(["a"], default=0) + "b")
    print(max([1, 2], default=0.5))
"#;
    assert_eq!(
        check(program),
        r#"error: `max` of a `list[Named]` would copy an element that owns memory
  --> main.byn:12:15
   |
12 |     print(max(named, key=size).name)
   |               ^^^^^ not copied unasked
   = note: sort the list where it is, `values.sort(key=f, reverse=True)`, and use its first element

error: `max(...)` has no parameter `reverse`
  --> main.byn:13:23
   |
13 |     print(max([1, 2], reverse=True), min(3, default=0), max(1, 2, key=abs))
   |                       ^^^^^^^ not a parameter
   = note: its parameters are `key`, `default`

error: `min` with `default=` takes a list, found `i64`
  --> main.byn:13:42
   |
13 |     print(max([1, 2], reverse=True), min(3, default=0), max(1, 2, key=abs))
   |                                          ^ not a list

error: `max` with `key=` or `default=` takes one sequence
  --> main.byn:13:57
   |
13 |     print(max([1, 2], reverse=True), min(3, default=0), max(1, 2, key=abs))
   |                                                         ^^^^^^^^^^^^^^^^^^ wrong number of arguments
   = note: put the values in a list, `max([a, b], key=f)`

error: `default=` of `min` is a `f64` or `None` here, found `str`
  --> main.byn:14:30
   |
14 |     print(min([1.5], default="none"), max([1j, 2j]), max(named))
   |                              ^^^^^^ type `str`

error: `max` is not defined on complex numbers
  --> main.byn:14:43
   |
14 |     print(min([1.5], default="none"), max([1j, 2j]), max(named))
   |                                           ^^^^^^^^ complex numbers
   = note: complex numbers have no order; compare their moduli with `abs(z)`

error: `max` of a `list[Named]` is not built yet
  --> main.byn:14:58
   |
14 |     print(min([1.5], default="none"), max([1j, 2j]), max(named))
   |                                                          ^^^^^ not built yet
   = note: a list of numbers, `bool`s, `str`s or tuples of those has an order; give `key=` for any other

error: `named` cannot be the `key=` of `min`
  --> main.byn:15:26
   |
15 |     print(min(["a"], key=named), max([1j, 2j], key=abs), min({"a": 1}, default=None))
   |                          ^^^^^ not a function that can be a key
   = note: `key=` takes a function you define, `len`, `abs`, `str.lower` or `str.upper`; write `def` for any other

error: `min` with `default=` takes a list, found `dict[str, i64]`
  --> main.byn:15:62
   |
15 |     print(min(["a"], key=named), max([1j, 2j], key=abs), min({"a": 1}, default=None))
   |                                                              ^^^^^^^^ not a list

error: `default=` of `min` is a `str` or `None` here, found `i64`
  --> main.byn:16:30
   |
16 |     print(min(["a"], default=0) + "b")
   |                              ^ type `i64`

error: `default=` of `max` is a `i64` or `None` here, found `f64`
  --> main.byn:17:31
   |
17 |     print(max([1, 2], default=0.5))
   |                               ^^^ type `f64`"#
    );
}
