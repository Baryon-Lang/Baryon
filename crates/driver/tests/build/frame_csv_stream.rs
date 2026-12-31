//! `DataFrame.read_csv` of files large enough to be read in pieces (roadmaps 3.14.13 and 3.14.18),
//! built and run: they give the rows, and the error, that reading the whole file gives.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Reads each file named on the command line twice: once as it is, in pieces, and once with a
/// `na_values=` that no cell holds, which holds the file in memory. Prints whether both gave the
/// same, and the number of rows and a sum that depends on each, or the error.
const PROGRAM: &str = "\
import sys


class Row(Struct):
    small: i8
    wide: i64
    real: f64
    byte: u8
    single: f32
    short: i16
    half: u16
    word: i32
    long: u32


def told(rows: DataFrame[Row]) -> str:
    total = 0.0
    for i in range(len(rows)):
        whole = int(rows.byte[i]) + int(rows.short[i]) + int(rows.half[i]) + int(rows.long[i])
        whole += int(rows.small[i]) + rows.wide[i] + int(rows.word[i])
        real = 9.0 if rows.real[i] != rows.real[i] else rows.real[i]
        total = total + float(whole) + real - float(rows.single[i])
    return f\"{len(rows)} {total}\"


def pieces(path: str) -> Raises[str, OSError]:
    try:
        rows: DataFrame[Row] = DataFrame.read_csv(path)
        return told(rows)
    except ValueError as error:
        return error.message


def whole(path: str) -> Raises[str, OSError]:
    try:
        rows: DataFrame[Row] = DataFrame.read_csv(path, na_values=[\"no such cell\"])
        return told(rows)
    except ValueError as error:
        return error.message


def main() -> Raises[None, OSError]:
    for path in sys.argv[1:]:
        once = pieces(path)
        print(path, \"same\" if once == whole(path) else \"DIFFERENT\", once)
";

/// How many rows each file has: a little over 4 MiB.
const ROWS: usize = 24_000;

/// Text that nobody reads, which makes the files large with few numbers.
const NOTE: &str = "a note of a hundred and twenty-eight bytes, whose commas are, with the line \
                    ends in some of the files, what a cut may fall between.....";

/// A file of [`ROWS`] rows whose note in row `i` is `note(i)`, with a row `(i, line)` of `replaced`
/// in place of the one that would stand there.
fn file(note: impl Fn(usize) -> String, replaced: &[(usize, &str)]) -> String {
    let line = |row: usize| {
        if let Some((_, line)) = replaced.iter().find(|(at, _)| *at == row) {
            return (*line).to_owned();
        }
        let (small, short) = (row % 256, row % 65_536);
        format!(
            "{},{},{row}.{},{},0.{row},{},\"{}\",{short},{},{}",
            i64::try_from(small).unwrap_or(0) - 128,
            row * 1_000_003,
            row % 10,
            255 - small,
            i64::try_from(short).unwrap_or(0) - 12_000,
            note(row),
            row * 80_000,
            row * 170_000,
        )
    };
    let lines: Vec<String> = (0..ROWS).map(line).collect();
    let head = "small,wide,real,byte,single,short,note,half,word,long";
    format!("{head}\n{}\n", lines.join("\n"))
}

/// Notes that hold line ends, what looks like a row, doubled quotes and letters past ASCII; blank
/// lines and lines that end in two bytes; an empty float; text after a quote; and each error, which
/// names the row it is in.
#[test]
fn a_large_file_of_numbers_reads_the_same_in_pieces() {
    let plain = |_: usize| NOTE.to_owned();
    let lines = |_: usize| NOTE.replace(", ", "\n1,2,3\n\n");
    let doubled = |row: usize| format!("{NOTE}\"\"{row}, \"\"");
    let accents = |_: usize| NOTE.replace("a ", "\u{e9} ");
    let good = "1,2,,4,5.5,6,x,7,8,9";
    let after = "1,2,3.5,4,5.5,6,\"x\"y,7,8,9";
    let files = [
        ("main.byn", PROGRAM.to_owned()),
        ("plain", file(plain, &[(9, good)])),
        ("lines", file(lines, &[])),
        ("doubled", file(doubled, &[])),
        ("accents", file(accents, &[])),
        ("after", file(plain, &[(20_000, after)])),
        ("blank", file(plain, &[]).replace("3\n", "3\n \t\n\n")),
        ("returns", file(lines, &[]).replace('\n', "\r\n")),
        ("cell", file(plain, &[(20_000, "1,2,x,4,5,6,x,7,8,9")])),
        ("range", file(plain, &[(20_000, "1,2,3,256,5,6,x,7,8,9")])),
        ("empty", file(plain, &[(20_000, "1,2,3,4,5,6,x,,8,9")])),
        ("short", file(plain, &[(20_000, "1,2,3")])),
        (
            "fields",
            file(plain, &[(20_000, "1,2,3,4,5,6,7,8,9,10,11")]),
        ),
        ("unclosed", file(plain, &[(ROWS - 1, "1,2,3,4,5,6,\"x,7")])),
    ];
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (*name, text.as_str()))
        .collect();
    assert!(files[1..].iter().all(|(_, text)| text.len() > 4_194_304));
    let directory = package("csv_stream", &files).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .args(files[1..].iter().map(|(name, _)| name))
        .current_dir(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    let shown = String::from_utf8_lossy(&ran.stdout);
    // The sums are Python's.
    let sum = "24000 359986442978898.9";
    assert_eq!(
        shown,
        format!(
            "plain same 24000 359986431740758.4\n\
             lines same {sum}\n\
             doubled same {sum}\n\
             accents same {sum}\n\
             after same 24000 359961442870807.0\n\
             blank same {sum}\n\
             returns same {sum}\n\
             cell same column 'real', row 20001: could not read 'x' as f64\n\
             range same column 'byte', row 20001: could not read '256' as u8\n\
             empty same column 'half', row 20001: the cell is empty, and the column's type has no \
             None\n\
             short same column 'byte', row 20001: the cell is empty, and the column's type has no \
             None\n\
             fields same fields: expected 10 fields in row 20001, saw 11\n\
             unclosed same unclosed: EOF inside string starting at row 24000\n"
        )
    );
}

/// [`PROGRAM`] for a file with columns of text, of `bool`s, of `u64` and of numbers that may be
/// missing beside the numbers. The second reading differs from the first by its `nrows=`.
const MIXED: &str = "\
class Row(Struct):
    name: str
    wide: i64
    flag: bool
    gap: f64 | None
    real: f64
    large: u64
    few: i16 | None


def main() -> Raises[None, OSError | ValueError]:
    for path in [\"mixed\", \"bad\"]:
        try:
            rows: DataFrame[Row] = DataFrame.read_csv(path)
            whole: DataFrame[Row] = DataFrame.read_csv(path, nrows=1000000)
            same = len(rows) == len(whole)
            for i in range(len(rows)):
                same = same and rows.name[i] == whole.name[i] and rows.wide[i] == whole.wide[i]
                same = same and rows.flag[i] == whole.flag[i] and rows.gap[i] == whole.gap[i]
                same = same and rows.real[i] == whole.real[i] and rows.few[i] == whole.few[i]
                same = same and rows.large[i] == whole.large[i]
            print(len(rows), same, rows.wide.sum(), rows.gap.sum(), rows.few.count())
            print(rows.name[7], rows.name[8], rows.name[9], rows.name[10], rows.large[10])
        except ValueError as error:
            print(error.message)
";

/// Text plain, quoted, with doubled quotes, with line ends and empty; numbers there and missing; and
/// a cell that is no `bool`, which is noticed only once its column is read.
#[test]
fn a_large_file_with_text_and_gaps_reads_the_same_in_pieces() {
    let rows = 180_000;
    let line = |row: usize| {
        let name = match row % 50 {
            7 => "\"a \"\"b, c\"\" d\"".to_owned(),
            8 => "\"\"".to_owned(),
            9 => format!("\"{row}\n{row},1\""),
            10 => "\u{e9}t\u{e9}".to_owned(),
            _ => format!("n{row}"),
        };
        let gap = if row.is_multiple_of(3) { "" } else { "2.5" };
        let few = if row.is_multiple_of(7) { "" } else { "-12" };
        let large = 18_446_744_073_709_551_615 - row as u64;
        let flag = if row.is_multiple_of(2) {
            "True"
        } else {
            "false"
        };
        format!("{name},{row},{flag},{gap},{NOTE},{row}.25,{large},{few}")
    };
    // The note's commas are fields that nobody reads.
    let notes: Vec<String> = (0..NOTE.split(',').count())
        .map(|at| format!("note{at}"))
        .collect();
    let mut lines: Vec<String> = (0..rows).map(line).collect();
    let head = format!("name,wide,flag,gap,{},real,large,few", notes.join(","));
    let mixed = format!("{head}\n{}\n", lines.join("\n"));
    assert!(mixed.len() > 33_554_432);
    lines[150_000] = lines[150_000].replace("True", "yes");
    let bad = format!("{head}\n{}\n", lines.join("\n"));
    let files = [("main.byn", MIXED), ("mixed", &mixed), ("bad", &bad)];
    let directory = package("csv_stream_mixed", &files).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "180000 True 16199910000 300000.0 154285\n\
         a \"b, c\" d  9\n9,1 \u{e9}t\u{e9} 18446744073709551605\n\
         column 'flag', row 150001: could not read 'yes' as bool\n"
    );
}

/// [`PROGRAM`] for a file whose columns are all read ahead: text, text that may be missing, and
/// numbers in quotes and not. The second reading keeps the file and finds its rows in order.
const TEXTS: &str = "\
class Row(Struct):
    name: str
    note: str | None
    wide: i64
    real: f64


def main() -> Raises[None, OSError | ValueError]:
    for path in [\"texts\", \"short\"]:
        try:
            rows: DataFrame[Row] = DataFrame.read_csv(path)
            whole: DataFrame[Row] = DataFrame.read_csv(path, nrows=1000000)
            same = len(rows) == len(whole)
            for i in range(len(rows)):
                same = same and rows.name[i] == whole.name[i] and rows.note[i] == whole.note[i]
                same = same and rows.wide[i] == whole.wide[i] and rows.real[i] == whole.real[i]
            print(len(rows), same, rows.wide.sum(), rows.real.sum(), rows.note.count())
            print(rows.name[4], rows.name[5], rows.name[6], rows.note[7], rows.note[8])
        except ValueError as error:
            print(error.message)
";

/// Text of every length up to 40 bytes, past the 16 and the 24 that are read at once; line ends in
/// quotes that cuts fall between; and, between two of the samples that say how many rows to expect,
/// a run of short rows, of which a part has more than any sample says. In the other file a row in
/// that run has no number.
#[test]
fn a_large_file_of_text_reads_the_same_in_pieces() {
    let letters = "abcdefghijklmnopqrstuvwxyz abcdefghijklmnop";
    let long = |row: usize| {
        let name = &letters[..row % 41];
        let note = match row % 5 {
            0 => String::new(),
            1 => format!("\"{row}\n{row},x,1,2\n\""),
            2 => format!("\"{name}, \u{e9}\""),
            _ => format!("{name}{name}{name}"),
        };
        format!("{name},{note},\"{row}\",\"{row}.5\"")
    };
    let mut lines: Vec<String> = (0..100_000).map(long).collect();
    let length: usize = lines.iter().map(|line| line.len() + 1).sum();
    assert!(length > 6_500_000);
    // The run of 400 kB follows the fifth of sixteen samples, of 32 KiB each.
    let mut place = 0;
    let first = lines
        .iter()
        .position(|line| {
            place += line.len() + 1;
            place > (length + 400_000) * 4 / 15 + 50_000
        })
        .unwrap();
    let crowd = (0..50_000).map(|_| "a,,1,2".to_owned());
    lines.splice(first..first, crowd);
    let head = "name,note,wide,real";
    let texts = format!("{head}\n{}\n", lines.join("\n"));
    lines[first + 20_000] = "a".to_owned();
    let short = format!("{head}\n{}\n", lines.join("\n"));
    let row = first + 20_001;
    let files = [("main.byn", TEXTS), ("texts", &texts), ("short", &short)];
    let directory = package("csv_stream_texts", &files).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    // The sums are Python's.
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        format!(
            "150000 True 5000000000 5000100000.0 79024\n\
             abcd abcde abcdef abcdefg, \u{e9} abcdefghabcdefghabcdefgh\n\
             column 'wide', row {row}: the cell is empty, and the column's type has no None\n"
        )
    );
}
