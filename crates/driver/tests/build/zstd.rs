//! The `compression.zstd` module (roadmap 3.27.7, decision 0049), built and run:
//! `decompress` reads the frames Python 3.14's `compression.zstd` wrote, one or several, with
//! and without a content size and a checksum, and a frame Python refuses raises `OSError` with
//! the kind `INVALID_DATA` and the message Python's `ZstdError` carries.
//!
//! The frames in `tests/fixtures/zstd` were written by Python; its `README.md` says how. The
//! table they hold is `tests/fixtures/zlib/text.txt`.

use super::zlib::chapter_example;
use super::{Scratch, baryon_build, package};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name` with Python's frames and the table beside it, runs
/// it there, and returns what it printed and the package's directory, which is removed when it
/// is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures"));
    for entry in fs::read_dir(fixtures.join("zstd"))? {
        let path = entry?.path();
        if let Some(file) = path.file_name() {
            fs::copy(&path, directory.join(file))?;
        }
    }
    fs::copy(fixtures.join("zlib/text.txt"), directory.join("text.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    Ok((run, directory))
}

/// Frames at levels 3, 19 and -5, a frame with a checksum, one with no content size, and two
/// frames around a skippable frame each decompress to the table, or to forty copies of it,
/// with the CRC-32 Python's `zlib.crc32` gives.
#[test]
fn python_frames_are_decompressed() {
    let program = "\
from compression import zstd
from zlib import crc32


def main() -> Raises[None, OSError]:
    for path in [\"level3.zst\", \"level19.zst\", \"fast.zst\", \"checked.zst\", \"unsized.zst\", \"frames.zst\"]:
        data = zstd.decompress(Array.fromfile(path, u8))
        print(path, len(data), crc32(data))
";
    let (output, _) = run("zstd_frames", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "level3.zst 11600 1019181682\n\
         level19.zst 11600 1019181682\n\
         fast.zst 11600 1019181682\n\
         checked.zst 464000 787520434\n\
         unsized.zst 464000 787520434\n\
         frames.zst 11600 1019181682\n"
    );
}

/// The frames Python refuses, and empty input, raise `OSError` with the kind `INVALID_DATA`
/// and the message of Python's `ZstdError` for the same call.
#[test]
fn refused_frames_raise_python_s_messages() {
    let program = "\
from compression.zstd import decompress
from os import ErrorKind


def attempt(data: Array[u8, 1]) -> Raises[None, OSError]:
    try:
        decompress(data)
        print(\"no error\")
    except OSError as error:
        print(error.kind == ErrorKind.INVALID_DATA, error.strerror)


def main() -> Raises[None, OSError]:
    attempt(Array.zeros(0, u8))
    for path in [\"checksum.zst\", \"truncated.zst\", \"junk.zst\", \"dictionary.zst\", \"reserved.zst\", \"window.zst\", \"weights.zst\"]:
        attempt(Array.fromfile(path, u8))
";
    let (output, _) = run("zstd_errors", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "True Compressed data ended before the end-of-stream marker was reached\n\
         True Unable to decompress Zstandard data: Restored data doesn't match checksum\n\
         True Compressed data ended before the end-of-stream marker was reached\n\
         True Unable to decompress Zstandard data: Unknown frame descriptor\n\
         True Unable to decompress Zstandard data: Dictionary mismatch\n\
         True Unable to decompress Zstandard data: Unsupported frame parameter\n\
         True Unable to decompress Zstandard data: Frame requires too much memory for decoding\n\
         True Unable to decompress Zstandard data: Data corruption detected\n"
    );
}

/// The Compression chapter's Zstandard example prints what the chapter says it prints.
#[test]
fn the_reference_s_zstd_example_runs() {
    let (output, _) = run("zstd_reference", chapter_example(6)).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "11600 bytes, CRC-32 1019181682\n"
    );
}

/// `compression.zstd.compress` writes frames that `decompress` reads back to the table at each
/// level, from a negative level to 19, and to nothing from empty input; the sizes are Baryon's
/// own (decision 0049). Python 3.14's `compression.zstd.decompress` reads every one of these
/// frames back to the table (checked when the test was written; the tests do not run Python).
/// A level outside -131072 to 22 raises `ValueError` with Python's message.
#[test]
fn frames_are_compressed_at_every_level() {
    let program = "\
from compression import zstd


def same(data: Array[u8, 1], text: Array[u8, 1]) -> bool:
    if len(data) != len(text):
        return False
    for i in range(len(text)):
        if data[i] != text[i]:
            return False
    return True


def main() -> Raises[None, OSError | ValueError]:
    text = Array.fromfile(\"text.txt\", u8)
    for level in [-5, 1, 3, 9, 19]:
        frame = zstd.compress(text, level)
        print(level, len(frame), same(zstd.decompress(frame), text))
    many = Array.zeros(40 * len(text), u8)
    for i in range(len(many)):
        many[i] = text[i % len(text)]
    print(len(zstd.compress(many)), same(zstd.decompress(zstd.compress(many)), many))
    print(len(zstd.decompress(zstd.compress(Array.zeros(0, u8)))))
    for level in [23, -131073]:
        try:
            zstd.compress(text, level)
        except ValueError as error:
            print(error.message)
";
    let (output, _) = run("zstd_compress", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "-5 4436 True\n\
         1 4399 True\n\
         3 4379 True\n\
         9 4377 True\n\
         19 4376 True\n\
         4439 True\n\
         0\n\
         illegal compression level 23; the valid range is [-131072, 22]\n\
         illegal compression level -131073; the valid range is [-131072, 22]\n"
    );
}

/// Frames whose sequences read on past the start of their bit stream are refused as soon as
/// they do, and a block may not give more than 128 KiB (Neon's issue #1292): the 21-byte frame
/// of 98,047 sequences ran for seconds and asked for a gigabyte, and the 18-byte one of 100
/// copied megabytes, before either was refused.
#[test]
fn sequences_past_their_stream_are_refused_at_once() {
    let program = "\
from compression.zstd import decompress
from os import ErrorKind


def frame(values: list[int]) -> Array[u8, 1]:
    data = Array.zeros(len(values), u8)
    for i in range(len(values)):
        data[i] = u8(values[i])
    return data


def attempt(data: Array[u8, 1]) -> Raises[None, OSError]:
    try:
        decompress(data)
        print(\"no error\")
    except OSError as error:
        print(error.kind == ErrorKind.INVALID_DATA, error.strerror)


def main() -> Raises[None, OSError]:
    # The magic number, a frame header, a block header, literals, a sequence count, then
    # tables of one symbol each and a one-byte bit stream.
    attempt(frame([
        0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x88, 0x65, 0x00, 0x00, 0x0D, 0x00, 0x20, 0x41,
        0xFF, 0xFF, 0xFF, 0x54, 0x01, 0x00, 0x34, 0x01,
    ]))
    attempt(frame([
        0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x88, 0x4D, 0x00, 0x00, 0x45, 0x06, 0x41, 0x64,
        0x54, 0x01, 0x00, 0x34, 0x01,
    ]))
";
    let (output, _) = run("zstd_sequences", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "True Unable to decompress Zstandard data: Data corruption detected\n\
         True Unable to decompress Zstandard data: Data corruption detected\n"
    );
}

/// A frame of 9 bytes that claims 128 MiB and ends asks for no room for them (Neon's issue
/// #1788): on Linux it is refused under a limit of 100 MB of memory, which stopped the program
/// before.
#[test]
fn a_frame_cut_short_asks_for_little_memory() -> io::Result<()> {
    let program = "\
from compression.zstd import decompress


def main() -> None:
    try:
        print(len(decompress(Array.fromfile(\"cut.zst\", u8))))
    except OSError as error:
        print(error.strerror)
";
    let directory = package("zstd-cut-short", &[("main.byn", program)])?;
    fs::write(directory.join("cut.zst"), b"\x28\xb5\x2f\xfd\xa0\0\0\0\x08")?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let limit = if cfg!(target_os = "linux") {
        "ulimit -v 100000 && "
    } else {
        ""
    };
    let ran = Command::new("sh")
        .arg("-c")
        .arg(format!("{limit}exec \"$0\""))
        .arg(&executable)
        .current_dir(&*directory)
        .output()?;
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "Compressed data ended before the end-of-stream marker was reached\n",
        "{ran:?}"
    );
    Ok(())
}
