//! `DataFrame.read_csv` of files large enough to be read on every core (roadmap 3.14.4.5),
//! built and run: they give the rows that reading them in order gives, and the same error,
//! naming the same row, wherever the file is cut.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Prints, for each file named on the command line, its number of rows, sums over its columns
/// that depend on every cell, and which rows hold the shortest text, or the error.
const PROGRAM: &str = "\
import sys


class Row(Struct):
    number: i64
    half: f64
    name: str
    gap: f64 | None


def show(path: str) -> Raises[None, OSError | ValueError]:
    rows: DataFrame[Row] = DataFrame.read_csv(path)
    order = 0
    for i in range(len(rows)):
        if rows.number[i] == i:
            order += 1
    print(len(rows), order, rows.half.sum(), sum([len(name) for name in rows.name]), end=\" \")
    print(rows.gap.count(), rows.gap.sum())


def main() -> Raises[None, OSError]:
    for path in sys.argv[1:]:
        try:
            show(path)
        except ValueError as error:
            print(error.message)
";

/// How many rows each file has: a little over 300 KB, so four parts or more.
const ROWS: usize = 10_000;

/// A file of [`ROWS`] rows whose `name` cell in row `i` is `name(i)`, with a row `(i, line)` of
/// `replaced` in place of the one that would stand there. Every tenth `gap` is empty.
fn file(name: impl Fn(usize) -> String, replaced: &[(usize, &str)]) -> String {
    let line = |row: usize| {
        if let Some((_, line)) = replaced.iter().find(|(at, _)| *at == row) {
            return (*line).to_owned();
        }
        let half = if row.is_multiple_of(2) { "0" } else { "5" };
        let gap = if row.is_multiple_of(10) { "" } else { "2.0" };
        format!("{row},{}.{half},{},{gap}", row / 2, name(row))
    };
    let lines: Vec<String> = (0..ROWS).map(line).collect();
    format!("number,half,name,gap\n{}\n", lines.join("\n"))
}

/// A quoted field may hold a line end, a whole blank line or what looks like a row, and a cut
/// that falls in one is moved or noticed; a doubled quote, an inch mark and blank lines
/// between rows read as they do in a small file; an error names its row, and the first of two
/// errors is the one raised, even when a part after it is read before it.
#[test]
fn a_large_file_reads_as_one_read_in_order() {
    let plain = |_: usize| "twelve bytes".to_owned();
    let lines = |_: usize| "\"twelve\nbytes\"".to_owned();
    let like_rows = |_: usize| "\"a\n\n7,7.0,b,7.0\n\"".to_owned();
    let doubled = |row: usize| {
        if row == 9_000 {
            "\"a \"\"b\"\"\""
        } else {
            "abcde"
        }
        .to_owned()
    };
    let inches = |row: usize| {
        if row.is_multiple_of(3) {
            "24\" wide"
        } else {
            "24 wide"
        }
        .to_owned()
    };
    let accents = |_: usize| "\u{e9}t\u{e9}".to_owned();
    let blank = file(plain, &[]).replace("0\n", "0\n \t\n\n");
    let returns = file(lines, &[]).replace('\n', "\r\n");
    let files = [
        ("main.byn", PROGRAM),
        ("plain.csv", &file(plain, &[])),
        ("lines.csv", &file(lines, &[])),
        ("like_rows.csv", &file(like_rows, &[])),
        ("doubled.csv", &file(doubled, &[])),
        ("inches.csv", &file(inches, &[])),
        ("accents.csv", &file(accents, &[])),
        ("blank.csv", &blank),
        ("returns.csv", &returns),
        (
            "cell.csv",
            &file(plain, &[(7_000, "7000,x,a,1"), (9_000, "9000,y,a,1")]),
        ),
        ("empty.csv", &file(plain, &[(7_000, ",1.0,a,1")])),
        (
            "fields.csv",
            &file(plain, &[(3_000, "1,2,3,4,5"), (9_000, "1,2,3,4,5,6")]),
        ),
        ("unclosed.csv", &file(plain, &[(8_000, "8000,1.0,\"a,1")])),
    ];
    let directory = package("csv_parts", &files).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .args(files[1..].iter().map(|(name, _)| name))
        .current_dir(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    // The halves are 0.0, 0.5, 1.0 and so on, which add up to 10,000 * 9,999 / 4.
    let rows = "10000 10000 24997500.0";
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        format!(
            "{rows} 120000 9000 18000.0\n\
             {rows} 120000 9000 18000.0\n\
             {rows} 150000 9000 18000.0\n\
             {rows} 50000 9000 18000.0\n\
             {rows} 73334 9000 18000.0\n\
             {rows} 30000 9000 18000.0\n\
             {rows} 120000 9000 18000.0\n\
             {rows} 130000 9000 18000.0\n\
             column 'half', row 7001: could not read 'x' as f64\n\
             column 'number', row 7001: the cell is empty, and the column's type has no None\n\
             fields.csv: expected 4 fields in row 3001, saw 5\n\
             unclosed.csv: EOF inside string starting at row 8001\n"
        )
    );
}
