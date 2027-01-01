//! Mistakes in calls of Python's everyday built-in functions, `any`, `all`, `next` and `sum` of a
//! generator, end to end: programs go through every stage up to the type checker, and the
//! diagnostics are compared in full. What the calls give is tested in
//! `build/everyday_built_ins.rs`.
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

/// `any` and `all` of values that are not `bool`s, a generator where none is taken, and the
/// start of a `sum` over a generator.
#[test]
fn generators_and_truth_tests_are_checked() {
    let program = r#"
def all(xs: list[bool]) -> bool:
    return len(xs) == 0


def main():
    xs = [1, 0]
    ws = ["a", "b"]
    print(any(xs), any(w for w in ws), any([1.0, None]), any("abc"), any())
    print(any(Array.zeros((2, 2)) > 0.0), any(iterable=[True]))
    print(all(x > 1 for x in xs), len(x for x in xs))
    print(sum(w for w in ws), sum((x for x in xs), len(ws)))
    xs.extend(x for x in [1, 2] if x not in xs)
"#;
    assert_eq!(
        check_one(program),
        r#"error: generator expressions are not supported
  --> main.byn:10:39
   |
10 |     print(all(x > 1 for x in xs), len(x for x in xs))
   |                                       ^^^^^^^^^^^^^
   = note: `sum`, `any`, `all`, `next`, `list`, `sorted`, `set`, `dict`, `min`, `max`, `fsum` and `join` take one, as their first argument
   = note: write a list comprehension instead: `[x for x in xs]`

error: generator expressions are not supported
  --> main.byn:12:15
   |
12 |     xs.extend(x for x in [1, 2] if x not in xs)
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = note: `sum`, `any`, `all`, `next`, `list`, `sorted`, `set`, `dict`, `min`, `max`, `fsum` and `join` take one, as their first argument
   = note: write a loop with `append` instead, since `extend` adds each value before the next is made

error: `any` needs `bool`s, found `list[i64]`
 --> main.byn:8:15
  |
8 |     print(any(xs), any(w for w in ws), any([1.0, None]), any("abc"), any())
  |               ^^ not `bool`s
  = note: say what counts: `any(x != 0 for x in xs)`

error: `any` needs `bool`s, found `str`
 --> main.byn:8:24
  |
8 |     print(any(xs), any(w for w in ws), any([1.0, None]), any("abc"), any())
  |                        ^^^^^^^^^^^^^ not `bool`s
  = note: say what counts: `any(len(s) > 0 for s in xs)`

error: `any` needs `bool`s, found `list[f64 | None]`
 --> main.byn:8:44
  |
8 |     print(any(xs), any(w for w in ws), any([1.0, None]), any("abc"), any())
  |                                            ^^^^^^^^^^^ not `bool`s
  = note: say what counts: `any(x is not None for x in xs)`

error: `any` takes a list or an array of `bool`s, or a generator, found `str`
 --> main.byn:8:62
  |
8 |     print(any(xs), any(w for w in ws), any([1.0, None]), any("abc"), any())
  |                                                              ^^^^^ not `bool`s

error: `any` takes one sequence, found 0 values
 --> main.byn:8:70
  |
8 |     print(any(xs), any(w for w in ws), any([1.0, None]), any("abc"), any())
  |                                                                      ^^^^^ wrong number of arguments
  = note: write `any([first, second])`, or `first or second`

error: `any` of an array of rank 2 or more
 --> main.byn:9:15
  |
9 |     print(any(Array.zeros((2, 2)) > 0.0), any(iterable=[True]))
  |               ^^^^^^^^^^^^^^^^^^^^^^^^^ not rank 1
  = note: test every element with `a.any()`

error: `any` takes no keyword arguments
 --> main.byn:9:47
  |
9 |     print(any(Array.zeros((2, 2)) > 0.0), any(iterable=[True]))
  |                                               ^^^^^^^^ a keyword argument

error: generator expressions are not supported
  --> main.byn:10:15
   |
10 |     print(all(x > 1 for x in xs), len(x for x in xs))
   |               ^^^^^^^^^^^^^^^^^
   = note: only the built-in `sum`, `any`, `all` and `next` take one: write a list, in `[` and `]`

error: `sum` of values of type `str`
  --> main.byn:11:15
   |
11 |     print(sum(w for w in ws), sum((x for x in xs), len(ws)))
   |               ^^^^^^^^^^^^^ not numbers

error: the start of a `sum` over a generator cannot call a function
  --> main.byn:11:52
   |
11 |     print(sum(w for w in ws), sum((x for x in xs), len(ws)))
   |                                                    ^^^^^^^ a call
   = note: compute the start on the line before, and give `sum` its name"#
    );
}

/// `next` gives a generator's value away, so one that a list still owns is copied: a text or an
/// array lent out as it stands was freed twice. A number needs no copy.
#[test]
fn next_of_a_generator_cannot_move_an_element() {
    let program = r#"
class Star(Struct):
    name: str
    flux: f64


def main():
    stars = [Star("Vega", 1.0)]
    rows = [Array([1.0, 2.0])]
    print(next((s.name for s in stars if s.flux > 0), "none"))
    row = next((r for r in rows if r[0] > 0.0), None)
    print(next((s.flux for s in stars), 0.0))
    print(next((s.name.copy() for s in stars), "none"), row is None)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `s` borrows an element of `stars`, so it cannot be moved
 --> main.byn:9:17
  |
9 |     print(next((s.name for s in stars if s.flux > 0), "none"))
  |                 ^^^^^^ moved here
  = note: to keep the value, keep a copy: `print(next((s.name.copy() for s in stars if s.flux > 0), "none"))`

error: `r` borrows an element of `rows`, so it cannot be moved
  --> main.byn:10:17
   |
10 |     row = next((r for r in rows if r[0] > 0.0), None)
   |                 ^ moved here
   = note: to keep the element, keep a copy: `row = next((r.copy() for r in rows if r[0] > 0.0), None)`"#
    );
}

/// `next` of a value that is no iterator, of a generator with no default, with a default of
/// another type, with other arguments, and the errors a default does not take away.
#[test]
fn next_with_a_default_is_checked() {
    let program = r#"
import csv


class Down(Struct):
    left: int

    def __next__(self: InOut[Self]) -> Raises[str, StopIteration | ValueError]:
        if self.left == 0:
            raise StopIteration()
        raise ValueError("five")


def main() -> Raises[None, OSError]:
    xs = [1, 2, 3]
    print(next(xs), next(x for x in xs), next((x for x in xs), "none"))
    print(next((x for x in xs), default=0), next())
    rows = csv.reader(["a,b"])
    print(next(rows, 0))
    print(next(rows))
    down = Down(1)
    print(next(down, "none"))
    print(next(xs, None))
    print(next(open("stars.csv"), ""))
"#;
    assert_eq!(
        check_one(program),
        r#"error: `next` cannot take a value from `list[i64]`
  --> main.byn:15:16
   |
15 |     print(next(xs), next(x for x in xs), next((x for x in xs), "none"))
   |                ^^ not an iterator
   = note: an iterator is a class with `def __next__(self: InOut[Self]) -> Raises[T, StopIteration]`; take an element of a list or `str` by its position, `xs[0]`

error: `next` of a generator expression needs a default
  --> main.byn:15:21
   |
15 |     print(next(xs), next(x for x in xs), next((x for x in xs), "none"))
   |                     ^^^^^^^^^^^^^^^^^^^ no value to give when nothing passes
   = note: write `next((...), None)`, which gives `None` when nothing passes

error: `default` has type `i64`, found `str`
  --> main.byn:15:64
   |
15 |     print(next(xs), next(x for x in xs), next((x for x in xs), "none"))
   |                                                                ^^^^^^ type `str`

error: `next` takes an iterator and an optional default
  --> main.byn:16:11
   |
16 |     print(next((x for x in xs), default=0), next())
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: write `next(it)`, which raises `StopIteration` at the end, or `next(it, default)`, which gives `default` there

error: `next` takes an iterator and an optional default
  --> main.byn:16:45
   |
16 |     print(next((x for x in xs), default=0), next())
   |                                             ^^^^^^ wrong arguments
   = note: write `next(it)`, which raises `StopIteration` at the end, or `next(it, default)`, which gives `default` there

error: `default` has type `list[str]`, found `i64`
  --> main.byn:18:22
   |
18 |     print(next(rows, 0))
   |                      ^ type `i64`

error: `next` can fail with `StopIteration`, which is not handled here
  --> main.byn:19:11
   |
19 |     print(next(rows))
   |           ^^^^^^^^^^ can fail with `StopIteration`
   = note: catch it with `try:` and `except StopIteration:`, or let it pass on by declaring `-> Raises[None, OSError | StopIteration | ValueError]`

error: `next` can fail with `ValueError`, which is not handled here
  --> main.byn:21:11
   |
21 |     print(next(down, "none"))
   |           ^^^^^^^^^^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, OSError | StopIteration | ValueError]`

error: `next` cannot take a value from `list[i64]`
  --> main.byn:22:16
   |
22 |     print(next(xs, None))
   |                ^^ not an iterator
   = note: an iterator is a class with `def __next__(self: InOut[Self]) -> Raises[T, StopIteration]`; take an element of a list or `str` by its position, `xs[0]`

error: `next` cannot take a value from `File`
  --> main.byn:23:16
   |
23 |     print(next(open("stars.csv"), ""))
   |                ^^^^^^^^^^^^^^^^^ not an iterator
   = note: read one line with `f.readline()`, which gives `""` at the end of the file"#
    );
}

/// `len` of a tuple with `*Ts` is not known in the function's body, `repr` takes one value, and
/// `float` of text the compiler cannot read as a number can fail (roadmap 1.7.121).
#[test]
fn repr_len_and_float_say_what_they_cannot_take() {
    let program = r#"
def size[*Ts](values: tuple[*Ts]) -> int:
    return len(values)


def main():
    print(size((1, 2)), repr(1, 2), float("abc"))
"#;
    assert_eq!(
        check_one(program),
        r#"error: `len` of `tuple[*Ts]` is not built yet
 --> main.byn:2:16
  |
2 |     return len(values)
  |                ^^^^^^ not built yet
  = note: how many items `*Ts` stands for is known only at each call

error: `repr` of 2 values is not built
 --> main.byn:6:25
  |
6 |     print(size((1, 2)), repr(1, 2), float("abc"))
  |                         ^^^^^^^^^^ wrong number of values
  = note: give it one value

error: `float` can fail with `ValueError`, which is not handled here
 --> main.byn:6:37
  |
6 |     print(size((1, 2)), repr(1, 2), float("abc"))
  |                                     ^^^^^^^^^^^^ can fail with `ValueError`
  = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, ValueError]`"#
    );
}

/// A heap of values without an order is refused where the program calls the library, which names
/// the comparison it needs (roadmap 1.7.132). A program's own type parameter still needs a bound.
#[test]
fn a_heap_needs_values_with_an_order() {
    let program = r"
from heapq import heappush


def least[T](x: T, y: T) -> bool:
    return x < y


def main():
    heap: list[complex] = []
    heappush(heap, 1j)
";
    let shown = check_one(program);
    let bound = "error: `<` cannot order `T` values";
    let call = "error: `heappush` cannot take `complex128` as its `T`: `<` cannot order \
                `complex128` values\n  --> main.byn:10:5";
    assert!(shown.contains(bound), "{shown}");
    assert!(shown.contains(call), "{shown}");
}
