//! What the compiler says about work on whole columns of text, `names.str.contains("a")` and the
//! rest, and about `replace` (roadmap 3.13.39). Each test checks a small program and compares the
//! full rendered text of every diagnostic.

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

/// pandas reads the text `contains` and `count` look for as a pattern, so one that could mean
/// something else needs `regex=False`, and a pattern itself is not built.
#[test]
fn a_text_is_not_a_pattern() {
    let program = r#"
def main() -> None:
    a = Array(["Braund, Mr. Owen", "Cumings, Mrs. John"])
    p = "m"
    print(a.str.contains("Mr."))
    print(a.str.contains(p))
    print(a.str.contains("M", case=False))
    print(a.str.contains("M", regex=True))
"#;
    assert_eq!(
        check_one(program),
        r#"error: pandas reads this text as a pattern, and Baryon as it is written
 --> main.byn:4:26
  |
4 |     print(a.str.contains("Mr."))
  |                          ^^^^^ may mean something else
  = note: write `regex=False` after it, which means the same in both

error: pandas reads this text as a pattern, and Baryon as it is written
 --> main.byn:5:26
  |
5 |     print(a.str.contains(p))
  |                          ^ may mean something else
  = note: write `regex=False` after it, which means the same in both

error: `contains` has no parameter `case`
 --> main.byn:6:31
  |
6 |     print(a.str.contains("M", case=False))
  |                               ^^^^ unknown parameter

error: a pattern over an array of text is not built yet
 --> main.byn:7:31
  |
7 |     print(a.str.contains("M", regex=True))
  |                               ^^^^^ only `regex=False`
  = note: search each element with the module `re`: `Array([re.search(pattern, name) is not None for name in names])`"#
    );
}

/// What `names.str` does not have says what to write, and each argument has the type of its
/// method's; `replace` takes the elements' type.
#[test]
fn text_methods_are_checked() {
    let program = r#"
def main() -> None:
    a = Array(["Braund, Mr. Owen", "Cumings, Mrs. John"])
    print(a.str.split(","))
    print(a.str.extract("(a)"))
    print(a.str.replace("a"))
    print(a.str.len(3))
    print(a.str.get("x"))
    print(a.replace(1, 2))
    print(a.replace({"a": 1}))
    print(Array([1, 2]).replace({1: 2}))
    print(Array([1, 2]).str.lower())
    print(a.str.split(",", expand=True).str.get(0))
    print(a.str.len().describe())
"#;
    assert_eq!(
        check_one(program),
        r#"error: `split` of an array of text gives a list for each element, which no array holds
 --> main.byn:3:11
  |
3 |     print(a.str.split(","))
  |           ^^^^^^^^^^^^^^^^ lists of `str`
  = note: take one piece of each, `names.str.split(",").str.get(0)`, or keep the lists in a list, `[name.split(",") for name in names]`

error: `str.extract` of an array of text is not built yet
 --> main.byn:4:11
  |
4 |     print(a.str.extract("(a)"))
  |           ^^^^^^^^^^^^^^^^^^^^ not built yet
  = note: there are `lower`, `upper`, `title`, `capitalize`, `strip`, `lstrip`, `rstrip`, `replace`, `contains`, `startswith`, `endswith`, `len`, `count`, `find`, `get` and `split(...).str.get(i)`; for any other work, go through the elements: `Array([name[:3] for name in names])`

error: `replace` is missing the argument `repl`
 --> main.byn:5:11
  |
5 |     print(a.str.replace("a"))
  |           ^^^^^^^^^^^^^^^^^^ missing arguments

error: `len` takes 0 arguments, found 1
 --> main.byn:6:11
  |
6 |     print(a.str.len(3))
  |           ^^^^^^^^^^^^ too many arguments

error: `i` has type `i64`, found `str`
 --> main.byn:7:21
  |
7 |     print(a.str.get("x"))
  |                     ^^^ type `str`

error: expected `str`, found `i64`
 --> main.byn:8:21
  |
8 |     print(a.replace(1, 2))
  |                     ^ `replace` takes the elements' type, `str`

error: expected `str`, found `i64`
 --> main.byn:8:24
  |
8 |     print(a.replace(1, 2))
  |                        ^ `replace` takes the elements' type, `str`

error: dict values must share one type, found `str` and `i64`
 --> main.byn:9:27
  |
9 |     print(a.replace({"a": 1}))
  |                           ^ a different type
  = note: a dict maps every key to one type; for facts about one thing, write a class with a field for each: `class Star(Struct):`

error: `replace` takes a value and what to put in its place
  --> main.byn:10:11
   |
10 |     print(Array([1, 2]).replace({1: 2}))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `df["a"].replace(-999, 0)`; for several values, call it once for each

error: `Array[i64, 1]` has no attribute `str`
  --> main.byn:11:11
   |
11 |     print(Array([1, 2]).str.lower())
   |           ^^^^^^^^^^^^^^^^^ not defined
   = note: an array has `shape`, `size`, `ndim` and, at rank 2, `T`

error: `split` of an array of text takes the text to split at, or nothing
  --> main.byn:12:11
   |
12 |     print(a.str.split(",", expand=True).str.get(0))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `names.str.split(",").str.get(0)`

error: `Array[i64, 1]` has no method `describe` taking these arguments
  --> main.byn:13:11
   |
13 |     print(a.str.len().describe())
   |           ^^^^^^^^^^^^^^^^^^^^^^ not defined
   = note: describe the frame: `df.describe()`"#
    );
}

/// pandas reads a separator of two or more characters as a pattern, so one that could mean
/// something else needs `regex=False`.
#[test]
fn a_long_separator_is_a_pattern_in_pandas() {
    let program = r#"
def main() -> None:
    a = Array(["x. y. z", "a||b||c"])
    bar = "|"
    print(a.str.split(". ").str.get(0))
    print(a.str.split(pat="||").str.get(1))
    print(a.str.split(bar).str.get(1))
    print(a.str.split("b+", regex=True).str.get(1))
"#;
    assert_eq!(
        check_one(program),
        r#"error: pandas reads this text as a pattern, and Baryon as it is written
 --> main.byn:4:23
  |
4 |     print(a.str.split(". ").str.get(0))
  |                       ^^^^ may mean something else
  = note: write `regex=False` after it, which means the same in both

error: pandas reads this text as a pattern, and Baryon as it is written
 --> main.byn:5:27
  |
5 |     print(a.str.split(pat="||").str.get(1))
  |                           ^^^^ may mean something else
  = note: write `regex=False` after it, which means the same in both

error: pandas reads this text as a pattern, and Baryon as it is written
 --> main.byn:6:23
  |
6 |     print(a.str.split(bar).str.get(1))
  |                       ^^^ may mean something else
  = note: write `regex=False` after it, which means the same in both

error: a pattern over an array of text is not built yet
 --> main.byn:7:29
  |
7 |     print(a.str.split("b+", regex=True).str.get(1))
  |                             ^^^^^ only `regex=False`
  = note: search each element with the module `re`: `Array([re.search(pattern, name) is not None for name in names])`"#
    );
}
