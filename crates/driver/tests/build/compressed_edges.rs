//! Compressed files at the edge of their formats read as Python reads them (Neon's issues
//! #1241, #1270, #1271, #1283, #1299, #1300, #1301 and #1302): gzip headers longer than a block,
//! zero padding only after a member, text files refused once closed, Zstandard frames past the
//! format's limits refused as damaged, and a negative `bufsize` refused.
use super::{baryon_build, package, panic_report, stderr};
use std::fmt::Write as _;
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it in its own directory and returns what it
/// printed, checking that it wrote nothing to standard error.
fn printed(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// `gzip.open` reads a file name of 70,000 bytes, a comment of 140,000 and an extra field of
/// 65,000, which run past its first 64 KiB block (roadmap 1.9.926); it skips 70,000 zero bytes
/// between two members but refuses zeros before the first (roadmap 1.9.925); and gzip and lzma
/// text files raise `ValueError` once closed, even with a line already decoded (roadmap
/// 1.9.930).
#[test]
fn gzip_headers_padding_and_closed_text_files_read_as_in_python() {
    assert_eq!(
        printed("edge-gzip", GZIP).unwrap(),
        "lead.gz Not a gzipped file (b'\\x00\\x00')\n\
         padded.gz 24\n\
         name.gz 12\n\
         comment.gz 12\n\
         extra.gz 12\n\
         lines.gz 4 I/O operation on closed file\n\
         lines.xz 4 I/O operation on closed file\n"
    );
}

/// The program of [`gzip_headers_padding_and_closed_text_files_read_as_in_python`].
const GZIP: &str = r#"import gzip
import lzma


def joined(parts: list[Array[u8, 1]]) -> Array[u8, 1]:
    total = 0
    for part in parts:
        total += len(part)
    out = Array.zeros(total, u8)
    position = 0
    for part in parts:
        out[position : position + len(part)] = part
        position += len(part)
    return out


def filled(count: int, value: int) -> Array[u8, 1]:
    out = Array.zeros(count, u8)
    for i in range(count):
        out[i] = u8(value)
    return out


def member(data: Array[u8, 1], flag: int, field: Array[u8, 1]) -> Raises[Array[u8, 1], OSError]:
    body = gzip.compress(data)
    head = body[:10].copy()
    head[3] = u8(flag)
    return joined([head, field.copy(), body[10:].copy()])


def opened(name: str, file: Array[u8, 1]) -> Raises[None, ValueError]:
    try:
        file.tofile(name)
        with gzip.open(name) as f:
            print(name, len(f.read()))
    except OSError as error:
        print(name, error.strerror)


def main() -> Raises[None, OSError | ValueError]:
    data = "hello world\n".encode()
    end = Array.zeros(1, u8)
    opened("lead.gz", joined([Array.zeros(2, u8), gzip.compress(data)]))
    padding = Array.zeros(70000, u8)
    opened("padded.gz", joined([gzip.compress(data), padding, gzip.compress(data)]))
    opened("name.gz", member(data, 8, joined([filled(70000, 110), end.copy()])))
    opened("comment.gz", member(data, 16, joined([filled(140000, 99), end])))
    extra = filled(65002, 101)
    extra[0] = u8(0xE8)
    extra[1] = u8(0xFD)
    opened("extra.gz", member(data, 4, extra))
    with gzip.open("lines.gz", "wt") as w:
        w.write("one\ntwo\n")
    f = gzip.open("lines.gz", "rt")
    first = f.readline()
    f.close()
    try:
        print("lines.gz", len(first), f.readline())
    except ValueError as error:
        print("lines.gz", len(first), error.message)
    with lzma.open("lines.xz", "wt") as x:
        x.write("one\ntwo\n")
    g = lzma.open("lines.xz", "rt")
    second = g.readline()
    g.close()
    try:
        print("lines.xz", len(second), g.readline())
    except ValueError as error:
        print("lines.xz", len(second), error.message)
"#;

/// A gzip file of 40,000 members, half of them empty and half holding one byte, reads back in one
/// pass, by `gzip.decompress` and by `gzip.open` (issue #3703, roadmap 1.9.2267). `decompress` copied
/// the bytes after each member, so its time grew with the square of their number: 14 seconds for
/// half as many, optimized.
#[test]
fn a_gzip_file_of_many_small_members_reads_in_one_pass() {
    let program = r#"
import gzip


def main() -> Raises[None, OSError | ValueError]:
    empty = gzip.compress(Array.zeros(0, u8))
    one = gzip.compress(Array.fill(1, u8(7)))
    pair = len(empty) + len(one)
    data = Array.zeros(20000 * pair, u8)
    for i in range(20000):
        data[i * pair : i * pair + len(empty)] = empty
        data[i * pair + len(empty) : (i + 1) * pair] = one
    out = gzip.decompress(data)
    print(len(out), out.min(), out.max())
    data[: 1000 * pair].copy().tofile("many.gz")
    with gzip.open("many.gz") as file:
        print(len(file.read(700)), len(file.read()))
"#;
    assert_eq!(
        printed("edge-gzip-members", program).unwrap(),
        "20000 7 7\n700 300\n"
    );
}

/// Zstandard frames that break the format's limits are refused as Python refuses them: a
/// content size with its top bit set or near `i64::MAX` (roadmap 1.9.991), a block that
/// regenerates more than 128 KiB or more than its window, from sequences, RLE literals or
/// Huffman literals (roadmap 1.9.943), a window of 240 MiB (roadmap 1.9.944), and four Huffman
/// streams holding five literals (roadmap 1.9.945).
#[test]
fn zstandard_frames_past_the_format_limits_are_refused() {
    let corrupt = "Unable to decompress Zstandard data: Data corruption detected";
    let memory = "Unable to decompress Zstandard data: Frame requires too much memory for decoding";
    let mut expected = String::new();
    for (name, message) in [
        ("size-top-bit", corrupt),
        ("size-near-max", corrupt),
        ("sequences-256k", corrupt),
        ("rle-1m", corrupt),
        ("huffman-128k", corrupt),
        ("window-240m", memory),
        ("four-streams-5", corrupt),
    ] {
        let _ = writeln!(expected, "{name} {message}");
    }
    assert_eq!(printed("edge-zstd", ZSTD).unwrap(), expected);
}

/// The program of [`zstandard_frames_past_the_format_limits_are_refused`]; the frames are
/// Neon's.
const ZSTD: &str = r#"from compression import zstd


def frame(xs: list[int]) -> Array[u8, 1]:
    out = Array.zeros(len(xs), u8)
    for i in range(len(xs)):
        out[i] = u8(xs[i])
    return out


def huffman_128k() -> Array[u8, 1]:
    share = 4097
    size = 8 + 4 * share
    literals = 2 | (3 << 2) | (131073 << 4) | (size << 22)
    payload = 5 + size + 1
    block = (payload << 3) | 5
    start = [0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x88, block & 0xFF, (block >> 8) & 0xFF, block >> 16]
    out = Array.zeros(9 + payload, u8)
    out[:9] = frame(start)
    for k in range(5):
        out[9 + k] = u8((literals >> (8 * k)) & 0xFF)
    out[14] = u8(129)
    out[15] = u8(0x11)
    for k in range(3):
        out[16 + 2 * k] = u8(share & 0xFF)
        out[17 + 2 * k] = u8(share >> 8)
    for k in range(4):
        out[22 + (k + 1) * share - 1] = u8(2 if k == 0 else 1)
    return out


def refused(name: str, data: Array[u8, 1]) -> None:
    try:
        print(name, len(zstd.decompress(data)))
    except OSError as error:
        print(name, error.strerror)


def main() -> None:
    top = [0x28, 0xB5, 0x2F, 0xFD, 0xC0, 0x00, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x11, 0, 0, 0x68, 0x69]
    refused("size-top-bit", frame(top))
    near = [
        0x28, 0xB5, 0x2F, 0xFD, 0x20, 0x01, 0x09, 0x00, 0x00, 0x61,
        0x28, 0xB5, 0x2F, 0xFD, 0xC0, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        0x7F, 0x09, 0x00, 0x00, 0x62,
    ]
    refused("size-near-max", frame(near))
    sequences = [
        0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x88, 0x95, 0x00, 0x00, 0x4D, 0x00, 0x00, 0x41,
        0x04, 0x54, 0x01, 0x00, 0x34, 0, 0, 0, 0, 0, 0, 0, 0, 0x01,
    ]
    refused("sequences-256k", frame(sequences))
    rle = [0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x00, 0x2D, 0x00, 0x00, 0xFD, 0xFF, 0xFF, 0x41, 0x00]
    refused("rle-1m", frame(rle))
    refused("huffman-128k", huffman_128k())
    refused("window-240m", frame([0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x8F, 0x01, 0x00, 0x00]))
    head = 2 | (1 << 2) | (5 << 4) | (12 << 14)
    four = [
        0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x00, 0x85, 0x00, 0x00,
        head & 0xFF, (head >> 8) & 0xFF, head >> 16, 128, 0x10, 1, 0, 1, 0, 1, 0, 1, 1, 1, 1, 0,
    ]
    refused("four-streams-5", frame(four))
"#;

/// `zlib.decompress` with a negative `bufsize` panics with the message of Python's
/// `ValueError`, where it read on with a buffer of 64 bytes (roadmap 1.9.946).
#[test]
fn a_negative_bufsize_is_refused() {
    let program = "\
import zlib


def main() -> Raises[None, OSError]:
    data = zlib.compress(\"hi\".encode())
    print(len(zlib.decompress(data, bufsize=-1)))
";
    let directory = package("edge-bufsize", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran).lines().next(),
        Some("panic: assertion failed: bufsize must be non-negative")
    );
}
