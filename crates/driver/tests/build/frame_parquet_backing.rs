//! `read_parquet` of a file that claims more rows than its bytes hold, built and run: memory for
//! a column is asked for in proportion to the file, and past that only for pages whose own bytes
//! hold the values their headers claim (roadmap 1.9.1261). A true file of runs of one value,
//! which holds far more rows than bytes, reads whole.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::process::Command;

/// The rows each crafted file claims, 2^56: more than any computer's memory.
const ROWS: u64 = 1 << 56;

/// The values the page of each crafted file claims, as many as a page header can.
const VALUES: u64 = (1 << 31) - 1;

/// `number` as Thrift writes a whole number that is not negative: doubled, 7 bits to a byte,
/// lowest first, the highest bit of each byte but the last set.
fn thrift(number: u64) -> Vec<u8> {
    let mut left = number * 2;
    let mut bytes = Vec::new();
    while left > 127 {
        bytes.push(u8::try_from(left & 127).unwrap_or(0) | 128);
        left >>= 7;
    }
    bytes.push(u8::try_from(left).unwrap_or(0));
    bytes
}

/// A data page that claims [`VALUES`] values in the encoding numbered `encoding` and holds the
/// bytes `body`.
fn page(encoding: u64, body: &[u8]) -> Vec<u8> {
    page_of(VALUES, encoding, body)
}

/// A data page that claims `values` values in the encoding numbered `encoding` and holds the
/// bytes `body`.
fn page_of(values: u64, encoding: u64, body: &[u8]) -> Vec<u8> {
    let size = thrift(body.len() as u64);
    [
        &[0x15, 0, 0x15],
        &size[..],
        &[0x15],
        &size,
        &[0x2c, 0x15],
        &thrift(values),
        &[0x15],
        &thrift(encoding),
        &[0x15, 6, 0x15, 6, 0, 0],
        body,
    ]
    .concat()
}

/// A Parquet file of one column `x` of the type Parquet numbers `kind`, with missing values when
/// `optional`, that claims [`ROWS`] rows in one row group and holds the bytes `pages` for them.
/// The layout is that of the file in Neon's issue #1787.
fn file(kind: u8, optional: bool, pages: &[u8]) -> Vec<u8> {
    file_of(ROWS, kind, optional, pages)
}

/// The file [`file`] gives, claiming `rows` rows.
fn file_of(rows: u64, kind: u8, optional: bool, pages: &[u8]) -> Vec<u8> {
    let kind = kind * 2;
    let size = thrift(pages.len() as u64);
    let rows = thrift(rows);
    let footer = [
        &[0x15, 4, 0x19, 0x2c, 0x48, 6][..],
        b"schema",
        &[0x15, 2, 0, 0x15, kind, 0x25, u8::from(optional) * 2, 0x18],
        &[1, b'x', 0, 0x16],
        &rows,
        &[0x19, 0x1c, 0x19, 0x1c, 0x26, 8, 0x1c, 0x15, kind],
        &[0x19, 0x15, 0, 0x19, 0x18, 1, b'x', 0x15, 0, 0x16],
        &rows,
        &[0x16],
        &size,
        &[0x16],
        &size,
        &[0x26, 8, 0, 0, 0x16],
        &size,
        &[0x16],
        &rows,
        &[0, 0],
    ]
    .concat();
    let length = u32::try_from(footer.len()).unwrap_or(0).to_le_bytes();
    [b"PAR1", pages, &footer, &length, b"PAR1"].concat()
}

/// The program of [`a_page_that_cannot_hold_its_values_is_damage`].
const PROGRAM: &str = r#"
class Whole(Struct):
    x: i64


class Text(Struct):
    x: str


class Flag(Struct):
    x: bool


def main() -> Raises[None, OSError]:
    for name in ["none", "plain", "picks", "delta", "split", "levels", "no_levels"]:
        try:
            whole: DataFrame[Whole] = DataFrame.read_parquet(name + ".parquet")
            print(whole.shape)
        except ValueError as error:
            print(error.message)
    for name in ["text", "text_delta", "text_long"]:
        try:
            text: DataFrame[Text] = DataFrame.read_parquet(name + ".parquet")
            print(text.shape)
        except ValueError as error:
            print(error.message)
    for name in ["flag", "flag_runs"]:
        try:
            flag: DataFrame[Flag] = DataFrame.read_parquet(name + ".parquet")
            print(flag.shape)
        except ValueError as error:
            print(error.message)
"#;

/// Files of about 100 bytes that claim 2^56 rows, with no page or with one whose header claims
/// 2^31 - 1 values and whose bytes hold none or a few, are damaged, a `ValueError`, in each
/// encoding (Neon's issue #1787). Before, room for every row was asked for first, which stopped
/// the program, or filled gigabytes for a smaller claim. A text that reaches into the lengths
/// after it is damage too: it was copied past the end of the column.
#[test]
fn a_page_that_cannot_hold_its_values_is_damage() {
    // A delta header: blocks of 128 numbers in 4 parts, 2^31 - 1 numbers, the first 0.
    let delta = [128, 1, 4, 254, 255, 255, 255, 7, 0];
    // Three texts, the first so long that it reaches into the lengths of the others.
    let long = [14, 0, 0, 0, 65, 65, 1, 0, 0, 0, 65, 1, 0, 0, 0, 65, 65, 65];
    let files = [
        ("none", file(2, false, &[])),
        ("plain", file(2, false, &page(0, &[]))),
        ("picks", file(2, false, &page(8, &[1]))),
        ("delta", file(2, false, &page(5, &delta))),
        ("split", file(2, false, &page(9, &[]))),
        ("levels", file(2, true, &page(0, &[2, 0, 0, 0, 4, 1]))),
        ("no_levels", file(2, true, &page(0, &[0, 0, 0, 0]))),
        ("text", file(6, false, &page(0, &[]))),
        ("text_delta", file(6, false, &page(6, &delta))),
        ("text_long", file_of(3, 6, false, &page_of(3, 0, &long))),
        ("flag", file(0, false, &page(0, &[]))),
        ("flag_runs", file(0, false, &page(3, &[1, 0, 0, 0, 3]))),
    ];
    let directory = package("frame-parquet-backing", &[("main.byn", PROGRAM)]).unwrap();
    let mut expected = Vec::new();
    for (name, bytes) in files {
        fs::write(directory.join(format!("{name}.parquet")), bytes).unwrap();
        expected.push(format!(
            "{name}.parquet: the pages of the column 'x' are damaged"
        ));
    }
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(&*directory)
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed.lines().collect::<Vec<_>>(), expected);
}

/// A file of three million rows of one value, a few thousand bytes, reads whole: its columns
/// outgrow the room asked for before the first page, one of numbers, one of texts and one of
/// flags with a missing value.
#[test]
fn a_small_file_of_many_rows_is_read_whole() {
    prints(
        "frame-parquet-runs",
        r#"
import os


class Run(Struct):
    n: i64
    s: str
    b: bool | None


def main() -> Raises[None, OSError | ValueError]:
    count = 3000000
    flags: list[bool | None] = []
    for k in range(count):
        flags.append(True if k < count - 1 else None)
    run: DataFrame[Run] = DataFrame({
        "n": Array.fill(count, 7), "s": Array(["ab" for k in range(count)]), "b": Array(flags),
    })
    run.to_parquet("runs.parquet")
    print(1048576 + 64 * os.path.getsize("runs.parquet") < count)
    back: DataFrame[Run] = DataFrame.read_parquet("runs.parquet")
    print(back.shape, back.n.sum(), back.s[count - 1], back.b[count - 2], back.b[count - 1])
    os.remove("runs.parquet")
"#,
        "True\n(3000000, 3) 21000000 ab True None\n",
    )
    .unwrap();
}
