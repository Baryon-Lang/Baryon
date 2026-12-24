//! Checking `Array.sort`, `a.sort()`, `Array.flip`, `Array.searchsorted` and `Array.unique`
//! (roadmap 1.14.29), end to end: programs that misuse them go through the parser, the syntax
//! check, the resolver and the checker, and the rendered diagnostics are compared in full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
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

/// A read-only parameter is not sorted in place, and a call without an array, or of a list, of
/// text, of elements with no order or of a rank or axis not built, says what to write.
#[test]
fn sorting_says_what_it_takes() {
    let program = r#"
def lent(a: Array[f64, 1]) -> None:
    a.sort()


def main() -> None:
    a = Array([2, 1])
    m = Array([[2, 1]])
    words = Array(["b", "a"])
    print(Array.sort(), Array.sort(5), Array.sort([2, 1]), Array.sort(a, axis=0))
    print(Array.sort(words), Array.flip(words), Array.flip([2, 1]))
    print(Array.sort(Array([True])), Array.sort(Array.zeros((2, 2, 2))))
    m.sort()
    a.sort(axis=0)
"#;
    assert_eq!(
        check_one(program),
        r"error: `a` is a read-only parameter, so it cannot be changed
 --> main.byn:2:5
  |
2 |     a.sort()
  |     ^ changed here
  = note: to change the caller's value, declare `a: InOut[Array[f64, 1]]`; to change a copy, start with `work = a.copy()`

error: `Array.sort` takes the array first
 --> main.byn:9:11
  |
9 |     print(Array.sort(), Array.sort(5), Array.sort([2, 1]), Array.sort(a, axis=0))
  |           ^^^^^^^^^^^^ no array
  = note: for example `Array.sort(a)`

error: `sort` needs an `Array` of numbers, found `i64`
 --> main.byn:9:36
  |
9 |     print(Array.sort(), Array.sort(5), Array.sort([2, 1]), Array.sort(a, axis=0))
  |                                    ^ not an array
  = note: for example `Array.sort(a)`

error: `sort` needs an `Array` of numbers, found `list[i64]`
 --> main.byn:9:51
  |
9 |     print(Array.sort(), Array.sort(5), Array.sort([2, 1]), Array.sort(a, axis=0))
  |                                                   ^^^^^^ a list
  = note: `sorted(values)` sorts a list, and `Array(values)` makes an array of one

error: `Array.sort` has no parameter `axis`
 --> main.byn:9:74
  |
9 |     print(Array.sort(), Array.sort(5), Array.sort([2, 1]), Array.sort(a, axis=0))
  |                                                                          ^^^^ unknown parameter

error: `sort` needs an `Array` of numbers, found `Array[str, 1]`
  --> main.byn:10:22
   |
10 |     print(Array.sort(words), Array.flip(words), Array.flip([2, 1]))
   |                      ^^^^^ not an array of numbers
   = note: sort it by its positions: `words[words.argsort()]`

error: `flip` needs an `Array` of numbers, found `Array[str, 1]`
  --> main.byn:10:41
   |
10 |     print(Array.sort(words), Array.flip(words), Array.flip([2, 1]))
   |                                         ^^^^^ not an array of numbers
   = note: take it from the end: `words[::-1]`

error: `flip` needs an `Array` of numbers, found `list[i64]`
  --> main.byn:10:60
   |
10 |     print(Array.sort(words), Array.flip(words), Array.flip([2, 1]))
   |                                                            ^^^^^^ a list
   = note: make an array of it: `Array(values)`

error: `sort` needs an `Array` of numbers, found `Array[bool, 1]`
  --> main.byn:11:22
   |
11 |     print(Array.sort(Array([True])), Array.sort(Array.zeros((2, 2, 2))))
   |                      ^^^^^^^^^^^^^ its elements have no order
   = note: it takes arrays of whole numbers or floats

error: `sort` takes an array of rank 1 or 2, found `Array[f64, 3]`
  --> main.byn:11:49
   |
11 |     print(Array.sort(Array([True])), Array.sort(Array.zeros((2, 2, 2))))
   |                                                 ^^^^^^^^^^^^^^^^^^^^^^ a rank not built yet

error: `sort` sorts an array of rank 1 and takes no arguments, found `Array[i64, 2]`
  --> main.byn:12:5
   |
12 |     m.sort()
   |     ^^^^^^^^ not sorted in place
   = note: `Array.sort(m, axis=0)` gives a new matrix with its columns sorted, and `Array.sort(m)` one with its rows sorted

error: `sort` sorts an array of rank 1 and takes no arguments, found `Array[i64, 1]`
  --> main.byn:13:5
   |
13 |     a.sort(axis=0)
   |     ^^^^^^^^^^^^^^ not sorted in place
   = note: `Array.sort(m, axis=0)` gives a new matrix with its columns sorted, and `Array.sort(m)` one with its rows sorted"
    );
}

/// The same for `searchsorted` and `unique`, whose keywords that decide the type of the result
/// are written out; an argument's own error is reported once.
#[test]
fn looking_up_and_distinct_elements_say_what_they_take() {
    let program = r#"
def main() -> None:
    a = Array([2, 1])
    m = Array([[2, 1]])
    words = Array(["b", "a"])
    flag = True
    print(Array.unique(words), Array.unique(Array([1j])), Array.unique(m))
    print(Array.unique(a, return_counts=flag), Array.unique(a, axis=0))
    print(Array.searchsorted(words, "a"), Array.searchsorted(a, 1.5))
    print(Array.unique(missing), Array.unique(a + "x"))
"#;
    assert_eq!(
        check_one(program),
        r#"error: undefined name `missing`
 --> main.byn:9:24
  |
9 |     print(Array.unique(missing), Array.unique(a + "x"))
  |                        ^^^^^^^ not defined in this scope

error: `unique` needs an `Array` of numbers, found `Array[str, 1]`
 --> main.byn:6:24
  |
6 |     print(Array.unique(words), Array.unique(Array([1j])), Array.unique(m))
  |                        ^^^^^ not an array of numbers
  = note: `words.unique()` gives each distinct element once, in the order they first appear

error: `unique` needs an `Array` of numbers, found `Array[complex128, 1]`
 --> main.byn:6:45
  |
6 |     print(Array.unique(words), Array.unique(Array([1j])), Array.unique(m))
  |                                             ^^^^^^^^^^^ its elements have no order
  = note: it takes arrays of whole numbers or floats

error: `unique` takes an array of rank 1, found `Array[i64, 2]`
 --> main.byn:6:72
  |
6 |     print(Array.unique(words), Array.unique(Array([1j])), Array.unique(m))
  |                                                                        ^ a rank not built yet
  = note: for the distinct elements of the whole array, read it as one row: `Array.unique(m.reshape(m.size))`

error: `return_counts` is written out as `True` or `False`
 --> main.byn:7:41
  |
7 |     print(Array.unique(a, return_counts=flag), Array.unique(a, axis=0))
  |                                         ^^^^ not `True` or `False`
  = note: it decides how many arrays the call gives, so the compiler reads it

error: `Array.unique` takes no `axis` yet
 --> main.byn:7:64
  |
7 |     print(Array.unique(a, return_counts=flag), Array.unique(a, axis=0))
  |                                                                ^^^^ not built yet
  = note: it gives the distinct elements of an array of rank 1

error: `searchsorted` needs an `Array` of numbers, found `Array[str, 1]`
 --> main.byn:8:30
  |
8 |     print(Array.searchsorted(words, "a"), Array.searchsorted(a, 1.5))
  |                              ^^^^^ not an array of numbers
  = note: it takes arrays of whole numbers or floats

error: `v` has type `i64` here, found `f64`
 --> main.byn:8:65
  |
8 |     print(Array.searchsorted(words, "a"), Array.searchsorted(a, 1.5))
  |                                                                 ^^^ type `f64`
  = note: say how it becomes whole: `int(1.5)` drops the fraction, `round(1.5)` rounds

error: `+` cannot combine `Array[i64, 1]` and `str`
 --> main.byn:9:47
  |
9 |     print(Array.unique(missing), Array.unique(a + "x"))
  |                                               ^^^^^^^ shapes do not match
  = note: combine two arrays, or an array and a single number"#
    );
}
