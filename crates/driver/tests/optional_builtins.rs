//! Built-ins, loops, `in` and format specifications given a value that may be `None` (roadmap
//! 1.9.152): each needs a value, so the checker reports "may be `None`" as operators and
//! methods already do. Before, the program passed the checker and the build stopped with a
//! message that did not name the problem. `print`, `str` and `==` take a `None`.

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

/// One rendered error for each form that needs a value.
#[test]
fn builtins_that_need_a_value_report_an_optional() {
    let program = r#"
def main():
    xs: list[i64] | None = None
    o: i64 | None = None
    n = len(xs)
    m = min(o, 1)
    a = abs(o)
    f = float(o)
    for x in xs:
        print(x)
    for i, x in enumerate(xs):
        print(i)
    found = 1 in xs
    for k in range(o):
        print(k)
    text = f"{o:5d}"
"#;
    assert_eq!(check_one(program), EXPECTED);
}

/// The errors of [`builtins_that_need_a_value_report_an_optional`].
const EXPECTED: &str = r#"error: `xs` may be `None`
 --> main.byn:4:13
  |
4 |     n = len(xs)
  |             ^^ has type `list[i64] | None`
  = note: check it first: `if xs is not None:`

error: `o` may be `None`
 --> main.byn:5:13
  |
5 |     m = min(o, 1)
  |             ^ has type `i64 | None`
  = note: check it first: `if o is not None:`

error: `o` may be `None`
 --> main.byn:6:13
  |
6 |     a = abs(o)
  |             ^ has type `i64 | None`
  = note: check it first: `if o is not None:`

error: `o` may be `None`
 --> main.byn:7:15
  |
7 |     f = float(o)
  |               ^ has type `i64 | None`
  = note: check it first: `if o is not None:`

error: `xs` may be `None`
 --> main.byn:8:14
  |
8 |     for x in xs:
  |              ^^ has type `list[i64] | None`
  = note: check it first: `if xs is not None:`

error: `xs` may be `None`
  --> main.byn:10:27
   |
10 |     for i, x in enumerate(xs):
   |                           ^^ has type `list[i64] | None`
   = note: check it first: `if xs is not None:`

error: `xs` may be `None`
  --> main.byn:12:18
   |
12 |     found = 1 in xs
   |                  ^^ has type `list[i64] | None`
   = note: check it first: `if xs is not None:`

error: `o` may be `None`
  --> main.byn:13:20
   |
13 |     for k in range(o):
   |                    ^ has type `i64 | None`
   = note: check it first: `if o is not None:`

error: `o` may be `None`
  --> main.byn:15:15
   |
15 |     text = f"{o:5d}"
   |               ^ has type `i64 | None`
   = note: check it first: `if o is not None:`"#;

/// `print`, an f-string, `==` and a checked value take an optional. (`str` of one was here too;
/// no stage builds it, and it is now an error at the check, roadmap 1.9.1420.)
#[test]
fn builtins_that_show_none_check_clean() {
    let program = r#"
def main():
    o: i64 | None = None
    print(o)
    shown = f"{o}"
    same = o == 1
    if o is not None:
        print(len(f"{o}"), abs(o), f"{o:5d}")
"#;
    assert_eq!(check_one(program), "");
}
