//! The `csv` module built and run (roadmap 1.7.93): `csv.reader` and `csv.DictReader` over a file
//! and over a list of lines, against what Python 3.13 prints for the same program.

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
