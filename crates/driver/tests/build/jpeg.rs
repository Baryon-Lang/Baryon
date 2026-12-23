//! The image library's JPEG decoder (roadmap 4.6.4.1 and 4.6.4.2), built and run. A program cannot
//! import its files, so the test puts copies of them beside the program.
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
past-limit: JPEG file: it has 178970884 pixels, more than the limit of 178956970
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

/// Every picture is the standard's to a rounding, or Pillow's to 4 levels; each broken file gives an
/// error that says what is wrong with it; and two small files, cut at every byte and with each byte
/// changed, give a picture or an error. A debug build also checks that no sum passes an integer's
/// range.
#[test]
fn pictures_follow_the_standard_and_damage_is_named() -> io::Result<()> {
    let directory = package(
        "jpeg-decode",
        &[
            ("main.byn", include_str!("../fixtures/jpeg/decode.byn")),
            ("jpeg_read.byn", include_str!("../../library/jpeg_read.byn")),
            (
                "jpeg_codes.byn",
                include_str!("../../library/jpeg_codes.byn"),
            ),
            (
                "jpeg_pixels.byn",
                include_str!("../../library/jpeg_pixels.byn"),
            ),
        ],
    )?;
    for (file, text) in [
        ("images.txt", include_str!("../fixtures/jpeg/images.txt")),
        ("damaged.txt", include_str!("../fixtures/jpeg/damaged.txt")),
    ] {
        fs::write(directory.join(file), text)?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED);
    Ok(())
}
