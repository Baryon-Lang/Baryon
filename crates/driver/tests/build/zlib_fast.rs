//! The fast paths of `zlib`'s decoder and checksum (roadmap 3.27.13), built and run: the hot
//! loop that decodes most of each deflate block, the output buffer sized from a gzip member's
//! trailer, and the CRC-32 that folds in 8 bytes at a time give the same bytes and checksums as
//! the plain versions they speed up, on every path into them. So does the decoder's table of codes
//! (roadmap 3.27.17), whatever their lengths.

use super::{baryon_build, package};
use std::process::Command;

/// A program checks `zlib.crc32` against a CRC-32 worked out a bit at a time, for every start
/// from 0 to 8 and length from 0 to 40 and for 300,000 bytes, and decompresses those bytes,
/// compressed at levels 1, 6 and 9, by each path: a gzip member whose trailer sizes the output
/// (`decompress(stream, 31)`), the same member with bytes after it, so the size it guesses is
/// wrong and the buffer grows, a raw stream whose buffer starts small and grows, and a
/// `decompressobj` fed three pieces. Every path gives the bytes back.
#[test]
fn fast_paths_give_the_same_bytes() {
    let program = "\
import zlib


def bitwise_crc32(data: Array[u8, 1], start: int, stop: int) -> int:
    c = 0xFFFFFFFF
    for i in range(start, stop):
        c = c ^ int(data[i])
        for _ in range(8):
            if c & 1 == 1:
                c = 0xEDB88320 ^ (c >> 1)
            else:
                c = c >> 1
    return c ^ 0xFFFFFFFF


def same(a: Array[u8, 1], b: Array[u8, 1]) -> bool:
    if len(a) != len(b):
        return False
    for i in range(len(a)):
        if a[i] != b[i]:
            return False
    return True


def main() -> Raises[None, OSError]:
    data = Array.zeros(300000, u8)
    state = 12345
    for i in range(len(data)):
        state = (state * 1103515245 + 12345) & 0x7FFFFFFF
        if (state >> 16) % 4 == 0:
            data[i] = u8((state >> 8) & 255)
        else:
            data[i] = u8(97 + (i // 7) % 5)
    crc_same = True
    for start in range(9):
        for size in range(41):
            part = data[start : start + size].copy()
            if zlib.crc32(part) != bitwise_crc32(data, start, start + size):
                crc_same = False
    whole = zlib.crc32(data) == bitwise_crc32(data, 0, len(data))
    continued = zlib.crc32(data[1:].copy(), zlib.crc32(data[0:1].copy(), 7))
    print(\"crc32\", crc_same, whole, zlib.crc32(data, 7) == continued)
    for level in [1, 6, 9]:
        stream = zlib.compress(data, level, 31)
        trailing = Array.zeros(len(stream) + 5, u8)
        trailing[0 : len(stream)] = stream[0 : len(stream)]
        raw = zlib.compress(data, level, -15)
        pieces = zlib.decompressobj(31)
        third = len(stream) // 3
        first = pieces.decompress(stream[0:third].copy())
        second = pieces.decompress(stream[third : 2 * third].copy())
        last = pieces.decompress(stream[2 * third :].copy())
        joined = Array.zeros(len(first) + len(second) + len(last), u8)
        joined[0 : len(first)] = first[0 : len(first)]
        joined[len(first) : len(first) + len(second)] = second[0 : len(second)]
        joined[len(first) + len(second) :] = last[0 : len(last)]
        print(
            level,
            same(zlib.decompress(stream, 31), data),
            same(zlib.decompress(trailing, 31), data),
            same(zlib.decompress(raw, -15), data),
            same(joined, data),
            pieces.eof,
        )
";
    let directory = package("zlib_fast", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable)
        .current_dir(&directory)
        .output()
        .unwrap();
    assert!(run.status.success(), "{run:?}");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "crc32 True True True\n\
         1 True True True True True\n\
         6 True True True True True\n\
         9 True True True True True\n"
    );
}

/// The internal `first_bytes`, which readers of picture files use, gives exactly the first bytes
/// of a stream, however many are asked for: of a stored block, a block of each kind of code, and a
/// long run of one byte. A program cannot import it, so the test copies `zlib`'s internal files.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn a_limit_gives_exactly_the_first_bytes() -> std::io::Result<()> {
    let program = "\
from zlib import compress, decompress
from zlib_streams import first_bytes


def main() -> Raises[None, OSError]:
    text = Array.zeros(700, u8)
    for i in range(700):
        text[i] = u8(97 + (i * i // 11) % 23) if i < 400 else u8(7)
    wrong = 0
    checked = 0
    for level in [0, 1, 9]:
        for length in [0, 1, 20, 700]:
            stream = compress(text[:length].copy(), level)
            for size in range(length + 300):
                found, error = first_bytes(stream, size)
                checked += 1
                if error != 0 or len(found) != min(size, length):
                    wrong += 1
                    continue
                for i in range(len(found)):
                    if found[i] != text[i]:
                        wrong += 1
    print(checked, \"limits\", wrong, \"wrong\")
    stream = compress(text)
    print(first_bytes(stream[:20].copy(), 700)[1], first_bytes(text, 9)[1])
    stream[len(stream) - 1] ^= u8(1)
    print(first_bytes(stream, 700)[1], first_bytes(stream, 699)[1], first_bytes(stream, 701)[1])
";
    let directory = package(
        "zlib-limit",
        &[
            ("main.byn", program),
            (
                "zlib_streams.byn",
                include_str!("../../library/zlib_streams.byn"),
            ),
            (
                "zlib_inflate.byn",
                include_str!("../../library/zlib_inflate.byn"),
            ),
            (
                "zlib_tables.byn",
                include_str!("../../library/zlib_tables.byn"),
            ),
        ],
    )?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", super::stderr(&output));
    let ran = super::program_command(&program).output()?;
    assert_eq!(super::stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "5763 limits 0 wrong\n1 13\n16 0 16\n"
    );
    Ok(())
}

/// Streams that lead the decoder into each of its ways give back what was compressed: codes of 11
/// bits or fewer, which its first table holds and up to three literals of which one entry holds,
/// longer ones, which need a second table, matches that overlap themselves at every distance from 1
/// to 20, and matches from as far back as they reach. The checksums of 1,300,000 bytes, which are
/// worked out in pieces, are those of the same bytes taken 100,000 at a time.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn codes_of_every_length_are_decoded() -> std::io::Result<()> {
    let program = "\
from zlib import adler32, compress, crc32, decompress


def differs(a: Array[u8, 1], b: Array[u8, 1]) -> int:
    if len(a) != len(b):
        return -1
    count = 0
    for i in range(len(a)):
        if a[i] != b[i]:
            count += 1
    return count


def main() -> Raises[None, OSError]:
    state = 12345
    # Each byte half as likely as the one before, or nearly: codes from 1 bit to 15.
    for steep in [2, 3, 6]:
        data = Array.zeros(90000, u8)
        for i in range(len(data)):
            state = (state * 1103515245 + 12345) & 0x7FFFFFFF
            byte = 0
            left = state >> 6
            while left % steep == 0 and byte < 24:
                byte += 1
                left = left // steep
            data[i] = u8(byte * 9)
        for level in [1, 6]:
            print(steep, level, differs(decompress(compress(data, level)), data), end=\"  \")
    print()
    overlapping = Array.zeros(20 * 700, u8)
    for period in range(1, 21):
        for i in range(700):
            overlapping[(period - 1) * 700 + i] = u8((i % period * 37 + period) & 255)
    print(differs(decompress(compress(overlapping)), overlapping))
    far = Array.zeros(1300000, u8)
    for i in range(len(far)):
        state = (state * 1103515245 + 12345) & 0x7FFFFFFF
        far[i] = u8((state >> 16) & 255) if i < 32506 or i % 40000 < 9 else far[i - 32506]
    print(differs(decompress(compress(far)), far))
    crc = 7
    adler = 7
    for start in range(0, len(far), 100000):
        crc = crc32(far[start : start + 100000].copy(), crc)
        adler = adler32(far[start : start + 100000].copy(), adler)
    print(crc32(far, 7) == crc, adler32(far, 7) == adler)
";
    let directory = package("zlib-codes", &[("main.byn", program)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", super::stderr(&output));
    let ran = super::program_command(&program).output()?;
    assert_eq!(super::stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "2 1 0  2 6 0  3 1 0  3 6 0  6 1 0  6 6 0  \n0\n0\nTrue True\n"
    );
    Ok(())
}

/// A table of one code, one bit long, leaves the other bit without a meaning. Streams that hold it
/// are refused with zlib's messages: a distance that no code stands for after 41 bytes of output,
/// and a block whose only code is the one that ends it.
#[test]
fn bits_that_start_no_code_are_an_error() -> std::io::Result<()> {
    let program = "\
from zlib import decompress


def main() -> Raises[None, ValueError]:
    for text in [
        \"789c0de0010900000080206cf3ffa91200000000e0\",
        \"789c05e001090000008020fc7f2d01\",
    ]:
        stream = Array.zeros(80, u8)  # the rest are zeros
        for i in range(len(text) // 2):
            stream[i] = u8(int(text[2 * i : 2 * i + 2], 16))
        try:
            print(len(decompress(stream)))
        except OSError as e:
            print(e)
";
    let directory = package("zlib-no-code", &[("main.byn", program)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", super::stderr(&output));
    let ran = super::program_command(&program).output()?;
    assert_eq!(super::stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "Error -3 while decompressing data: invalid distance code\n\
         Error -3 while decompressing data: invalid literal/length code\n"
    );
    Ok(())
}
