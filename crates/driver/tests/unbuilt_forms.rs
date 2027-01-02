//! Programs that the check accepted until row 1.9.2288 and `baryon build` then refused, or ran on
//! for ever, each reported by the check with what to write instead.
//!
//! `build_refusals.rs` holds every error that a build can give to a program the check refuses; the
//! tests here hold the text of each error the check gained. They live in the driver because they
//! need several implementations, and only an application crate may depend on more than one
//! (decision 0001).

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

/// Forms that Python runs and no later stage builds, one or more on a line.
const FORMS: &str = r#"from enum import Enum

V2 = Fixed[f64, (2,)]


class Spin(Enum):
    UP = 1
    DOWN = 2


class Point(Struct, Copy):
    x: f64


class Ball(Struct):
    x: f64


class Box(Struct):
    sides: list[f64]


def main():
    points: Array[Point, 1] = Array([Point(1.0)])
    spins: Array[Spin, 1] = Array([Spin.UP])
    places = Array.fill(3, V2(1.0, 2.0))
    place = V2(1.0, 2.0)
    print(points.sum(), spins.max(), places.sum())
    print((points == points).any(), (places == places).any())
    print(Point(1.0) in points, 2 in spins, place in places, 1.0 in place)
    print(points, places)
    print(spins)
    places += places
    print(abs(points), abs(spins), abs(places))
    print(round(Array([1.5]), 1), round(place, 1), round(True, 1), round(Spin.UP, 1))
    shape: Ball | Box = Ball(1.0)
    print(shape == shape, round(shape, 1))
    for i, k in enumerate(prange(3)):
        print(i, k)
    for i in prange(2.0):
        print(i)
    for i in prange(0, 9, 0):
        print(i)
    step = 2
    for i in prange(0, 9, step):
        print(i)
    for i in prange(3, accumulate=place):
        place[0] += 1.0
    match (1, 2):
        case (a, 1) | (1, a):
            print(a)
        case _:
            print(0)
    matrix = Array.zeros((2, 2))
    matrix @= matrix
    later = ...
    first = [1]
    second = [2]
    (first if step > 1 else second).append(3)
    print("\N{BULLET}")
"#;

/// What the check says of [`FORMS`].
const FORMS_REPORT: &str = r#"error: `Array[Point, 1]` has no `sum`
  --> main.byn:28:11
   |
28 |     print(points.sum(), spins.max(), places.sum())
   |           ^^^^^^^^^^^^ not numbers
   = note: make an array of numbers of it first: `Array([item.x for item in items])`

error: `Array[Spin, 1]` has no `max`
  --> main.byn:28:25
   |
28 |     print(points.sum(), spins.max(), places.sum())
   |                         ^^^^^^^^^^^ not numbers
   = note: make an array of numbers of it first: `Array([item.x for item in items])`

error: `Array[Fixed[f64, (2,)], 1]` has no `sum`
  --> main.byn:28:38
   |
28 |     print(points.sum(), spins.max(), places.sum())
   |                                      ^^^^^^^^^^^^ not numbers
   = note: make an array of numbers of it first: `Array([item[0] for item in items])`

error: `==` on an array of `Point` is not built yet
  --> main.byn:29:18
   |
29 |     print((points == points).any(), (places == places).any())
   |                  ^^^^^^^^^^ not built yet
   = note: compare element by element: `Array([a == b for a, b in zip(first, second)])`

error: `==` on `Array[Fixed[f64, (2,)], 1]` is not built yet
  --> main.byn:29:44
   |
29 |     print((points == points).any(), (places == places).any())
   |                                            ^^^^^^^^^^ not built yet
   = note: work on one element at a time: `for i in range(len(r)): r[i] += v[i] * step`

error: `in` on an array of `Point` is not built yet
  --> main.byn:30:21
   |
30 |     print(Point(1.0) in points, 2 in spins, place in places, 1.0 in place)
   |                     ^^^^^^^^^^ not built yet
   = note: ask each element: `any(item == wanted for item in items)`

error: `in` looks for a `Spin` in `Array[Spin, 1]`, found `i64`
  --> main.byn:30:34
   |
30 |     print(Point(1.0) in points, 2 in spins, place in places, 1.0 in place)
   |                                  ^^^^^^^^^ never equal

error: `in` on an array of `Fixed[f64, (2,)]` is not built yet
  --> main.byn:30:50
   |
30 |     print(Point(1.0) in points, 2 in spins, place in places, 1.0 in place)
   |                                                  ^^^^^^^^^^ not built yet
   = note: ask each element: `any((item == wanted).all() for item in items)`

error: `in` on a `Fixed[f64, (2,)]` is not built yet
  --> main.byn:30:65
   |
30 |     print(Point(1.0) in points, 2 in spins, place in places, 1.0 in place)
   |                                                                 ^^^^^^^^^ not built yet
   = note: ask each element: `any(item == wanted for item in values)`

error: an array of `Point` cannot be shown yet
  --> main.byn:31:11
   |
31 |     print(points, places)
   |           ^^^^^^ not built yet
   = note: show its elements: `for item in items: print(item)`

error: an array of `Fixed[f64, (2,)]` cannot be shown yet
  --> main.byn:31:19
   |
31 |     print(points, places)
   |                   ^^^^^^ not built yet
   = note: show its elements: `for item in items: print(item)`

error: an array of `Spin` cannot be shown yet
  --> main.byn:32:11
   |
32 |     print(spins)
   |           ^^^^^ not built yet
   = note: show its elements: `for item in items: print(item)`

error: `+` on `Array[Fixed[f64, (2,)], 1]` is not built yet
  --> main.byn:33:5
   |
33 |     places += places
   |     ^^^^^^^^^^^^^^^^ not built yet
   = note: work on one element at a time: `for i in range(len(r)): r[i] += v[i] * step`

error: `abs` does not take `Array[Point, 1]`
  --> main.byn:34:11
   |
34 |     print(abs(points), abs(spins), abs(places))
   |           ^^^^^^^^^^^ not a number
   = note: make an array of numbers of it first: `abs(Array([item.x for item in items]))`

error: `abs` does not take `Array[Spin, 1]`
  --> main.byn:34:24
   |
34 |     print(abs(points), abs(spins), abs(places))
   |                        ^^^^^^^^^^ not a number
   = note: make an array of numbers of it first: `abs(Array([item.x for item in items]))`

error: `abs` does not take `Array[Fixed[f64, (2,)], 1]`
  --> main.byn:34:36
   |
34 |     print(abs(points), abs(spins), abs(places))
   |                                    ^^^^^^^^^^^ not a number
   = note: take it of each element: `[abs(item) for item in items]`

error: `round` does not take `Array[f64, 1]`
  --> main.byn:35:11
   |
35 |     print(round(Array([1.5]), 1), round(place, 1), round(True, 1), round(Spin.UP, 1))
   |           ^^^^^^^^^^^^^^^^^^^^^^ not a number
   = note: it is a method there: `values.round(2)`

error: `round` does not take `Fixed[f64, (2,)]`
  --> main.byn:35:35
   |
35 |     print(round(Array([1.5]), 1), round(place, 1), round(True, 1), round(Spin.UP, 1))
   |                                   ^^^^^^^^^^^^^^^ not a number
   = note: round each number of it: `round(values[0], 2)`

error: `round` does not take `bool`
  --> main.byn:35:52
   |
35 |     print(round(Array([1.5]), 1), round(place, 1), round(True, 1), round(Spin.UP, 1))
   |                                                    ^^^^^^^^^^^^^^ not a number
   = note: a `bool` has no digits to round; `int(value)` is the number

error: `round` does not take `Spin`
  --> main.byn:35:68
   |
35 |     print(round(Array([1.5]), 1), round(place, 1), round(True, 1), round(Spin.UP, 1))
   |                                                                    ^^^^^^^^^^^^^^^^^ not a number
   = note: `round` takes a number and how many digits to keep: `round(2.718, 2)`

error: `==` on `Ball | Box` is not built yet
  --> main.byn:37:16
   |
37 |     print(shape == shape, round(shape, 1))
   |                ^^^^^^^^^ not built yet
   = note: find out which member each is with `match`, and compare those

error: `round` does not take `Ball | Box`
  --> main.byn:37:27
   |
37 |     print(shape == shape, round(shape, 1))
   |                           ^^^^^^^^^^^^^^^ not a number
   = note: `round` takes a number and how many digits to keep: `round(2.718, 2)`

error: `prange` inside another iterator is not built yet
  --> main.byn:38:27
   |
38 |     for i, k in enumerate(prange(3)):
   |                           ^^^^^^^^^ not built yet
   = note: let the loop go over `prange` alone, `for i in prange(...):`, and read each sequence at `i`

error: `prange` counts in integers, found `f64`
  --> main.byn:40:21
   |
40 |     for i in prange(2.0):
   |                     ^^^ not an integer

error: `prange` with a step of 0 never ends
  --> main.byn:42:27
   |
42 |     for i in prange(0, 9, 0):
   |                           ^ a step of 0
   = note: leave the step out to count by 1

error: the step of `prange` must be a constant
  --> main.byn:45:27
   |
45 |     for i in prange(0, 9, step):
   |                           ^^^^ known only when the program runs
   = note: count the passes and compute the number from each: `for k in prange(n):`, then `i = start + k * step`

error: `accumulate=` into a `Fixed[f64, (2,)]` is not built yet
  --> main.byn:47:35
   |
47 |     for i in prange(3, accumulate=place):
   |                                   ^^^^^ not built yet
   = note: add into an `Array` with as many elements, `total = Array.zeros(3)`

error: a pattern with `|` that binds a name is not built yet
  --> main.byn:50:14
   |
50 |         case (a, 1) | (1, a):
   |              ^^^^^^^^^^^^^^^ binds a name
   = note: write a `case` for each pattern

error: `@=` is not built yet
  --> main.byn:55:5
   |
55 |     matrix @= matrix
   |     ^^^^^^^^^^^^^^^^ not built yet
   = note: write the product out: `matrix = matrix @ matrix`

error: `...` is not built as a value
  --> main.byn:56:13
   |
56 |     later = ...
   |             ^^^ not a value yet
   = note: for a value that is not there yet, write `None`

error: a character written by its name, `\N{...}`, is not built yet
  --> main.byn:60:11
   |
60 |     print("\N{BULLET}")
   |           ^^^^^^^^^^^^ not built yet
   = note: write the character itself, or its number: `"\u2022"` is a bullet

error: changing the value of a conditional expression is not built yet
  --> main.byn:59:6
   |
59 |     (first if step > 1 else second).append(3)
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: choose with an `if` statement, and change each value in its own branch"#;

/// Every error of [`FORMS`], as the check shows it.
#[test]
fn forms_no_stage_builds_are_reported() {
    assert_eq!(check_one(FORMS), FORMS_REPORT);
}

/// A constant made from a text, a changed argument left out, a function that warns at its caller's
/// line read as a value, and a class inside a function.
const DECLARATIONS: &str = r#"import warnings

A: Final = "text"
B: Final = A + 1


def cleared(xs: InOut[list[int]] = []):
    xs.clear()


def warner(x: f64) -> f64:
    warnings.warn("at the caller", stacklevel=2)
    return x


def main():
    cleared()
    print(sorted([1.0], key=warner), B)

    class Inner(Struct):
        x: int
"#;

/// What the check says of [`DECLARATIONS`].
const DECLARATIONS_REPORT: &str = r"error: a call cannot leave out `xs`, which `cleared` changes
  --> main.byn:17:5
   |
17 |     cleared()
   |     ^^^^^^^^^ an `InOut` argument is missing
   = note: pass a variable for it: `xs=work`

error: a class inside a function is not built yet
  --> main.byn:20:5
   |
20 |     class Inner(Struct):
   |     ^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: define it at the top of the file, before the function

error: a function that warns at its caller's line is not built as a value yet
  --> main.byn:18:29
   |
18 |     print(sorted([1.0], key=warner), B)
   |                             ^^^^^^ its caller is not known here
   = note: call it directly, pass a `lambda` that calls it, or leave out `stacklevel=2`

error: `B` cannot be used: `A` is a `str`, so it is not a number
  --> main.byn:18:38
   |
18 |     print(sorted([1.0], key=warner), B)
   |                                      ^ used here
  ::: main.byn:4:12
   |
 4 | B: Final = A + 1
   |            - used in a constant expression";

/// Every error of [`DECLARATIONS`], as the check shows it.
#[test]
fn classes_defaults_and_constants_are_reported() {
    assert_eq!(check_one(DECLARATIONS), DECLARATIONS_REPORT);
}

/// Calls of generic functions with types their bodies are not built for.
const CALLS: &str = r"class Point(Struct, Copy):
    x: f64


def product[T: Number](values: Array[T, 1]) -> T:
    total = T(1)
    for i in prange(len(values)):
        total *= values[i]
    return total


def shown[T: Copy](values: Array[T, 1]):
    print(values)


def filled[T: Copy](value: T, count: int) -> Array[T, 1]:
    return Array([value for _ in range(count)])


def grown[T: Copy](value: T, count: int) -> int:
    return 0 if count == 0 else grown((value, value), count - 1)


def main():
    print(product(Array([2.0, 3.0])))
    shown(Array([1.0]))
    shown(Array([Point(1.0)]))
    print(filled((1, 2.0), 3)[0])
    print(grown(1, 2), grown(1.0, 3))
";

/// What the check says of [`CALLS`].
const CALLS_REPORT: &str = r"error: `shown` cannot take `Point` as its `T`: an array of `Point` cannot be shown yet
  --> main.byn:27:5
   |
27 |     shown(Array([Point(1.0)]))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^ called here
  ::: main.byn:13:11
   |
13 |     print(values)
   |           ------ not built yet
   = note: show its elements: `for item in items: print(item)`

error: `filled` cannot take `tuple[i64, f64]` as its `T`: an array in generic code cannot hold `tuple[i64, f64]` yet
  --> main.byn:28:11
   |
28 |     print(filled((1, 2.0), 3)[0])
   |           ^^^^^^^^^^^^^^^^^^^ called here
  ::: main.byn:17:12
   |
17 |     return Array([value for _ in range(count)])
   |            ------------------------------------ an array of them

error: `grown` is called with ever larger types, so compiling it would never end
  --> main.byn:21:33
   |
21 |     return 0 if count == 0 else grown((value, value), count - 1)
   |                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a larger type at every step
   = note: each type a generic function is called with is compiled on its own, before the program runs; pass a value of the same type at every step, such as a `list`";

/// Every error of [`CALLS`], as the check shows it.
#[test]
fn calls_of_generic_functions_are_reported() {
    assert_eq!(check_one(CALLS), CALLS_REPORT);
}
