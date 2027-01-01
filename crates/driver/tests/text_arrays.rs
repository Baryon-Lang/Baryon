//! Text arrays, `Array[str, 1]` (roadmap 3.13.3, decision 0045), through every stage up to
//! the type checker: the type, building one from a list, what reads it, and the mistakes and
//! the uses not built yet that it reports.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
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

/// A program that uses a text array every way the checker knows: `uses` holds one mistake
/// or one use not built yet on each line, and `fine` only what is built.
const PROGRAM: &str = r#"
class Tag(Struct):
    label: str
    names: Array[str, 1]


def uses(other: Array[str, 1], counts: Array[i64, 1]):
    names = Array(["a", "b"])
    grid: Array[str, 2] = Array(["a"])
    wrong: Array[str, 1] = Array([1.0])
    names[0] += "q"
    kept = names[0]
    part = names[Array([1.5])]
    both = names[0, 1]
    joined = names + other
    same = names == counts
    found = 5 in names
    total = names.sum()
    turned = names.T
    least = min(names)
    print([names.copy()])
    text = f"{[names.copy()]}"
    numbers: Array[i64, 1] = names.copy()
    texts: Array[str, 1] = counts.copy()
    zeros = Array.zeros(3, str)
    moved = names
    again = len(names)


def fine(names: Array[str, 1]) -> Array[str, 1]:
    count = len(names)
    first = names[0].copy()
    for name in names:
        count += len(name)
    for position, name in enumerate(reversed(names)):
        count += position
    empty: Array[str, 1] = Array([])
    part = names[1:]
    chosen = part[Array([True, False])]
    taken = names[Array([0, 0])][::-1]
    same = (names == part) | ("m" <= names)
    found = "a" in names and first not in part
    print(names, part)
    shown = f"{taken} {names[:1]}" + str(part)
    order = names.argsort()
    least = names.min() + part.max()
    return names.copy()
"#;

/// What the checker reports for [`PROGRAM`], in source order.
const EXPECTED: &str = r#"error: a struct field cannot hold an array of `str` yet
 --> main.byn:3:12
  |
3 |     names: Array[str, 1]
  |            ^^^^^^^^^^^^^ holds an array of `str`
  = note: keep the array in a variable and pass it beside the struct, or hold a `list[str]`; like a frame in a struct field, this is roadmap idea I.49

error: an array of `str` has one dimension
 --> main.byn:8:22
  |
8 |     grid: Array[str, 2] = Array(["a"])
  |                      ^ not 1
  = note: write `Array[str, 1]`; for a grid of text use a `list` of them

error: list items must share one type, found `str` and `f64`
 --> main.byn:9:35
  |
9 |     wrong: Array[str, 1] = Array([1.0])
  |                                   ^^^ a different type

error: elements of an array of `str` can only be set by a plain `=`
  --> main.byn:10:5
   |
10 |     names[0] += "q"
   |     ^^^^^^^^ changed here
   = note: give each its whole text in a statement of its own, `names[0] = names[0] + "!"` or `names[mask] = "x"`

error: `names[0]` belongs to `names`, so it cannot be moved out
  --> main.byn:11:12
   |
11 |     kept = names[0]
   |            ^^^^^^^^ moved out of an element
   = note: move a copy instead: `kept = names[0].copy()`

error: `Array[str, 1]` cannot be indexed by `Array[f64, 1]`
  --> main.byn:12:12
   |
12 |     part = names[Array([1.5])]
   |            ^^^^^^^^^^^^^^^^^^^ not a choice of elements
   = note: an `Array` takes one array: a mask of `bool`s of its shape, `a[a > 0.0]`, or a rank-1 mask or `i64` positions choosing along its first axis, `a[order]`

error: an array of `str` has one dimension, so it takes one index
  --> main.byn:13:12
   |
13 |     both = names[0, 1]
   |            ^^^^^^^^^^^ more than one index
   = note: for example `names[i]`

error: `+` is not built for an array of `str` yet
  --> main.byn:14:14
   |
14 |     joined = names + other
   |              ^^^^^^^^^^^^^ an array of `str`
   = note: an array of `str` has `len`, `shape`, `size`, `ndim`, indexing, slices, masks, comparisons, `in`, `for` loops, `print`, `str` and the methods `copy`, `unique`, `nunique`, `isin`, `between`, `tolist`, `argsort`, `min`, `max` and `astype`; for any other work, go through the elements: `Array([name.upper() for name in names])`

error: `==` cannot compare `Array[str, 1]` and `Array[i64, 1]`
  --> main.byn:15:17
   |
15 |     same = names == counts
   |                 ^^^^^^^^^^ an array of `str`
   = note: an array of `str` is compared with another or with one `str`, such as `names == "alpha"`, and searched with `"alpha" in names`

error: `in` cannot compare `i64` and `Array[str, 1]`
  --> main.byn:16:14
   |
16 |     found = 5 in names
   |              ^^^^^^^^^ an array of `str`
   = note: an array of `str` is compared with another or with one `str`, such as `names == "alpha"`, and searched with `"alpha" in names`

error: the method `sum` is not built for an array of `str` yet
  --> main.byn:17:13
   |
17 |     total = names.sum()
   |             ^^^^^^^^^^^ an array of `str`
   = note: an array of `str` has `len`, `shape`, `size`, `ndim`, indexing, slices, masks, comparisons, `in`, `for` loops, `print`, `str` and the methods `copy`, `unique`, `nunique`, `isin`, `between`, `tolist`, `argsort`, `min`, `max` and `astype`; for any other work, go through the elements: `Array([name.upper() for name in names])`

error: `T` is not built for an array of `str` yet
  --> main.byn:18:14
   |
18 |     turned = names.T
   |              ^^^^^^^ an array of `str`
   = note: an array of `str` has `len`, `shape`, `size`, `ndim`, indexing, slices, masks, comparisons, `in`, `for` loops, `print`, `str` and the methods `copy`, `unique`, `nunique`, `isin`, `between`, `tolist`, `argsort`, `min`, `max` and `astype`; for any other work, go through the elements: `Array([name.upper() for name in names])`

error: `min` is not built for an array of `str` yet
  --> main.byn:19:17
   |
19 |     least = min(names)
   |                 ^^^^^ an array of `str`
   = note: an array of `str` has `len`, `shape`, `size`, `ndim`, indexing, slices, masks, comparisons, `in`, `for` loops, `print`, `str` and the methods `copy`, `unique`, `nunique`, `isin`, `between`, `tolist`, `argsort`, `min`, `max` and `astype`; for any other work, go through the elements: `Array([name.upper() for name in names])`

error: a value that holds an array of `str` cannot be shown yet
  --> main.byn:20:11
   |
20 |     print([names.copy()])
   |           ^^^^^^^^^^^^^^ holds an array of `str`
   = note: show each array on its own: `for names in groups: print(names)`

error: a value that holds an array of `str` cannot be shown yet
  --> main.byn:21:15
   |
21 |     text = f"{[names.copy()]}"
   |               ^^^^^^^^^^^^^^ holds an array of `str`
   = note: show each array on its own: `for names in groups: print(names)`

error: expected `Array[i64, 1]`, found `Array[str, 1]`
  --> main.byn:22:30
   |
22 |     numbers: Array[i64, 1] = names.copy()
   |                              ^^^^^^^^^^^^ the annotation says `Array[i64, 1]`

error: expected `Array[str, 1]`, found `Array[i64, 1]`
  --> main.byn:23:28
   |
23 |     texts: Array[str, 1] = counts.copy()
   |                            ^^^^^^^^^^^^^ the annotation says `Array[str, 1]`

error: `Array.zeros` cannot make an array of `str` yet
  --> main.byn:24:13
   |
24 |     zeros = Array.zeros(3, str)
   |             ^^^^^^^^^^^^^^^^^^^ an array of `str`
   = note: make one from a list of strings: `Array(words)`

error: `names` was moved
  --> main.byn:26:17
   |
26 |     again = len(names)
   |                 ^^^^^ read after the move
  ::: main.byn:25:13
   |
25 |     moved = names
   |             ----- `names` moved here
   = note: a value has one owner, so once it is moved `names` no longer holds it; to keep both, move a copy: `moved = names.copy()`"#;

/// A text array is built from a list of `str`, counted, indexed, looped over, copied,
/// sliced and chosen from by a mask or by positions, the new arrays kept, without a
/// diagnostic, as `fine` does, which also compares one with another and with a `str` and
/// searches it with `in`. Everything else is reported: a struct field that holds one, more
/// than one dimension, a list of another type, an element assigned or moved out, an index
/// that is an array of `f64`, two indices, a comparison with an array of numbers, a number
/// sought with `in`, operators, methods, attributes and built-ins not built yet, a list
/// of text arrays shown (one array is shown, as `fine` shows two, and sorted and reduced
/// with `argsort`, `min` and `max`),
/// showing one, an array of numbers where one of text is expected and the other way round,
/// `Array.zeros` of `str`, and a read after a move, since a text array moves as any array.
#[test]
fn text_arrays_are_typed_and_report_what_is_not_built() {
    assert_eq!(check_one(PROGRAM), EXPECTED);
}

/// `+=` on an element writes it as `=` does, so it is the same error (roadmap 1.9.892, Neon's
/// issue #1350), and for an array of text with missing values too: the checker let it through,
/// and lowering wrote the joined text into a temporary, leaked it and left the array as it was.
#[test]
fn an_element_cannot_be_changed_in_place() {
    let program = r#"def main():
    words = Array(["hello", "world"])
    words[0] += "!"
    gaps: Array[str | None, 1] = Array(["a", None])
    gaps[0] += "b"
    words[words == "world"] += "!"
    counts = Array([1, 2])
    counts[0] += 5
    print(words[0], counts[0])
"#;
    assert_eq!(
        check_one(program),
        "\
error: elements of an array of `str` can only be set by a plain `=`
 --> main.byn:3:5
  |
3 |     words[0] += \"!\"
  |     ^^^^^^^^ changed here
  = note: give each its whole text in a statement of its own, `names[0] = names[0] + \"!\"` or `names[mask] = \"x\"`

error: elements of an array of `str` can only be set by a plain `=`
 --> main.byn:5:5
  |
5 |     gaps[0] += \"b\"
  |     ^^^^^^^ changed here
  = note: give each its whole text in a statement of its own, `names[0] = names[0] + \"!\"` or `names[mask] = \"x\"`

error: elements of an array of `str` can only be set by a plain `=`
 --> main.byn:6:5
  |
6 |     words[words == \"world\"] += \"!\"
  |     ^^^^^^^^^^^^^^^^^^^^^^^ changed here
  = note: give each its whole text in a statement of its own, `names[0] = names[0] + \"!\"` or `names[mask] = \"x\"`"
    );
}

/// `astype` of text takes `float` and `int`, each of which can fail, and `to_numeric` the two
/// ways of pandas to meet a text that is no number.
#[test]
fn reading_text_as_numbers_names_what_it_takes() {
    let program = r#"
def main():
    texts = Array(["1", "25"])
    print(texts.astype(float))
    print(texts.astype(f32), texts.astype())
    print(to_numeric(texts, errors="ignore"))
"#;
    assert_eq!(
        check_one(program),
        r#"error: `texts.astype` can fail with `ValueError`, which is not handled here
 --> main.byn:3:11
  |
3 |     print(texts.astype(float))
  |           ^^^^^^^^^^^^^^^^^^^ can fail with `ValueError`
  = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, ValueError]`

error: `astype` reads text as `float` or as `int`
 --> main.byn:4:11
  |
4 |     print(texts.astype(f32), texts.astype())
  |           ^^^^^^^^^^^^^^^^^ another type
  = note: for example `texts.astype(float)`; for dates write `to_datetime(texts)`, and for a narrower number convert once more, `texts.astype(float).astype(f32)`

error: `astype` reads text as `float` or as `int`
 --> main.byn:4:30
  |
4 |     print(texts.astype(f32), texts.astype())
  |                              ^^^^^^^^^^^^^^ another type
  = note: for example `texts.astype(float)`; for dates write `to_datetime(texts)`, and for a narrower number convert once more, `texts.astype(float).astype(f32)`

error: `"ignore"` is not a `errors` that `to_numeric` takes
 --> main.byn:5:36
  |
5 |     print(to_numeric(texts, errors="ignore"))
  |                                    ^^^^^^^^ not one of the listed values
  = note: `errors` takes "raise", "coerce""#
    );
}
