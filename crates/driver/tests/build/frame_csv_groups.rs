//! `df.to_csv` of frames whose rows are written in several parts and groups (roadmap 3.14.12),
//! built and run: the file holds every row, in order, wherever the rows are cut, with the cells
//! of each kind of column.

use super::{baryon_build, package, stderr};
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

/// The line the program writes for row `row`.
fn line(row: u32) -> String {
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
    let (count, other) = (gap(3, &row.to_string()), gap(9, &half));
    let (narrow, note) = (gap(13, &single), gap(7, &word));
    format!("{row},{count},{half},{other},{single},{narrow},{word},{note}\n")
}

/// The file the program writes for `rows` rows.
fn expected(rows: u32) -> String {
    let lines: String = (0..rows).map(line).collect();
    format!("number,count,half,other,single,narrow,word,note\n{lines}")
}

/// A table of up to 4,096 rows is one part, and in a larger one a part holds 1,024 rows and a group
/// 65,536, so the frames have as many rows as fill these and one more, besides no rows and one.
#[test]
fn every_row_is_written_wherever_the_rows_are_cut() {
    let sizes = [
        0, 1, 4096, 4097, 5120, 5121, 65_535, 65_536, 65_537, 140_000,
    ];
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

/// A date in the last of 70,000 rows has a microsecond, so every row is written with six digits,
/// those of the first group of rows too. A file that cannot be written gives the error, with
/// nothing left that would stop the program when the file is dropped. `/dev/full` is a device of Linux.
#[cfg(target_os = "linux")]
const DATES: &str = "\
from datetime import datetime, timedelta


def main() -> Raises[None, OSError | ValueError]:
    start = datetime(2026, 1, 1)
    whens = [start + timedelta(days=row % 9) for row in range(70000)]
    whens[-1] = datetime(2026, 1, 1, 0, 0, 0, 5)
    frame = DataFrame({\"when\": whens})
    frame.to_csv(\"when.csv\")
    lines = open(\"when.csv\").read().splitlines()
    print(len(lines), lines[1], lines[69999], lines[70000])
    print(sum([len(line) for line in lines[1:]]))
    frame.head(3).to_csv(\"few.csv\")
    print(open(\"few.csv\").read(), end=\"\")
    for rows in [3, 5000, 70000]:
        try:
            frame.head(rows).to_csv(\"/dev/full\")
        except OSError as error:
            print(error)
";

#[cfg(target_os = "linux")]
#[test]
fn dates_have_one_form_and_a_full_disk_is_an_error() {
    let directory = package("csv_group_dates", &[("main.byn", DATES)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    let full = "[Errno 28] No space left on device: '/dev/full'\n".repeat(3);
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        format!(
            "70001 2026-01-01 00:00:00.000000 2026-01-06 00:00:00.000000 \
             2026-01-01 00:00:00.000005\n1820000\n\
             when\n2026-01-01\n2026-01-02\n2026-01-03\n{full}"
        )
    );
}
