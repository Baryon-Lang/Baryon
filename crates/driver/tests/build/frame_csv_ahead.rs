//! `DataFrame.read_csv` reading numbers while it finds their cells (roadmap 3.14.11), built and run
//! under Valgrind where the machine has it: a number read so is the one the readers of whole
//! columns give, bit for bit, and so is the error, and no byte after the file's last is read.

use super::class_aliases::valgrind;
use super::{baryon_build, package, stderr};
use std::process::Command;

/// Reads each file named on the command line twice: once as it is, so that its numbers are read
/// ahead, and once with a `na_values=` that no cell holds, so that each column is read after its
/// cells are found. Prints the rows or the error, and any difference between the two.
const PROGRAM: &str = "\
import sys


class Row(Struct):
    real: f64
    name: str
    whole: i64


class Split(Struct):
    left: f64
    right: f64


def show(rows: DataFrame[Row]) -> str:
    text = str(len(rows))
    for i in range(len(rows)):
        text += f\"|{rows.real[i]!r} {rows.name[i]} {rows.whole[i]}\"
    return text


def ahead(path: str) -> Raises[str, OSError]:
    try:
        rows: DataFrame[Row] = DataFrame.read_csv(path)
        return show(rows)
    except ValueError as error:
        return error.message


def behind(path: str) -> Raises[str, OSError]:
    try:
        rows: DataFrame[Row] = DataFrame.read_csv(path, na_values=[\"no such cell\"])
        return show(rows)
    except ValueError as error:
        return error.message


def main() -> Raises[None, OSError | ValueError]:
    for path in sys.argv[1:]:
        once = ahead(path)
        print(path, \"same\" if once == behind(path) else \"DIFFERENT\", once[: min(len(once), 40)])
    points: DataFrame[Split] = DataFrame.read_csv(\"points\", sep=\".\")
    signs: DataFrame[Split] = DataFrame.read_csv(\"signs\", sep=\"-\")
    ones: DataFrame[Split] = DataFrame.read_csv(\"ones\", sep=\"1\")
    for halves in [points, signs, ones]:
        print(halves.left[0], halves.right[0])
";

/// Cells of a column of `f64`: each number of digits from 1 to 24, with the point in every place
/// and without one, a `-` before some; zeros before the digits; and what is read another way, an
/// exponent, spaces, quotes, a `+`, `inf` and an empty cell.
fn reals() -> Vec<String> {
    let digits = "987654321098765432109876";
    let mut cells = Vec::new();
    for length in 1..=24 {
        cells.push(digits[..length].to_owned());
        for point in 0..=length {
            let sign = if point % 2 == 0 { "" } else { "-" };
            cells.push(format!(
                "{sign}{}.{}",
                &digits[..point],
                &digits[point..length]
            ));
        }
        cells.push(format!("0.{}", &digits[..length]));
        cells.push(format!("-000{}", &digits[..length]));
    }
    let others = [
        "-0",
        "-0.0",
        "1e5",
        "-2.5E-7",
        "1e400",
        "5e-324",
        " 1.5",
        "1.5 ",
        "\"2.5\"",
        "+3.25",
        "inf",
        "-inf",
        "nan",
        "",
        "9007199254740993",
        "9007199254740992.5",
        "0.1",
        "0.3",
    ];
    cells.extend(others.map(str::to_owned));
    cells
}

/// Cells of a column of `i64`, the ends of its range among them.
const WHOLES: [&str; 14] = [
    "0",
    "-0",
    "7",
    "-12345678",
    "123456789",
    "999999999999999999",
    "-999999999999999999",
    "1000000000000000000",
    "9223372036854775807",
    "-9223372036854775808",
    "00000000000000000012",
    "+7",
    " 5 ",
    "\"-3\"",
];

/// Cells that are no number of their column, a `real` first and a `whole` after it.
const REFUSED: [(&str, &str); 14] = [
    ("1.2.3", "1"),
    ("12abc", "1"),
    ("--5", "1"),
    ("-", "1"),
    (".", "1"),
    ("1_000", "1"),
    ("12345678x", "1"),
    ("1", "1.5"),
    ("1", ""),
    ("1", "9223372036854775808"),
    ("1", "-9223372036854775809"),
    ("1", "5-"),
    ("x", "y"),
    ("1", "2,3"),
];

/// Every file reads the same both ways. The files are one of all the cells, small enough for one
/// core; one of them many times over, which is cut into parts; one for each refused cell; and
/// files that end in the middle of a number, with no line end, 1 to 18 bytes after its
/// start, where reading 24 bytes ahead would leave the file.
#[test]
fn numbers_read_ahead_are_those_read_after() {
    let row = |at: usize, real: &str| {
        let name = if at.is_multiple_of(5) {
            "\"a\nb\""
        } else {
            "ab"
        };
        format!("{real},{name},{}\n", WHOLES[at % WHOLES.len()])
    };
    let head = "real,name,whole\n";
    let cells: String = (0..)
        .zip(reals())
        .map(|(at, real)| row(at, &real))
        .collect();
    let mut files = vec![
        ("cells".to_owned(), format!("{head}{cells}")),
        ("parts".to_owned(), format!("{head}{}", cells.repeat(20))),
        (
            "returns".to_owned(),
            format!("{head}{cells}").replace('\n', "\r\n"),
        ),
        ("none".to_owned(), head.to_owned()),
        ("short".to_owned(), format!("{head}1.5,a,2\n2.5\n")),
    ];
    for (at, (real, whole)) in REFUSED.iter().enumerate() {
        files.push((
            format!("refused{at}"),
            format!("{head}1,a,1\n{real},a,{whole}\n"),
        ));
    }
    for length in 1..=18 {
        let digits = &"123456789012345678"[..length];
        files.push((format!("end{length}"), format!("{head}1,a,{digits}")));
    }
    let read: Vec<String> = files.iter().map(|(name, _)| name.clone()).collect();
    files.push(("points".to_owned(), "left.right\n1.5\n".to_owned()));
    files.push(("signs".to_owned(), "left-right\n1-5\n".to_owned()));
    files.push(("ones".to_owned(), "left1right\n213\n".to_owned()));
    files.push(("main.byn".to_owned(), PROGRAM.to_owned()));
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    let directory = package("csv_ahead", &files).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let mut command = valgrind().unwrap_or_else(|| Command::new(&executable));
    if command.get_program() == "valgrind" {
        command.arg(&executable);
    }
    let ran = command
        .args(&read)
        .current_dir(directory.join("package"))
        .output()
        .unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let line = |name: &str| {
        let start = format!("{name} same ");
        printed.lines().find_map(|line| line.strip_prefix(&start))
    };
    for name in &read {
        assert!(line(name).is_some(), "{name}: {printed}");
    }
    assert_eq!(line("cells"), Some("414|9.0 a"), "{printed}");
    assert_eq!(line("parts"), Some("8280|9.0 a"), "{printed}");
    assert_eq!(line("none"), Some("0"), "{printed}");
    assert_eq!(
        line("end18"),
        Some("1|1.0 a 123456789012345678"),
        "{printed}"
    );
    let empty = "column 'whole', row 2: the cell is empty";
    assert_eq!(line("short"), Some(empty), "{printed}");
    assert!(
        printed.ends_with("1.0 5.0\n1.0 5.0\n2.0 3.0\n"),
        "{printed}"
    );
}
