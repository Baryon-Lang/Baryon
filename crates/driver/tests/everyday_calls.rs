//! Mistakes in calls of Python's everyday built-in functions, `any`, `all` and `sum` of a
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
"#;
    assert_eq!(
        check_one(program),
        r#"error: generator expressions are not supported
  --> main.byn:10:39
   |
10 |     print(all(x > 1 for x in xs), len(x for x in xs))
   |                                       ^^^^^^^^^^^^^
   = note: `sum`, `any`, `all`, `list`, `sorted`, `set`, `min`, `max` and `join` take one, as their first argument
   = note: write a list comprehension instead: `[x for x in xs]`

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
   = note: only the built-in `sum`, `any` and `all` take one: write a list, in `[` and `]`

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
