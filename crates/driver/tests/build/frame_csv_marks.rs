//! `comment=`, `thousands=` and `decimal=` of `DataFrame.read_csv` (roadmap 1.14.42), built and
//! run: a file with comments, `1.234,5` for a number and `;` between its cells is read as
//! `pandas.read_csv` reads it with the same keywords.
//!
//! What the test expects was checked against pandas 3.1.2 on the same bytes. The one row pandas
//! reads otherwise is the comment with spaces before it, which is skipped here.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Reads files with the three keywords and prints the tables: comments before the header, after
/// cells, between rows, after a closing quote and inside one; separators in columns of numbers and
/// of text; one column read twice, as text and as a number; and numbers with a mark in the wrong
/// place, each refused.
const PROGRAM: &str = r##"class Row(Struct):
    a: f64
    b: i64 | None
    c: str
    d: f32 | None
    e: i16


class Pair(Struct):
    a: str
    b: i64


class Twice(Struct):
    text: str
    number: f64


def put(text: str) -> Raises[None, OSError]:
    with open("in.csv", "w") as out:
        out.write(text)


def refused(text: str) -> Raises[None, OSError]:
    put(text)
    try:
        rows: DataFrame[Row] = DataFrame.read_csv("in.csv", sep=";", thousands=".", decimal=",")
        print(rows)
    except ValueError as error:
        print(error)


def main() -> Raises[None, OSError | ValueError]:
    put("# made by hand\na;b;c;d;e#header\n1.234,5;1.234;1.234,5;-0,5;1.000#note\n#all\n\n"
        + "  # indented\n-1.000.000,25e2;;\"x#y\";;-3\ninf;7;\"q\"#z;1e3;+4\n")
    rows: DataFrame[Row] = DataFrame.read_csv(
        "in.csv", sep=";", comment="#", thousands=".", decimal=","
    )
    print(rows)
    print(rows.a[0], rows.a[1], rows.e[0])
    put("a,b\n\"1,234\",\"1,234\"\n\"-5\",\" 1,2,3 \"\n")
    pairs: DataFrame[Pair] = DataFrame.read_csv("in.csv", thousands=",")
    print(pairs)
    put("n\n\"1,5\"\n2\n")
    twice: DataFrame[Twice] = DataFrame.read_csv(
        "in.csv", decimal=",", columns={"text": "n", "number": "n"}
    )
    print(twice)
    put("junk # \"x\n#k\na,b\nx,2#\"y\n\"p\nq\"\"#\",3 # c\nw,4#")
    lines: DataFrame[Pair] = DataFrame.read_csv("in.csv", comment="#", skiprows=1, nrows=3)
    print(lines.b, [text.copy() for text in lines.a])
    for cell in ["1.5", "1,2.5", ".5", "5.", "1..2", "1,2,3", "abc", "1,5x", "1e2.000", ""]:
        refused("a;b;c;d;e\n1;1;x;1;1\n" + cell + ";1;x;1;1\n")
    refused("a;b;c;d;e\n1;1;x;1;40.000\n")
    refused("a;b;c;d;e\n1;1,5;x;1;4\n")
    put("a,b\n#k\n\"1,2\n")
    try:
        open_quote: DataFrame[Pair] = DataFrame.read_csv("in.csv", comment="#")
        print(open_quote)
    except ValueError as error:
        print(error)
"##;

/// What `PROGRAM` prints.
const PRINTED: &str = r##"             a     b        c       d     e
0       1234.5  1234  1.234,5    -0.5  1000
1 -100000025.0  <NA>      x#y    <NA>    -3
2          inf     7      q#z  1000.0     4
1234.5 -100000025.0 1000
       a     b
0  1,234  1234
1     -5   123
  text  number
0  1,5     1.5
1    2     2.0
[2 3 4] ['x', 'p\nq"#', 'w']
      a  b  c    d  e
0   1.0  1  x  1.0  1
1  15.0  1  x  1.0  1
column 'a', row 2: could not read '1,2.5' as f64
column 'a', row 2: could not read '.5' as f64
column 'a', row 2: could not read '5.' as f64
column 'a', row 2: could not read '1..2' as f64
column 'a', row 2: could not read '1,2,3' as f64
column 'a', row 2: could not read 'abc' as f64
column 'a', row 2: could not read '1,5x' as f64
column 'a', row 2: could not read '1e2.000' as f64
     a  b  c    d  e
0  1.0  1  x  1.0  1
1  NaN  1  x  1.0  1
column 'e', row 1: could not read '40000' as i16
column 'b', row 1: could not read '1.5' as i64
in.csv: EOF inside string starting at row 2
"##;

/// Numbers lose their separators and get their point, text keeps both, a comment ends its line
/// unless it is in quotes, and a number with a mark where none belongs raises `ValueError` with
/// the cell as the file has it.
#[test]
fn comments_and_the_marks_of_numbers_are_read() {
    let directory = package("frame_csv_marks", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED);
}
