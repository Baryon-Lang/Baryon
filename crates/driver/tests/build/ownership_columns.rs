//! The ownership sweep's part for the columns of a frame (roadmap 1.18.2, issue #4089): each kind
//! of column, taken by its name and copied, in every place where a copy that isn't one shows.
//!
//! `df[mask]` is a new frame, which a copy may move, while `df["name"]` is the column itself. A
//! copy of it that moved shared the frame's memory, in the columns that are stored as more than one
//! array: changing the copy changed the frame, and dropping it freed the frame's memory. The sweep
//! of `ownership.rs` can't hold such arrays, since its structs have a field of each kind, and a
//! struct can't keep an array of text yet.

use super::time_columns::run;
use std::io;

/// A kind of column: its name, its type, two columns of two values, and a statement that changes
/// the copy `v`, where one can be changed.
struct Column {
    /// The name of the function that holds its sites.
    name: &'static str,
    /// The type of the column.
    annotation: &'static str,
    /// The column that is copied. Text is joined from a number, since a literal is never freed
    /// (decision 0022).
    new: &'static str,
    /// The column that replaces it.
    other: &'static str,
    /// What changes the copy.
    change: &'static str,
    /// What the sites print.
    printed: &'static str,
}

/// Every way a column is stored: one array, the two of text, values with the bitmap of those that
/// are there, both together, and the whole numbers behind dates and times.
const COLUMNS: &[Column] = &[
    Column {
        name: "numbers",
        annotation: "Array[f64, 1]",
        new: "Array([1.5, 2.5])",
        other: "Array([3.5, 4.5])",
        change: "v[0] = 9.5",
        printed: r"[9.5 2.5]
[9.5 2.5]
2 2
[1.5 2.5]
[2.5] [1.5 2.5]
[1.5 2.5] [3.5 4.5] [3.5 4.5]
",
    },
    Column {
        name: "text",
        annotation: "Array[str, 1]",
        new: r#"Array([f"a{1}", f"longer {1}"])"#,
        other: r#"Array([f"b{1}", "c"])"#,
        change: r#"v[0] = "another text""#,
        printed: r"['another text' 'longer 1']
['another text' 'longer 1']
2 2
['a1' 'longer 1']
['longer 1'] ['a1' 'longer 1']
['a1' 'longer 1'] ['b1' 'c'] ['b1' 'c']
",
    },
    Column {
        name: "numbers_or_none",
        annotation: "Array[int | None, 1]",
        new: "Array([1, None])",
        other: "Array([None, 4])",
        change: "v[0] = 9",
        printed: r"[9 None]
[9 None]
2 2
[1 None]
[None] [1 None]
[1 None] [None 4] [None 4]
",
    },
    Column {
        name: "text_or_none",
        annotation: "Array[str | None, 1]",
        new: r#"Array([f"a{1}", None])"#,
        other: r#"Array([None, f"b{1}"])"#,
        change: r#"v[0] = "another text""#,
        printed: r"['another text' None]
['another text' None]
2 2
['a1' None]
[None] ['a1' None]
['a1' None] [None 'b1'] [None 'b1']
",
    },
    Column {
        name: "dates",
        annotation: "Array[datetime, 1]",
        new: "Array([datetime(2024, 1, 1), datetime(2024, 1, 2)])",
        other: "Array([datetime(2025, 1, 1), datetime(2025, 1, 2)])",
        change: "v[0] = datetime(2026, 1, 1)",
        printed: r"['2026-01-01' '2024-01-02']
['2026-01-01' '2024-01-02']
2 2
['2024-01-01' '2024-01-02']
['2024-01-02'] ['2024-01-01' '2024-01-02']
['2024-01-01' '2024-01-02'] ['2025-01-01' '2025-01-02'] ['2025-01-01' '2025-01-02']
",
    },
    Column {
        name: "times",
        annotation: "Time[Array[f64, 1]]",
        new: r#"Time(["2024-01-01", "2024-01-02"])"#,
        other: r#"Time(["2025-01-01", "2025-01-02"])"#,
        change: "assert len(v) == 2",
        printed: r"['2024-01-01 00:00:00.000' '2024-01-02 00:00:00.000']
['2024-01-01 00:00:00.000' '2024-01-02 00:00:00.000']
2 2
['2024-01-01 00:00:00.000' '2024-01-02 00:00:00.000']
['2024-01-02 00:00:00.000'] ['2024-01-01 00:00:00.000' '2024-01-02 00:00:00.000']
['2024-01-01 00:00:00.000' '2024-01-02 00:00:00.000'] ['2025-01-01 00:00:00.000' '2025-01-02 00:00:00.000'] ['2025-01-01 00:00:00.000' '2025-01-02 00:00:00.000']
",
    },
];

/// The sites of one kind: the copy changed in a loop, given to a function that keeps it twice, two
/// in one list, one made from a copy, and copies out of new frames, which leave the frame as it
/// was; then the column replaced, which leaves the copy as it was.
const SITES: &str = r#"

def size_of_NAME(v: Owned[TYPE]) -> int:
    return len(v)


def NAME() -> Raises[None, ValueError]:
    df = DataFrame({"a name": NEW, "other": OTHER})
    for k in range(2):
        v = df["a name"].copy()
        CHANGE
        print(v)
    print(size_of_NAME(df["a name"].copy()), size_of_NAME(df["a name"].copy()))
    kept = [df["a name"].copy(), df["a name"].copy().copy()]
    print(kept[1])
    print(df[1:]["a name"].copy(), df[["a name"]]["a name"].copy())
    w = df["a name"].copy()
    df["a name"] = df["other"].copy()
    print(w, df["a name"], df["other"])
"#;

/// Under Valgrind each copy is one: no kind of column shares its memory with the frame.
#[test]
fn a_copy_of_a_column_by_name_shares_nothing() -> io::Result<()> {
    let mut program =
        "from astrobaryon.time import Time\nfrom datetime import datetime\n".to_owned();
    let mut main = "\n\ndef main() -> Raises[None, ValueError]:\n".to_owned();
    let mut expected = String::new();
    for column in COLUMNS {
        let sites = SITES
            .replace("NAME", column.name)
            .replace("TYPE", column.annotation)
            .replace("NEW", column.new)
            .replace("OTHER", column.other)
            .replace("CHANGE", column.change);
        program.push_str(&sites);
        main.extend(["    ", column.name, "()\n"]);
        expected.push_str(column.printed);
    }
    let (printed, _) = run("ownership-columns", &(program + &main), &[], &[])?;
    assert_eq!(printed, expected);
    Ok(())
}

/// Columns of frames that stand in a list, a dict, a generic struct and a tuple, where a copy that
/// shared the column freed it twice even when nothing was changed.
const HELD: &str = r#"
class Row(Struct):
    text: str
    text_or_none: str | None
    whole_or_none: int | None
    number_or_none: f64 | None
    flag_or_none: bool | None


class Holder[T](Struct):
    value: T


def make(n: int) -> DataFrame[Row]:
    made: DataFrame[Row] = DataFrame({
        "text": Array([f"n{n}", f"long {n}"]),
        "text_or_none": Array([f"t{n}", None]),
        "whole_or_none": Array([n, None]),
        "number_or_none": Array([f64(n) + 0.5, None]),
        "flag_or_none": Array([n > 1, None]),
    })
    return made


def main() -> Raises[None, KeyError]:
    xs = [make(1)]
    ds = {"a": make(2)}
    h = Holder(make(3))
    nest = ([make(4)], make(5))
    for k in range(2):
        print(xs[0]["text"].copy(), ds["a"]["text"].copy(), h.value["text"].copy())
        print(xs[0]["text_or_none"].copy(), ds["a"]["text_or_none"].copy())
        print(h.value["text_or_none"].copy(), nest[0][0]["text_or_none"].copy())
        print(xs[0]["whole_or_none"].copy(), ds["a"]["whole_or_none"].copy())
        print(h.value["whole_or_none"].copy(), nest[1]["whole_or_none"].copy())
        print(xs[0]["number_or_none"].copy(), ds["a"]["number_or_none"].copy())
        print(h.value["number_or_none"].copy(), h.value["flag_or_none"].copy())
        print(xs[0]["flag_or_none"].copy(), ds["a"]["flag_or_none"].copy())
        u = xs[0]["text"].copy() if k == 0 else ds["a"]["text"].copy()
        u[0] = f"new {k}"
        v = ds["a"]["whole_or_none"].copy()
        v[0] = None
        w = h.value["text_or_none"].copy()
        w[1] = "there"
        print(u, v, w)
    print(xs[0], ds["a"], h.value, nest[0][0], nest[1], sep="\n")
"#;

/// What the program prints: the same in both passes but for what it changes in the copies, and
/// every frame as it was made.
const HELD_PRINTED: &str = r"['n1' 'long 1'] ['n2' 'long 2'] ['n3' 'long 3']
['t1' None] ['t2' None]
['t3' None] ['t4' None]
[1 None] [2 None]
[3 None] [5 None]
[1.5 None] [2.5 None]
[3.5 None] [True None]
[False None] [True None]
['new 0' 'long 1'] [None None] ['t3' 'there']
['n1' 'long 1'] ['n2' 'long 2'] ['n3' 'long 3']
['t1' None] ['t2' None]
['t3' None] ['t4' None]
[1 None] [2 None]
[3 None] [5 None]
[1.5 None] [2.5 None]
[3.5 None] [True None]
[False None] [True None]
['new 1' 'long 2'] [None None] ['t3' 'there']
     text text_or_none  whole_or_none  number_or_none  flag_or_none
0      n1           t1              1             1.5         False
1  long 1         <NA>           <NA>            <NA>          <NA>
     text text_or_none  whole_or_none  number_or_none  flag_or_none
0      n2           t2              2             2.5          True
1  long 2         <NA>           <NA>            <NA>          <NA>
     text text_or_none  whole_or_none  number_or_none  flag_or_none
0      n3           t3              3             3.5          True
1  long 3         <NA>           <NA>            <NA>          <NA>
     text text_or_none  whole_or_none  number_or_none  flag_or_none
0      n4           t4              4             4.5          True
1  long 4         <NA>           <NA>            <NA>          <NA>
     text text_or_none  whole_or_none  number_or_none  flag_or_none
0      n5           t5              5             5.5          True
1  long 5         <NA>           <NA>            <NA>          <NA>
";

/// The same under Valgrind for the columns of frames that another value holds.
#[test]
fn a_copy_of_a_column_of_a_held_frame_shares_nothing() -> io::Result<()> {
    let (printed, _) = run("ownership-held-columns", HELD, &[], &[])?;
    assert_eq!(printed, HELD_PRINTED);
    Ok(())
}
