//! The image library's JPEG decoder and encoder (roadmap 4.6.4.1 to 4.6.4.3), built and run. A
//! program cannot import their files, so each test puts copies of them beside the program.
//!
//! The JPEG files, the pixels they should give and the broken files are in `tests/fixtures/jpeg`;
//! its `README.md` says how they were made.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;

/// What the program prints when every picture is as near as it should be.
const EXPECTED: &str = "\
21 exact pictures and 13 of Pillow's read
empty: JPEG file: the first bytes are not JPEG's marker
marker: JPEG file: the first bytes are not JPEG's marker
only-marker: JPEG file: it ends before its end marker
no-frame: JPEG file: it has no image data for one of its colours
scan-first: JPEG file: a scan comes before the frame header
no-scan: JPEG file: it has no image data for one of its colours
cut-in-segment: JPEG file: it ends inside a segment
cut-in-scan: JPEG file: its image data is cut short
cut-at-scan: JPEG file: its image data is cut short
cut-between-scans: JPEG file: it ends before its end marker
huge: JPEG file: its image data is too short for its size
past-limit: JPEG file: it is 13378 by 13378, more than the limit of 178956970 pixels
zero-width: JPEG file: its width or height is 0
zero-height: JPEG file: its width or height is 0
12-bits: JPEG file: 12 bits a sample are not supported
cmyk: JPEG file: 4 colour channels are not supported
lossless: JPEG file: lossless, hierarchical and arithmetic coding are not supported
arithmetic: JPEG file: lossless, hierarchical and arithmetic coding are not supported
two-frames: JPEG file: it has two frame headers
frame-size: JPEG file: its frame header is the wrong size
no-samples: JPEG file: its frame header is damaged
same-names: JPEG file: two of its colours have one name
table-size: JPEG file: a quantization table is damaged
no-table: JPEG file: a quantization table is missing
no-codes: JPEG file: a Huffman table is missing
too-many-codes: JPEG file: a Huffman table is damaged
codes-size: JPEG file: a Huffman table is damaged
scan-names: JPEG file: a scan header is damaged
scan-size: JPEG file: a scan header is the wrong size
scan-twice: JPEG file: its scans are out of order
lost-restart: JPEG file: its image data is cut short
interval-size: JPEG file: its restart interval is the wrong size
late-scan-first: JPEG file: its scans are out of order
first-scan-twice: JPEG file: its scans are out of order
progressive: 12 20 3
progressive, 614 bytes: 0 cuts and 752 changes still give a picture
fine-no-end: 12 20 3
fine-trailing-bytes: 12 20 3
sequential, 613 bytes: 6 cuts and 832 changes still give a picture
fine-bytes-between: 12 20 3
";

/// What the program that writes files prints.
const WRITTEN: &str = "\
45 files as small and as near as Pillow's
one grey: [200 200 200]
ValueError: quality is 1 to 100, not 0
ValueError: quality is 1 to 100, not 101
ValueError: a JPEG file cannot hold a picture of 4 by 0 pixels
ValueError: a JPEG file cannot hold a picture of 65536 by 1 pixels
longest side: 65535
";

/// The library's files that decode a JPEG file, by name. TIFF files hold JPEG data too.
pub(super) const DECODER: [(&str, &str); 8] = [
    (
        "images_limit.byn",
        include_str!("../../library/images_limit.byn"),
    ),
    ("jpeg_read.byn", include_str!("../../library/jpeg_read.byn")),
    (
        "jpeg_codes.byn",
        include_str!("../../library/jpeg_codes.byn"),
    ),
    (
        "jpeg_cosines.byn",
        include_str!("../../library/jpeg_cosines.byn"),
    ),
    (
        "jpeg_colors.byn",
        include_str!("../../library/jpeg_colors.byn"),
    ),
    ("jpeg_scan.byn", include_str!("../../library/jpeg_scan.byn")),
    (
        "jpeg_ahead.byn",
        include_str!("../../library/jpeg_ahead.byn"),
    ),
    (
        "jpeg_pixels.byn",
        include_str!("../../library/jpeg_pixels.byn"),
    ),
];

/// The files that encode one, which use a decoder's file too.
const ENCODER: [(&str, &str); 2] = [
    (
        "jpeg_write.byn",
        include_str!("../../library/jpeg_write.byn"),
    ),
    (
        "jpeg_tables.byn",
        include_str!("../../library/jpeg_tables.byn"),
    ),
];

/// Builds the package `name` of the `files`, runs it with the `lists`, names and contents, beside
/// it, and expects it to print `expected`.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn check(
    name: &str,
    files: &[(&str, &str)],
    lists: &[(&str, &str)],
    expected: &str,
) -> io::Result<()> {
    let directory = package(name, files)?;
    for (file, text) in lists {
        fs::write(directory.join(file), text)?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}

/// Every picture is the standard's to a rounding, or Pillow's to 4 levels; each broken file gives
/// an error that says what is wrong with it; and two small files, cut at every byte and with each
/// byte changed, give a picture or an error. A debug build also checks that no sum passes an
/// integer's range.
#[test]
fn pictures_follow_the_standard_and_damage_is_named() -> io::Result<()> {
    let mut files = vec![("main.byn", include_str!("../fixtures/jpeg/decode.byn"))];
    files.extend(DECODER);
    let lists = [
        ("images.txt", include_str!("../fixtures/jpeg/images.txt")),
        ("damaged.txt", include_str!("../fixtures/jpeg/damaged.txt")),
    ];
    check("jpeg-decode", &files, &lists, EXPECTED)
}

/// Large files are read side by side, each core some of the rows, and on one core row after row.
/// Here those ways are made to take every small file, in pieces of a few blocks, and give the same
/// pictures and errors.
#[test]
fn rows_read_side_by_side_are_those_read_in_order() -> io::Result<()> {
    let ways: [&[(&str, &str)]; 2] = [
        &[
            ("_MANY: Final = 200", "_MANY: Final = 1"),
            ("_LARGE: Final = 100000", "_LARGE: Final = 0"),
            ("_PIECE: Final = 65536", "_PIECE: Final = 128"),
            ("_EARLY: Final = 4096", "_EARLY: Final = 64"),
            ("_APART: Final = 4096", "_APART: Final = 64"),
            ("cpu_count() == 1", "cpu_count() == 0"),
        ],
        &[
            ("_MANY: Final = 200", "_MANY: Final = 1"),
            ("_LARGE: Final = 100000", "_LARGE: Final = 0"),
            ("cpu_count() == 1", "cpu_count() > 0"),
        ],
    ];
    let lists = [
        ("images.txt", include_str!("../fixtures/jpeg/images.txt")),
        ("damaged.txt", include_str!("../fixtures/jpeg/damaged.txt")),
    ];
    for (place, way) in ways.iter().enumerate() {
        let texts: Vec<(&str, String)> = DECODER
            .iter()
            .map(|(name, text)| {
                let own = way.iter().fold((*text).to_owned(), |text, (from, to)| {
                    text.replace(from, to)
                });
                (*name, own)
            })
            .collect();
        for (_, to) in *way {
            assert!(texts.iter().any(|(_, text)| text.contains(to)), "{to}");
        }
        let mut files = vec![("main.byn", include_str!("../fixtures/jpeg/decode.byn"))];
        files.extend(texts.iter().map(|(name, text)| (*name, text.as_str())));
        check(&format!("jpeg-rows-{place}"), &files, &lists, EXPECTED)?;
    }
    Ok(())
}

/// Grey and colour pictures written at five qualities, with colours whole and halved, are as near
/// to what they were as in Pillow's files, which are about as long.
#[test]
fn written_pictures_are_as_good_as_pillows() -> io::Result<()> {
    let mut files = vec![("main.byn", include_str!("../fixtures/jpeg/encode.byn"))];
    files.extend(DECODER);
    files.extend(ENCODER);
    let lists = [("written.txt", include_str!("../fixtures/jpeg/written.txt"))];
    check("jpeg-encode", &files, &lists, WRITTEN)
}

/// A large picture reads as its quarters do, which are too small for the table that large ones get.
#[test]
fn a_large_picture_reads_as_its_quarters() -> io::Result<()> {
    let files = [("main.byn", include_str!("../fixtures/jpeg/large.byn"))];
    let expected = "\
quality 20: 0 of 43264
quality 75: 0 of 43264
quality 95: 0 of 43264
quality 100: 0 of 43264
";
    check("jpeg-large", &files, &[], expected)
}

/// Blocks that are worked out 16 at a time in 32 bits have the samples that each has alone in 64,
/// and the colours in whole numbers of 16 bits are those of the formulas, for every way of sharing
/// a colour.
#[test]
fn many_blocks_at_once_give_the_samples_of_each_alone() -> io::Result<()> {
    let mut files = vec![("main.byn", include_str!("../fixtures/jpeg/blocks.byn"))];
    files.extend(DECODER);
    let expected = "\
up to 3: 0 samples differ
up to 40: 0 samples differ
up to 500: 0 samples differ
up to 2000: 0 samples differ
eighths: 0 samples differ
1 by 1: 0 colours differ
1 by 2: 0 colours differ
2 by 1: 0 colours differ
2 by 2: 0 colours differ
1 by 4: 0 colours differ
2 by 4: 0 colours differ
";
    check("jpeg-blocks", &files, &[], expected)
}
