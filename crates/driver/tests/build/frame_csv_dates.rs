//! Dates that `DataFrame.read_csv` reads while it finds a file's cells (roadmap 3.14.19), built and
//! run: they are the moments, and the errors, that reading the cells afterwards gives.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Reads each file named on the command line as it is, and with a `na_values=` that no cell holds,
/// with which each cell is read once all are found. Prints whether both gave the same and the rows,
/// or how many there are and the last when they are many, or the error.
const PROGRAM: &str = "\
from datetime import datetime
import sys


class Row(Struct):
    when: datetime
    count: i64


def rows_of(path: str, later: bool) -> str:
    try:
        rows: DataFrame[Row] = (
            DataFrame.read_csv(path, na_values=\"none\") if later else DataFrame.read_csv(path)
        )
        shown = [f\"{rows.when[i]!s} {rows.count[i]}\" for i in range(len(rows))]
        return \"\\n\".join(shown)
    except ValueError as error:
        return error.message
    except OSError:
        return \"cannot be read\"


def main() -> Raises[None, OSError | ValueError]:
    spaced: DataFrame[Row] = DataFrame.read_csv(\"spaced\", sep=\" \")
    print(spaced.when[1], spaced.count[1])
    for path in sys.argv[1:]:
        now = rows_of(path, False)
        lines = now.split(\"\\n\")
        print(path, now == rows_of(path, True))
        if len(lines) < 20:
            print(now)
        else:
            print(len(lines), lines[len(lines) - 1])
";

/// What [`PROGRAM`] prints for the files of the test.
const OUTPUT: &str = "\
2026-12-25 00:00:00 2
usual True
2026-12-24 00:00:00 1
2024-02-29 23:59:59 2
2026-12-24 05:06:07.250000 3
0001-01-01 00:00:00.123456 4
9999-12-31 00:00:00 5
zoned True
2026-12-24 05:06:07+00:00 1
2026-12-24 05:06:07.500000-02:30 2
mixed True
2026-12-24 00:00:00 1
2026-12-24 05:06:00 2
2026-12-24 00:00:00 3
2026-12-24 05:06:00 4
last True
2026-12-24 00:00:00 1
2026-12-25 01:02:03 2
none True

empty True
column 'when', row 2: the cell is empty, and the column's type has no None
february True
column 'when', row 2: could not read '2026-02-29' as datetime
hour True
column 'when', row 2: could not read '2026-12-24 24:00:01' as datetime
after True
column 'when', row 2: could not read '2026-12-24x' as datetime
long True
250000 2026-04-16 21:26:39 249999
bad True
column 'when', row 200001: could not read '2026-02-29 00:00:00' as datetime
";

/// The file `rows` under the header of [`PROGRAM`]'s schema.
fn file(rows: &str) -> String {
    format!("when,count\n{rows}")
}

/// Every form that is read ahead, the last row without a line end; forms and files that are not,
/// one of them after a first row that is; what is no date; and a file read in pieces with an error
/// far from its start.
#[test]
fn dates_read_ahead_are_those_read_afterwards() {
    let usual = file(
        "2026-12-24,1\n2024-02-29 23:59:59,2\n\"2026-12-24T05:06:07.25\",3\n\
         0001-01-01 00:00:00.1234567,4\n\"9999-12-31\",5\n",
    );
    let zoned = file("2026-12-24T05:06:07Z,1\n2026-12-24 05:06:07.5-02:30,2\n");
    let mixed = file("2026-12-24,1\n20261224T0506,2\n 2026-12-24 ,3\n2026-12-24 05:06,4\n");
    let last = "count,when\n1,2026-12-24\n2,2026-12-25 01:02:03".to_owned();
    let day = |bad: &str| file(&format!("2026-12-24,1\n{bad},2\n"));
    let mut lines: Vec<String> = (0..250_000_u32)
        .map(|row| {
            let (hour, minute, second) = (row / 3600 % 24, row / 60 % 60, row % 60);
            format!(
                "2026-{:02}-{:02} {hour:02}:{minute:02}:{second:02},{row}",
                row % 12 + 1,
                row % 28 + 1
            )
        })
        .collect();
    let long = file(&lines.join("\n"));
    assert!(long.len() > 4_194_304);
    lines[200_000] = "2026-02-29 00:00:00,0".to_owned();
    let bad = file(&lines.join("\n"));
    let files = [
        ("usual", usual),
        ("zoned", zoned),
        ("mixed", mixed),
        ("last", last),
        ("none", file("")),
        ("empty", day("")),
        ("february", day("2026-02-29")),
        ("hour", day("2026-12-24 24:00:01")),
        ("after", day("2026-12-24x")),
        ("long", long),
        ("bad", bad),
    ];
    let mut given = vec![("main.byn", PROGRAM)];
    given.extend(files.iter().map(|(name, text)| (*name, text.as_str())));
    // A field ends at the space that might stand between a day and a time.
    given.push((
        "spaced",
        "when count time\n2026-12-24 1 0\n2026-12-25 2 05:06:07\n",
    ));
    let directory = package("csv_dates_ahead", &given).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .args(files.iter().map(|(name, _)| *name))
        .current_dir(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), OUTPUT);
}
