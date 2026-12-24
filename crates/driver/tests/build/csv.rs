//! The `csv` module built and run (roadmap 1.7.93 and 1.7.110): `csv.reader` and `csv.DictReader`
//! over a file and over a list of lines, and the files `csv.writer` and `csv.DictWriter` write,
//! against what Python 3.13 prints for the same program.

use super::examples::prints;

/// A header taken by `next`, quoted cells with the delimiter, a doubled quote and a line end,
/// blank lines, rows of every length, text after a closing quote, a quote never closed, another
/// delimiter and quote, and `DictReader` with its own names and with the file's.
#[test]
fn csv_rows_are_pythons() {
    prints(
        "csv-rows",
        include_str!("../fixtures/csv/rows.byn"),
        include_str!("../fixtures/csv/rows.txt"),
    )
    .unwrap();
}

/// Where Baryon's `DictReader` differs from Python's: a short row has no entry for the names
/// left over, cells after the last name are left out, and no names are found in no text. The
/// keywords reach its reader, and `line_num` counts lines, not rows.
const NAMED: &str = r#"
from csv import DictReader, reader


def main() -> Raises[None, StopIteration]:
    lines = ["a;b", "1", "", "'2;3';4;5"]
    rows = DictReader(lines, delimiter=";", quotechar="'")
    print(rows.fieldnames)
    print(next(rows), next(rows))
    try:
        print(next(rows))
    except StopIteration:
        print("no more")
    empty: list[str] = []
    print(DictReader(empty).fieldnames)
    quoted = reader(["\"one\n", "two\",x", "last"])
    row = next(quoted)
    print(row, quoted.line_num)
"#;

#[test]
fn csv_dict_rows_leave_out_what_has_no_name() {
    prints(
        "csv-named",
        NAMED.trim_start(),
        "\
['a', 'b']
{'a': '1'} {'a': '2;3', 'b': '4'}
no more
[]
['one\\ntwo', 'x'] 2
",
    )
    .unwrap();
}

/// Every kind of row the writers take: lists, tuples and dicts of mixed cells written in the call,
/// `None`, text that needs quotes, lists of numbers, lists of tuples, `zip`, `range` and a `dict`'s
/// views, in the default form and with every keyword, between the program's own writes and to
/// standard output. The program prints each file's text, line ends and all. A variable in a row
/// stays usable.
#[test]
fn csv_files_are_pythons_byte_for_byte() {
    prints(
        "csv-writers",
        include_str!("../fixtures/csv/writers.byn"),
        include_str!("../fixtures/csv/writers.txt"),
    )
    .unwrap();
}

/// What a writer raises: a key that is no name, a file that was closed, by itself or as its owner
/// was dropped, and a file open for reading. What was written before stays, and `newline=""`
/// alone keeps the line ends when it is read.
const REFUSED: &str = r#"
import csv


def closed_early() -> Raises[None, OSError]:
    f = open("rows.csv", "w", newline="")
    rows = csv.writer(f)
    rows.writerow(["a", 1])
    f.close()
    rows.writerow(["b", 2])


def writer_of(path: str) -> Raises[csv.Writer, OSError]:
    f = open(path, "w", newline="")
    return csv.writer(f)


def main() -> Raises[None, OSError | ValueError]:
    try:
        closed_early()
    except OSError as error:
        print(error.strerror)
    print(f"{open("rows.csv", newline="").read()!r} {open("rows.csv").read()!r}")
    try:
        rows = writer_of("rows.csv")
        rows.writerow(["a"])
    except OSError as error:
        print(error.strerror)
    with open("rows.csv") as f:
        try:
            csv.writer(f)
        except OSError as error:
            print(error.strerror)
    with open("rows.csv", "w", newline="") as f:
        named = csv.DictWriter(f, ["name"])
        try:
            named.writerow({"name": "Vega", "mass": 2.1, "age": None})
        except ValueError as error:
            print(error.message)
"#;

#[test]
fn csv_writers_say_what_they_cannot_write() {
    prints(
        "csv-refused",
        REFUSED.trim_start(),
        "\
I/O operation on closed file
'a,1\\r\\n' 'a,1\\n'
I/O operation on closed file
not writable
dict contains fields not in fieldnames: 'mass', 'age'
",
    )
    .unwrap();
}
