//! `df.to_csv` of frames whose rows are written in several parts and groups (roadmap 3.14.12),
//! built and run: the file holds every row, in order, wherever the rows are cut, with the cells
//! of each kind of column.

use super::{baryon_build, package, stderr};
use std::fmt::Write as _;
use std::process::Command;

/// Writes a frame of each number of rows named on the command line to `N.csv`, with a column of
/// each kind of cell and its `None`s at rows of their own, and one that is empty to `N_only.csv`.
const PROGRAM: &str = "\
import sys
from math import nan


def gaps[T: Copy](values: list[T], every: int) -> list[T | None]:
    found: list[T | None] = []
    for row in range(len(values)):
        if row % every == 0:
            found.append(None)
        else:
            found.append(values[row])
    return found


def main() -> Raises[None, OSError | ValueError]:
    for text in sys.argv[1:]:
        rows = int(text)
        words = [\"a,b\" if row % 5 == 0 else f\"w{row}\" for row in range(rows)]
        floats = [nan if row % 11 == 0 else row / 4 for row in range(rows)]
        singles = [f32(row) / 2 for row in range(rows)]
        notes: list[str | None] = []
        for row in range(rows):
            if row % 7 == 0:
                notes.append(None)
            else:
                notes.append(words[row].copy())
        frame = DataFrame({
            \"number\": Array.arange(rows),
            \"count\": gaps([row for row in range(rows)], 3),
            \"half\": floats,
            \"other\": gaps(floats, 9),
            \"single\": singles,
            \"narrow\": gaps(singles, 13),
            \"word\": words,
            \"note\": notes,
        })
        frame.to_csv(f\"{rows}.csv\")
        only = DataFrame({\"only\": [\"\" for _ in range(rows)]})
        only.to_csv(f\"{rows}_only.csv\")
";

/// The cell of the float `value`, as Python writes one with quarters.
fn float(value: f64) -> String {
    format!("{value:?}")
}

/// The file the program writes for `rows` rows.
fn expected(rows: u32) -> String {
    let mut text = "number,count,half,other,single,narrow,word,note\n".to_owned();
    for row in 0..rows {
        let gap = |every: u32, cell: &str| {
            if row.is_multiple_of(every) {
                String::new()
            } else {
                cell.to_owned()
            }
        };
        let word = if row.is_multiple_of(5) {
            "\"a,b\"".to_owned()
        } else {
            format!("w{row}")
        };
        let half = gap(11, &float(f64::from(row) / 4.0));
        let single = float(f64::from(row) / 2.0);
        writeln!(
            text,
            "{row},{},{half},{},{single},{},{word},{}",
            gap(3, &row.to_string()),
            gap(9, &half),
            gap(13, &single),
            gap(7, &word),
        )
        .unwrap();
    }
    text
}

/// A part holds 4,096 rows and a group 65,536, so the frames have a row less, as many, and a row
/// more than each, besides no rows and one.
#[test]
fn every_row_is_written_wherever_the_rows_are_cut() {
    let sizes = [0, 1, 4095, 4096, 4097, 65_535, 65_536, 65_537, 140_000];
    let directory = package("csv_groups", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let package = directory.join("package");
    let ran = Command::new(&executable)
        .args(sizes.map(|rows: u32| rows.to_string()))
        .current_dir(&package)
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    let written = |name: String| std::fs::read_to_string(package.join(name)).unwrap();
    for rows in sizes {
        // Compared as `bool`s, since a failure would print megabytes.
        let (found, wanted) = (written(format!("{rows}.csv")), expected(rows));
        let differs = found.lines().zip(wanted.lines()).find(|(a, b)| a != b);
        assert_eq!(differs, None, "{rows} rows");
        assert!(found == wanted, "{rows} rows");
        let lines = "\"\"\n".repeat(usize::try_from(rows).unwrap());
        assert!(
            written(format!("{rows}_only.csv")) == format!("only\n{lines}"),
            "{rows} rows of one column"
        );
    }
}
