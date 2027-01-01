//! The image library's TIFF reader and writer (roadmap 4.6.13.1, 4.6.13.2 and 4.6.13.5),
//! built and run. A program cannot import their files, so each test puts copies of them beside the
//! program.
//!
//! The TIFF files and what they were made from are in `tests/fixtures/tiff`; its `README.md` says
//! how they were made.

use super::jpeg::DECODER;
use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;

/// What the program prints when every picture is what its file was made from.
const EXPECTED: &str = "\
257 pictures agree
jpeg strips: 37 50 3 True
jpeg tiles: 37 50 3 True
jpeg halved: 37 50 3 True
jpeg halved-across: 37 50 3 True
jpeg rgb: 37 50 3 True
jpeg apart: 37 50 3 True
jpeg grey: 37 50 1 True
jpeg libtiff: 37 50 3 True
jpeg libtiff-grey: 37 50 1 True
empty: TIFF file: the first bytes are not TIFF's
not-tiff: TIFF file: the first bytes are not TIFF's
header-only: TIFF file: a page starts outside the file
no-pages: TIFF file: it has no pages
cut-in-tags: TIFF file: it ends inside a page's tags
circle: TIFF file: its pages go round in a circle
big-header: TIFF file: its BigTIFF header is damaged
big-far-page: TIFF file: a page starts outside the file
no-width: TIFF file: a page's width or height is missing or 0
zero-height: TIFF file: a page's width or height is missing or 0
past-limit: TIFF file: it is 13378 by 13378, more than the limit of 178956970 pixels
huge: TIFF file: it is 4294967295 by 4294967295, more than the limit of 178956970 pixels
many-channels: TIFF file: its samples take more than the limit of 2863311520 bytes
large-tile: TIFF file: its samples take more than the limit of 2863311520 bytes
zero-tile: TIFF file: the size of its strips or tiles is damaged
far-width: TIFF file: its tag 256 is longer than the file
outside-tag: TIFF file: its tag 258 is outside the file
text-width: TIFF file: its tag 256 is not a whole number
mixed-sizes: TIFF file: channels of different sizes are not supported
24-bits: TIFF file: whole numbers of 24 bits are not supported
12-bit-predictor: TIFF file: differences between samples of 12 bits are not supported
large-32-bits: TIFF file: some of its whole numbers of 32 bits have no equal in 32-bit floats, which a picture has
signed-64: TIFF file: whole numbers with a sign of 64 bits are not supported
signed-alpha: TIFF file: alpha in whole numbers of 32 bits or with a sign is not supported
complex: TIFF file: complex numbers are not supported
fine-doubles: 4 5 1 32 3130142729
long-doubles: TIFF file: some of its floats of 64 bits have no equal in 32-bit floats, which a picture has
large-doubles: TIFF file: some of its floats of 64 bits have no equal in 32-bit floats, which a picture has
no-meaning: TIFF file: it does not say what its samples stand for
meaning-4: TIFF file: transparency masks are not supported
meaning-5: TIFF file: ink colours (CMYK) are not supported
meaning-6: TIFF file: YCbCr colours without JPEG compression are not supported
meaning-8: TIFF file: CIE Lab colours are not supported
meaning-32803: TIFF file: a camera's raw samples (DNG) are not supported
meaning-32844: TIFF file: colours of kind 32844 are not supported
two-channel-rgb: TIFF file: an RGB page has fewer than 3 channels
white-floats: TIFF file: 0 as white is not supported for floats, 32 bits and numbers with a sign
deep-palette: TIFF file: a colour map with more than 256 colours is not supported
no-palette: TIFF file: its colour map is missing or damaged
large-colour: TIFF file: its colour map is missing or damaged
compression-2: TIFF file: fax compression is for pages of one channel of 1 bit
compression-6: TIFF file: the JPEG compression of before 1995 is not supported
compression-7: JPEG file: the first bytes are not JPEG's marker
compression-34712: TIFF file: JPEG 2000 compression is not supported
compression-34925: TIFF file: LZMA compression is not supported
compression-50000: TIFF file: its image data is damaged: Unable to decompress Zstandard data: Unknown frame descriptor
compression-50001: TIFF file: WebP compression is not supported
compression-50002: TIFF file: JPEG XL compression is not supported
compression-9: TIFF file: compression 9 is not supported
predictor-4: TIFF file: predictor 4 is not supported
float-predictor: TIFF file: a predictor for the other kind of number is not supported
bit-predictor: TIFF file: differences between samples of 4 bits are not supported
arrangement: TIFF file: its arrangement of channels is damaged
no-strips: TIFF file: some of its strips or tiles are missing
few-strips: TIFF file: some of its strips or tiles are missing
lost-counts: TIFF file: the sizes of its strips or tiles are missing
outside-strip: TIFF file: a strip or tile is outside the file
long-strip: TIFF file: a strip or tile is outside the file
short-strip: TIFF file: its image data is cut short
uneven-tile: TIFF file: tiles that do not start at a whole byte are not supported
short-deflate: TIFF file: its image data is cut short
cut-deflate: TIFF file: its image data is damaged: Error -5 while decompressing data: incomplete or truncated stream
bad-deflate: TIFF file: its image data is damaged: Error -3 while decompressing data: invalid block type
short-packbits: TIFF file: its image data is cut short
short-lzw: TIFF file: its image data is cut short
fax-cut: TIFF file: its image data is cut short
fax-early-end: TIFF file: its image data is cut short
fax-early-end-marks: TIFF file: its image data is cut short
fax-no-code: TIFF file: its image data is damaged: a code that does not exist
fax-long-run: TIFF file: its image data is damaged: a code that does not exist
fax-far-change: TIFF file: its image data is damaged: a code that does not exist
fax-uncompressed: TIFF file: fax compression with parts left uncompressed is not supported
fax-extension: TIFF file: its image data is damaged: a code that does not exist
fax-no-mark: TIFF file: its image data is damaged: a code that does not exist
fax-in-bytes: TIFF file: fax compression is for pages of one channel of 1 bit
old-lzw: TIFF file: its image data uses the LZW of before TIFF 5.0, which is not supported
bad-lzw: TIFF file: its image data is damaged: a code that does not exist
long-zstd: TIFF file: a strip or tile holds more than its size
short-zstd: TIFF file: its image data is cut short
cut-zstd: TIFF file: a strip or tile holds more than its size
small-jpeg: JPEG file: it has another size than its strip or tile
cut-jpeg: JPEG file: it ends inside a segment
grey-in-jpeg: JPEG file: it has another size than its strip or tile
deep-jpeg: TIFF file: JPEG compression of samples of 16 bits is not supported
ycbcr-apart: TIFF file: YCbCr colours with each channel apart are not supported
fine-orientation: 4 5 3 8 2968289262
of 200 cuts 0 still give a picture, and 450 changes
fine-trailing-bytes: 4 5 3 8 2968289262
";

/// What the program that writes files prints.
const WRITTEN: &str = "\
2056 files hold what they were made from, and 0 do not
240 more
60 pages of 60 in one file
";

/// The library's files that read a TIFF file, by name, with the internal files of `zlib` and
/// `compression.zstd` they use. `DECODER` holds those for JPEG data.
const READER: [(&str, &str); 15] = [
    ("tiff_read.byn", include_str!("../../library/tiff_read.byn")),
    (
        "tiff_codes.byn",
        include_str!("../../library/tiff_codes.byn"),
    ),
    (
        "tiff_kinds.byn",
        include_str!("../../library/tiff_kinds.byn"),
    ),
    (
        "tiff_numbers.byn",
        include_str!("../../library/tiff_numbers.byn"),
    ),
    ("tiff_fax.byn", include_str!("../../library/tiff_fax.byn")),
    ("tiff_jpeg.byn", include_str!("../../library/tiff_jpeg.byn")),
    (
        "zstd_decoder.byn",
        include_str!("../../library/zstd_decoder.byn"),
    ),
    (
        "zstd_literals.byn",
        include_str!("../../library/zstd_literals.byn"),
    ),
    (
        "zstd_tables.byn",
        include_str!("../../library/zstd_tables.byn"),
    ),
    (
        "zstd_xxh64.byn",
        include_str!("../../library/zstd_xxh64.byn"),
    ),
    (
        "tiff_samples.byn",
        include_str!("../../library/tiff_samples.byn"),
    ),
    (
        "half_floats.byn",
        include_str!("../../library/half_floats.byn"),
    ),
    (
        "zlib_streams.byn",
        include_str!("../../library/zlib_streams.byn"),
    ),
    (
        "zlib_tables.byn",
        include_str!("../../library/zlib_tables.byn"),
    ),
    (
        "zlib_inflate.byn",
        include_str!("../../library/zlib_inflate.byn"),
    ),
];

/// The files that write one, beyond the reader's.
const WRITER: [(&str, &str); 5] = [
    (
        "tiff_write.byn",
        include_str!("../../library/tiff_write.byn"),
    ),
    (
        "tiff_encode.byn",
        include_str!("../../library/tiff_encode.byn"),
    ),
    (
        "zlib_codes.byn",
        include_str!("../../library/zlib_codes.byn"),
    ),
    (
        "zlib_deflate.byn",
        include_str!("../../library/zlib_deflate.byn"),
    ),
    (
        "zlib_matches.byn",
        include_str!("../../library/zlib_matches.byn"),
    ),
];

/// Builds the package `name` of the `files`, runs it with the three lists beside it, and expects it
/// to print `expected`.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn check(name: &str, files: &[(&str, &str)], expected: &str) -> io::Result<()> {
    let directory = package(name, files)?;
    for (file, text) in [
        ("images.txt", include_str!("../fixtures/tiff/images.txt")),
        ("jpeg.txt", include_str!("../fixtures/tiff/jpeg.txt")),
        ("damaged.txt", include_str!("../fixtures/tiff/damaged.txt")),
    ] {
        fs::write(directory.join(file), text)?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}

/// Every picture is what its file was made from, to the bit, over every layout, compression and
/// number type that is supported; each other file gives an error that says what is wrong with it or
/// what it uses; and a small file, cut at every byte and with each byte changed, gives a picture or
/// an error. A debug build also checks that no sum passes an integer's range.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn pictures_come_back_to_the_bit_and_damage_is_named() -> io::Result<()> {
    let mut files = vec![("main.byn", include_str!("../fixtures/tiff/decode.byn"))];
    files.extend(READER);
    files.extend(DECODER);
    check("tiff-decode", &files, EXPECTED)
}

/// Every one of those pictures written again holds the same samples, in each compression, with and
/// without a predictor, as TIFF and as `BigTIFF`. So do pictures of one pixel, one row and many
/// strips, one to a file and all in one.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn written_pictures_read_back_the_same() -> io::Result<()> {
    let mut files = vec![("main.byn", include_str!("../fixtures/tiff/encode.byn"))];
    files.extend(READER);
    files.extend(DECODER);
    files.extend(WRITER);
    check("tiff-encode", &files, WRITTEN)
}
