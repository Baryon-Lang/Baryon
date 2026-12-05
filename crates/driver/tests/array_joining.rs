//! Checking `Array.concatenate` and `Array.stack` (roadmap 1.14.9), end to end: programs that
//! use and misuse them go through the parser, the syntax check, the resolver and the checker,
//! and the rendered diagnostics are compared in full.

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

/// `concatenate` gives the arrays' own type and `stack` a matrix of their elements, and the
/// arrays joined are only read: each is used again afterwards without a copy.
#[test]
fn joined_arrays_check_and_stay_usable() {
    let program = r"
def main() -> None:
    a = Array([1.5, 2.5])
    small: Array[i16, 1] = Array.zeros(3)
    long: Array[f64, 1] = Array.concatenate([a, a, a[::-1]])
    rows: Array[f64, 2] = Array.stack([a, a])
    kept: Array[i16, 1] = Array.concatenate([small])
    masks: Array[bool, 2] = Array.stack([a > 2.0, a < 2.0])
    print(len(long) + len(kept) + rows.shape[0] + masks.shape[1] + len(a) + len(small))
";
    assert_eq!(check_one(program), "");
}

/// The arrays are of one element type and rank 1, there is at least one, and they are written
/// out in a list: two arguments, `axis=` and a list held in a variable are not taken.
#[test]
fn what_they_do_not_join_is_an_error() {
    let program = r#"
def main() -> None:
    a = Array([1.5, 2.5])
    i = Array([1, 2])
    g = Array.zeros((2, 2))
    names = Array(["b", "a"])
    parts = [a.copy(), a.copy()]
    print(Array.concatenate([a, i]))
    print(Array.stack([a, g]))
    print(Array.concatenate([]))
    print(Array.concatenate(a, a))
    print(Array.stack([a, a], axis=1))
    print(Array.concatenate([names]))
    print(Array.concatenate(parts))
    print(Array.stack([a, 3.0]))
"#;
    assert_eq!(
        check_one(program),
        "\
error: `Array.concatenate` joins arrays of one element type: this array is `Array[i64, 1]`, the first is `Array[f64, 1]`
 --> main.byn:7:33
  |
7 |     print(Array.concatenate([a, i]))
  |                                 ^ another element type
  = note: convert one first, as in `b.astype(f64)`

error: `Array.stack` joins rank-1 arrays of numbers, found `Array[f64, 2]`
 --> main.byn:8:27
  |
8 |     print(Array.stack([a, g]))
  |                           ^ not joined

error: `Array.concatenate` needs at least one array
 --> main.byn:9:29
  |
9 |     print(Array.concatenate([]))
  |                             ^^ no arrays

error: `Array.concatenate` takes the arrays to join, written out in a list
  --> main.byn:10:11
   |
10 |     print(Array.concatenate(a, a))
   |           ^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `Array.concatenate([a, b])`; `axis=` is not built

error: `Array.stack` takes the arrays to join, written out in a list
  --> main.byn:11:11
   |
11 |     print(Array.stack([a, a], axis=1))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `Array.stack([a, b])`; `axis=` is not built

error: `Array.concatenate` joins rank-1 arrays of numbers, found `Array[str, 1]`
  --> main.byn:12:30
   |
12 |     print(Array.concatenate([names]))
   |                              ^^^^^ not joined

error: `Array.concatenate` takes the arrays to join, written out in a list
  --> main.byn:13:11
   |
13 |     print(Array.concatenate(parts))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `Array.concatenate([a, b])`; `axis=` is not built

error: `Array.stack` joins rank-1 arrays of numbers, found `f64`
  --> main.byn:14:27
   |
14 |     print(Array.stack([a, 3.0]))
   |                           ^^^ not joined"
    );
}
