//! The `zlib` and `gzip` modules (roadmap 3.27.1 to 3.27.3, decision 0049), built and run:
//! `zlib.decompress` reads the streams Python's `zlib` and `gzip` wrote, in every container
//! `wbits` names, `zlib.compress` writes streams it reads back at every level, `crc32` and
//! `adler32` give Python's checksums, `zlib.decompressobj` reads a stream in pieces, `gzip`
//! reads and writes files of one member or several, and a corrupt stream raises `OSError` with
//! the kind `INVALID_DATA` and the message Python's `zlib.error` or `gzip` carries.
//!
//! The files in `tests/fixtures/zlib` were written by Python; its `README.md` says how.

use super::{Scratch, baryon_build, package};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name` with Python's files beside it, runs it there, and
/// returns what it printed and the package's directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/zlib"));
    for entry in fs::read_dir(fixtures)? {
        let path = entry?.path();
        if let Some(file) = path.file_name() {
            fs::copy(&path, directory.join(file))?;
        }
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    Ok((run, directory))
}

/// A program decompresses the streams Python wrote at levels 0, 1, 6 and 9, with fixed codes,
/// as a raw deflate stream and as a gzip member, through each `wbits` form, and each gives back
/// `text.txt`; the checksums are Python's, a whole and continued from a first part.
#[test]
fn python_streams_are_decompressed() {
    let program = "\
import zlib
from zlib import adler32, crc32, decompress


def same(a: Array[u8, 1], b: Array[u8, 1]) -> bool:
    if len(a) != len(b):
        return False
    for i in range(len(a)):
        if a[i] != b[i]:
            return False
    return True


def check(path: str, wbits: int) -> Raises[None, OSError]:
    text = Array.fromfile(\"text.txt\", u8)
    print(path, wbits, same(decompress(Array.fromfile(path, u8), wbits), text))


def main() -> Raises[None, OSError]:
    for path in [\"level0.z\", \"level1.z\", \"level6.z\", \"level9.z\", \"fixed.z\"]:
        check(path, 15)
    check(\"level6.z\", 0)
    check(\"level6.z\", 47)
    check(\"raw.deflate\", -15)
    check(\"member.gz\", 31)
    check(\"member.gz\", 47)
    text = Array.fromfile(\"text.txt\", u8)
    print(len(zlib.decompress(Array.fromfile(\"level9.z\", u8), bufsize=16)))
    print(crc32(text), adler32(text))
    print(crc32(text[0:100]), adler32(text[100:], adler32(text[0:100])))
";
    let (output, _) = run("zlib_decompress", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "level0.z 15 True\n\
         level1.z 15 True\n\
         level6.z 15 True\n\
         level9.z 15 True\n\
         fixed.z 15 True\n\
         level6.z 0 True\n\
         level6.z 47 True\n\
         raw.deflate -15 True\n\
         member.gz 31 True\n\
         member.gz 47 True\n\
         11600\n\
         1019181682 1438716371\n\
         2543373900 1438716371\n"
    );
}

/// Corrupt streams, a stream of the wrong container, a window larger than `wbits` allows and a
/// `wbits` Python rejects each raise `OSError` with the kind `INVALID_DATA` and the message of
/// Python's `zlib.error` for the same call.
#[test]
fn corrupt_streams_raise_python_s_messages() {
    let program = "\
from os import ErrorKind
from zlib import decompress


def attempt(path: str, wbits: int) -> Raises[None, OSError]:
    data = Array.fromfile(path, u8)
    try:
        decompress(data, wbits)
        print(\"no error\")
    except OSError as error:
        print(error.kind == ErrorKind.INVALID_DATA, error.strerror)


def main() -> Raises[None, OSError]:
    attempt(\"truncated.z\", 15)
    attempt(\"check.z\", 15)
    attempt(\"block.z\", 15)
    attempt(\"dictionary.z\", 15)
    attempt(\"member.gz\", 15)
    attempt(\"level6.z\", 31)
    attempt(\"level6.z\", 9)
    attempt(\"level6.z\", 7)
";
    let (output, _) = run("zlib_errors", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "True Error -5 while decompressing data: incomplete or truncated stream\n\
         True Error -3 while decompressing data: incorrect data check\n\
         True Error -3 while decompressing data: invalid block type\n\
         True Error 2 while decompressing data\n\
         True Error -3 while decompressing data: incorrect header check\n\
         True Error -3 while decompressing data: incorrect header check\n\
         True Error -3 while decompressing data: invalid window size\n\
         True Error -2 while preparing to decompress data: inconsistent stream state\n"
    );
}

/// The `index`th Python example of the reference's Compression chapter, counting from 0.
pub(super) fn chapter_example(index: usize) -> &'static str {
    let chapter = include_str!("../../../../docs/reference/compression.md");
    let block = chapter
        .split("```python\n")
        .nth(index + 1)
        .unwrap_or_default();
    &block[..block.find("```").unwrap_or_default()]
}

/// The worked example at the top of the reference's Compression chapter, read from the chapter
/// itself, prints what the chapter says it prints and writes the decompressed table.
#[test]
fn the_reference_example_runs() {
    let program = chapter_example(0);
    let (output, directory) = run("zlib_reference", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "11600 bytes, CRC-32 1019181682\n"
    );
    assert_eq!(
        fs::read(directory.join("table.txt")).unwrap(),
        fs::read(directory.join("text.txt")).unwrap()
    );
}

/// A program compresses `text.txt` at every level and in each container and decompresses each
/// stream back to the text. The sizes are within a byte of Python's `zlib.compress` for the
/// same calls (levels 1 and 3 differ by one), and Python's `zlib.decompress` reads every one of these streams back to the text (checked
/// when the test was written; the tests do not run Python). A level or `wbits` Python rejects
/// raises its message.
#[test]
fn streams_are_compressed_at_every_level() {
    let program = "\
from zlib import compress, decompress


def main() -> Raises[None, OSError]:
    text = Array.fromfile(\"text.txt\", u8)
    for level in [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9]:
        stream = compress(text, level)
        back = decompress(stream)
        same = len(back) == len(text)
        for i in range(len(text)):
            if back[i] != text[i]:
                same = False
        print(level, len(stream), same)
    for wbits in [9, -15, 31]:
        stream = compress(text, wbits=wbits)
        print(wbits, len(stream), len(decompress(stream, wbits)))
    print(len(compress(Array.zeros(0, u8))), len(decompress(compress(Array.zeros(0, u8)))))
    for level, wbits in [(10, 15), (6, 7), (6, 16)]:
        try:
            compress(text, level, wbits)
        except OSError as error:
            print(error.strerror)
";
    let (output, _) = run("zlib_compress", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "-1 4381 True\n\
         0 11611 True\n\
         1 4761 True\n\
         2 4691 True\n\
         3 4596 True\n\
         4 4474 True\n\
         5 4383 True\n\
         6 4381 True\n\
         7 4378 True\n\
         8 4378 True\n\
         9 4378 True\n\
         9 3712 11600\n\
         -15 4375 11600\n\
         31 4393 11600\n\
         8 0\n\
         Bad compression level\n\
         Bad compression level\n\
         Bad compression level\n"
    );
}

/// What the compressor makes of zeros, noise, runs, slopes and repeats does not change, to the
/// byte, at six levels and in PNG and TIFF files: a faster search finds the same matches. The
/// checksums are those of Baryon 1.0.0. A change that is meant to give other streams records them
/// again.
#[test]
fn compressed_bytes_stay_the_same() -> io::Result<()> {
    let program = include_str!("../fixtures/zlib/same_bytes.byn");
    let (output, _directory) = run("zlib-same-bytes", program)?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "\
0: 3047159858 3170907770 90023056 2321690581 591451893 2970462743 257815381 2936173986
  files: 4170937749 2440487917
1: 3047159858 1825272651 1879242371 446908624 140713529 2889217547 977657655 2270783401
  files: 109370308 1363906997
2: 3047159858 1197937286 2627858690 4151668787 575836530 3591728559 739838908 202549220
  files: 2542912303 3749036100
3: 3047159858 4191409030 3728460520 2321690581 1971518249 3636559005 3499085784 2544050656
  files: 1977993673 4222227558
4: 3047159858 1260119910 4223761489 4015469031 2489442610 3836950086 1466510139 4022982607
  files: 4108234618 2758158033
5: 3047159858 3584198499 3413627193 1783054294 1873371614 175032834 1121326341 1214269114
  files: 3552822887 2535104279
"
    );
    Ok(())
}

/// A `zlib.decompressobj` fed a stream in pieces of 7, 1000 and 65,535 bytes gives the text
/// back across its calls and `flush`, in each container, and sets `eof` and `unused_data` as
/// Python's does: the three bytes after a gzip member land in `unused_data`.
#[test]
fn streams_are_decompressed_in_pieces() {
    let program = "\
from zlib import decompressobj


def check(path: str, wbits: int, piece: int, extra: int) -> Raises[None, OSError]:
    stream = Array.fromfile(path, u8)
    data = Array.zeros(len(stream) + extra, u8)
    for i in range(len(stream)):
        data[i] = stream[i]
    text = Array.fromfile(\"text.txt\", u8)
    decompressor = decompressobj(wbits)
    same = True
    position = 0
    start = 0
    while start < len(data):
        stop = min(start + piece, len(data))
        output = decompressor.decompress(data[start:stop].copy())
        for i in range(len(output)):
            same = same and position + i < len(text) and output[i] == text[position + i]
        position += len(output)
        start = stop
    rest = decompressor.flush()
    position += len(rest)
    print(path, wbits, piece, same and position == len(text), decompressor.eof, len(decompressor.unused_data))


def main() -> Raises[None, OSError]:
    for piece in [7, 1000, 65535]:
        check(\"level6.z\", 15, piece, 0)
        check(\"member.gz\", 31, piece, 3)
        check(\"raw.deflate\", -15, piece, 0)
        check(\"member.gz\", 47, piece, 0)
";
    let (output, _) = run("zlib_pieces", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    let expected: String = [7, 1000, 65535]
        .map(|piece| {
            format!(
                "level6.z 15 {piece} True True 0\n\
                 member.gz 31 {piece} True True 3\n\
                 raw.deflate -15 {piece} True True 0\n\
                 member.gz 47 {piece} True True 0\n"
            )
        })
        .concat();
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
}

/// `gzip.decompress` reads one member, two members with zero bytes between and after them,
/// and a member whose header holds every optional field, all written by Python, back to the
/// text, and empty input to nothing. `gzip.compress` writes members it reads back, with
/// Python's header bytes: the modification time given, the level's flag and the system 255.
#[test]
fn gzip_files_are_read_and_written() {
    let program = "\
import gzip


def same(data: Array[u8, 1], text: Array[u8, 1]) -> bool:
    if len(data) != len(text):
        return False
    for i in range(len(text)):
        if data[i] != text[i]:
            return False
    return True


def main() -> Raises[None, OSError]:
    text = Array.fromfile(\"text.txt\", u8)
    for path in [\"member.gz\", \"members.gz\", \"fields.gz\"]:
        print(path, same(gzip.decompress(Array.fromfile(path, u8)), text))
    print(len(gzip.decompress(Array.zeros(0, u8))))
    for level in [0, 1, 6, 9]:
        member = gzip.compress(text, level)
        print(level, len(member), same(gzip.decompress(member), text))
    header = gzip.compress(text, mtime=1234567890)
    print([int(header[i]) for i in range(10)])
";
    let (output, _) = run("gzip_files", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "member.gz True\n\
         members.gz True\n\
         fields.gz True\n\
         0\n\
         0 11623 True\n\
         1 4773 True\n\
         6 4393 True\n\
         9 4390 True\n\
         [31, 139, 8, 0, 210, 2, 150, 73, 2, 255]\n"
    );
}

/// Data that is not gzip, a member cut short in its header or its stream, a wrong CRC-32 or
/// length, another method and a corrupt deflate block each raise `OSError` with the kind
/// `INVALID_DATA` and the message Python's `gzip.decompress` gives, from `BadGzipFile`,
/// `EOFError` or `zlib.error`.
#[test]
fn corrupt_gzip_files_raise_python_s_messages() {
    let program = "\
from os import ErrorKind
import gzip


def attempt(data: Array[u8, 1]) -> Raises[None, OSError]:
    try:
        gzip.decompress(data)
        print(\"no error\")
    except OSError as error:
        print(error.kind == ErrorKind.INVALID_DATA, error.strerror)


def changed(position: int, value: int) -> Raises[Array[u8, 1], OSError]:
    data = Array.fromfile(\"member.gz\", u8)
    data[position] = u8(value)
    return data


def main() -> Raises[None, OSError]:
    member = Array.fromfile(\"member.gz\", u8)
    other = Array.zeros(4, u8)
    other[0] = u8(80)
    other[1] = u8(75)
    attempt(other)
    attempt(member[0:1].copy())
    attempt(member[0:6].copy())
    attempt(member[0 : len(member) - 3].copy())
    attempt(changed(len(member) - 8, int(member[len(member) - 8]) ^ 1))
    attempt(changed(len(member) - 1, int(member[len(member) - 1]) ^ 1))
    attempt(changed(2, 7))
    attempt(changed(10, int(member[10]) | 6))
";
    let (output, _) = run("gzip_errors", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "True Not a gzipped file (b'PK')\n\
         True Not a gzipped file (b'\\x1f')\n\
         True Compressed file ended before the end-of-stream marker was reached\n\
         True Compressed file ended before the end-of-stream marker was reached\n\
         True CRC check failed\n\
         True Incorrect length of data produced\n\
         True Unknown compression method\n\
         True Error -3 while decompressing data: invalid block type\n"
    );
}

/// The chapter's `zlib.decompressobj` and `gzip` examples print what the chapter says they
/// print, and the gzip file the second writes decompresses to the table it was written from.
#[test]
fn the_reference_s_streaming_and_gzip_examples_run() {
    let (output, _) = run("zlib_pieces_reference", chapter_example(2)).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "11600 True\n");
    let (output, _) = run("gzip_reference", chapter_example(3)).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "11600 bytes from 4390\n"
    );
}
