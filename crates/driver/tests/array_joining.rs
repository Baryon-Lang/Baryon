//! Checking `Array.concatenate` and `Array.stack` (roadmap 1.14.9 and 1.14.15), end to end:
//! programs that use and misuse them go through the parser, the syntax check, the resolver and
//! the checker, and the rendered diagnostics are compared in full.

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

/// `concatenate` gives the arrays' own type and `stack` an array of a rank more, along the axis
/// given or the first, and the arrays joined are only read: each is used again afterwards
/// without a copy.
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
    columns: Array[f64, 2] = Array.stack([a, a], axis=1)
    wide: Array[f64, 2] = Array.concatenate([rows, rows], axis=-1)
    deep: Array[f64, 3] = Array.stack([rows, rows], 2)
    print(len(long) + len(kept) + rows.shape[0] + masks.shape[1] + len(a) + len(small))
    print(columns.shape, wide.shape, deep.shape, rows.shape)
";
    assert_eq!(check_one(program), "");
}

/// A list of arrays held in a variable, made by a call or by a comprehension is joined as one
/// written out is, and is only read: its arrays are there afterwards (roadmap 1.14.79).
#[test]
fn the_arrays_of_a_held_list_are_joined() {
    let program = r"
def pieces() -> list[Array[i16, 2]]:
    return [Array.zeros((2, 3), i16)]


def main() -> None:
    parts = [Array([1.5, 2.5]), Array([3.5, 4.5])]
    long: Array[f64, 1] = Array.concatenate(parts)
    rows: Array[f64, 2] = Array(parts)
    columns: Array[f64, 2] = Array.stack(parts, axis=-1)
    above: Array[f64, 2] = Array.vstack(parts)
    beside: Array[f64, 1] = Array.hstack(parts)
    wide: Array[i16, 2] = Array.concatenate(pieces(), 1)
    deep: Array[i16, 3] = Array(pieces())
    squares: Array[f64, 2] = Array.column_stack([part * part for part in parts])
    print(long, rows, columns, above, beside, wide, deep, squares, parts[0])
";
    assert_eq!(check_one(program), "");
    let report = check_one(
        "def main():\n    parts = [Array([1.5])]\n    print(Array.stack(parts, axis=2))\n",
    );
    assert!(
        report.contains("axis 2 is out of range for `Array.stack`"),
        "{report}"
    );
}

/// The arrays are of one element type and one rank, there is at least one, they are in one
/// list, and the axis is a constant within the result's rank: two lists, a list of numbers, and
/// an axis out of range or held in a variable are not taken.
#[test]
fn what_they_do_not_join_is_an_error() {
    let program = r#"
def main() -> None:
    a = Array([1.5, 2.5])
    i = Array([1, 2])
    g = Array.zeros((2, 2))
    names = Array(["b", "a"])
    parts = [1.5, 2.5]
    print(Array.concatenate([a, i]))
    print(Array.stack([a, g]))
    print(Array.concatenate([]))
    print(Array.concatenate(a, a))
    print(Array.stack([a, a], axis=2))
    print(Array.concatenate([g, g], axis=-3))
    n = 1
    print(Array.concatenate([g, g], axis=n))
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

error: `Array.stack` joins arrays of one rank: this array has rank 2, the first has rank 1
 --> main.byn:8:27
  |
8 |     print(Array.stack([a, g]))
  |                           ^ another rank
  = note: `NumPy` raises `ValueError` there too; `Array.stack` adds an axis, and `m[0, :]` takes a row of a matrix; `column_stack` joins columns and matrices, and `vstack` rows and matrices

error: `Array.concatenate` needs at least one array
 --> main.byn:9:29
  |
9 |     print(Array.concatenate([]))
  |                             ^^ no arrays

error: `Array.concatenate` takes the arrays to join, in one list or tuple
  --> main.byn:10:11
   |
10 |     print(Array.concatenate(a, a))
   |           ^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `Array.concatenate([a, b])` or `Array.concatenate([a, b], axis=1)`

error: axis 2 is out of range for `Array.stack` of arrays of rank 1, whose result has 2 axes
  --> main.byn:11:36
   |
11 |     print(Array.stack([a, a], axis=2))
   |                                    ^ no such axis
   = note: an array of rank 2 has axes 0 to 1, or -2 to -1 counted from the last

error: axis -3 is out of range for arrays of rank 2
  --> main.byn:12:42
   |
12 |     print(Array.concatenate([g, g], axis=-3))
   |                                          ^^ no such axis
   = note: an array of rank 2 has axes 0 to 1, or -2 to -1 counted from the last

error: `n` is not a constant
  --> main.byn:14:42
   |
14 |     print(Array.concatenate([g, g], axis=n))
   |                                          ^ used in a constant expression

error: `Array.concatenate` joins arrays of numbers or `bool`s, found `Array[str, 1]`
  --> main.byn:15:30
   |
15 |     print(Array.concatenate([names]))
   |                              ^^^^^ not joined

error: `Array.concatenate` takes a list of arrays to join, found `list[f64]`
  --> main.byn:16:11
   |
16 |     print(Array.concatenate(parts))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `Array.concatenate([a, b])` or `Array.concatenate([a, b], axis=1)`

error: `Array.stack` joins arrays of numbers or `bool`s, found `f64`
  --> main.byn:17:27
   |
17 |     print(Array.stack([a, 3.0]))
   |                           ^^^ not joined"
    );
}

/// `Array.block` of anything but rows of arrays says what is wrong with it, and no array given is
/// reported as moved (roadmap 1.14.83).
#[test]
fn refused_blocks_say_why() {
    let program = r"
def main() -> None:
    a = Array.ones((2, 2))
    n = Array([[1, 2]])
    k = Array.ones((2, 2, 2))
    print(Array.block([[a, a], a]))
    print(Array.block([[a, a], [n]]))
    print(Array.block([k]))
    print(Array.block([[a], []]))
    print(Array.block((a, a)))
";
    assert_eq!(
        check_one(program),
        "\
error: `Array.block` takes rows that are all lists of arrays
 --> main.byn:5:32
  |
5 |     print(Array.block([[a, a], a]))
  |                                ^ not a list
  = note: for example `Array.block([[a, b], [c, d]])`

error: `Array.block` joins arrays of one element type: this array is `Array[i64, 2]`, the first is `Array[f64, 2]`
 --> main.byn:6:32
  |
6 |     print(Array.block([[a, a], [n]]))
  |                                ^^^ another element type
  = note: convert one first, as in `b.astype(f64)`

error: `Array.block` joins arrays of one or two dimensions, found `Array[f64, 3]`
 --> main.byn:7:23
  |
7 |     print(Array.block([k]))
  |                       ^^^ more than two dimensions
  = note: join along the axis you mean: `Array.concatenate([a, b], axis=2)`

error: `Array.block` needs at least one array in each row
 --> main.byn:8:29
  |
8 |     print(Array.block([[a], []]))
  |                             ^^ no arrays

error: `Array.block` takes rows of arrays, written out in one list
 --> main.byn:9:11
  |
9 |     print(Array.block((a, a)))
  |           ^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.block([[a, b], [c, d]])`"
    );
}
