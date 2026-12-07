//! `lzma.open` in the modes that write (roadmap 3.27.11, decision 0049), built and run: `"wb"`
//! writes data longer than one part as several xz streams that read back as the data, `"ab"`
//! adds a stream, `"xb"` refuses a file that is there, `"wt"` writes text that `"rt"` reads, a
//! file dropped without `close()` is written, and the errors carry Python's messages.
//!
//! Python's `lzma.open` reads every file these programs write (checked by hand; Python does
//! not run in the tests).

use super::{Scratch, baryon_build, package};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name` with the table beside it, runs it there, and
/// returns what it printed and the package's directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures"));
    fs::copy(fixtures.join("zlib/text.txt"), directory.join("text.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    Ok((run, directory))
}

/// Five million bytes written in pieces at preset 0 make two streams, which `lzma.open` and
/// `lzma.decompress` read back; `"ab"` adds the table after them and `"xb"` refuses the file.
#[test]
fn lzma_files_are_written_and_added_to() {
    let program = "\
import lzma
from zlib import crc32


def main() -> Raises[None, OSError | ValueError]:
    table = Array.fromfile(\"text.txt\", u8)
    data = Array.zeros(5000000, u8)
    for i in range(len(data)):
        data[i] = table[i % len(table)]
    with lzma.open(\"data.xz\", \"wb\", preset=0) as f:
        start = 0
        while start < len(data):
            stop = min(start + 300000, len(data))
            print(f.write(data[start:stop].copy()), end=\" \")
            start = stop
    print()
    packed = Array.fromfile(\"data.xz\", u8)
    print(len(lzma.decompress(packed)), crc32(lzma.decompress(packed)) == crc32(data))
    with lzma.open(\"data.xz\", \"ab\") as f:
        f.write(table)
    with lzma.open(\"data.xz\") as f:
        head = f.read(5)
        print(len(head) + len(f.read(9223372036854775807)))
    try:
        lzma.open(\"data.xz\", \"xb\")
    except OSError as error:
        print(\"xb\", error.strerror)
    with lzma.open(\"empty.xz\", \"xb\") as f:
        pass
    print(len(Array.fromfile(\"empty.xz\", u8)), len(lzma.decompress(Array.fromfile(\"empty.xz\", u8))))
";
    let (output, directory) = run("lzma_open_write", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    let pieces = format!("{}200000 \n", "300000 ".repeat(16));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{pieces}5000000 True\n5011600\nxb File exists\n32 0\n")
    );
    let packed = fs::read(directory.join("data.xz")).unwrap();
    let streams = packed.windows(6).filter(|w| *w == b"\xfd7zXZ\0").count();
    assert_eq!(
        streams, 3,
        "two parts of 4 MiB at most, then the stream \"ab\" added"
    );
}

/// `"wt"` writes text that `"rt"` reads back line by line; a file dropped without `close()` is
/// written; a write to a file opened to read, a write after `close()`, and a preset outside 0
/// to 9 raise Python's errors.
#[test]
fn lzma_text_and_dropped_files_are_written() {
    let program = "\
import lzma


def dropped() -> Raises[None, OSError | ValueError]:
    f = lzma.open(\"dropped.xz\", \"wb\")
    f.write(Array.fromfile(\"text.txt\", u8))


def main() -> Raises[None, OSError | ValueError]:
    with lzma.open(\"notes.xz\", \"wt\") as f:
        print(f.write(\"first line\\n\"), f.write(\"zweite Zeile, café\\n\"))
    with lzma.open(\"notes.xz\", \"rt\") as f:
        for line in f:
            print(line, end=\"\")
    dropped()
    print(len(lzma.decompress(Array.fromfile(\"dropped.xz\", u8))))
    r = lzma.open(\"notes.xz\")
    try:
        r.write(Array.zeros(1, u8))
    except OSError as error:
        print(error.strerror)
    w = lzma.open(\"closed.xz\", \"wb\")
    w.close()
    try:
        w.write(Array.zeros(1, u8))
    except ValueError as problem:
        print(problem.message)
    try:
        lzma.open(\"bad.xz\", \"wb\", preset=10)
    except OSError as error:
        print(error.strerror)
";
    let (output, _) = run("lzma_open_text_write", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "11 19\n\
         first line\n\
         zweite Zeile, café\n\
         11600\n\
         File not open for writing\n\
         I/O operation on closed file\n\
         Invalid or unsupported options\n"
    );
}

/// The `lzma` page's `lzma.open` example, read from the page itself, writes the table and
/// prints what the page says it prints.
#[test]
fn the_reference_s_lzma_open_example_runs() {
    let page = include_str!("../../../../docs/reference/lzma.md");
    let block = page.split("```python\n").nth(2).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    assert!(
        program.contains("lzma.open(\"table.txt.xz\", \"wb\")"),
        "{program}"
    );
    let (output, _) = run("lzma_open_reference", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "11600 bytes\n");
}
