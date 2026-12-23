//! The image library's PNG decoder (roadmap 4.6.3.1), built and run. A program cannot import
//! the decoder's files, so each test puts copies of them in its own package, beside the program.
//!
//! The PNG files and what a second decoder reads from them are in `tests/fixtures/png`; its
//! `README.md` says how they were made.

use super::{Scratch, baryon_build, package, program_command, stderr};
use std::fs;
use std::io;

/// The program that reads both lists of files.
const DECODE: &str = include_str!("../fixtures/png/decode.byn");

/// The library's files that decode a PNG file, by name.
const DECODER: [(&str, &str); 3] = [
    ("png_read.byn", include_str!("../../library/png_read.byn")),
    ("png_rows.byn", include_str!("../../library/png_rows.byn")),
    (
        "png_samples.byn",
        include_str!("../../library/png_samples.byn"),
    ),
];

/// What the program prints when every picture agrees with the second decoder's.
const EXPECTED: &str = "\
155 pictures agree
empty: PNG file: the first eight bytes are not PNG's signature
signature: PNG file: the first eight bytes are not PNG's signature
no-header: PNG file: it does not start with an IHDR chunk
header-crc: PNG file: a chunk's CRC does not match its data
zero-width: PNG file: its width or height is not from 1 to 2147483647
huge-side: PNG file: its width or height is not from 1 to 2147483647
huge: PNG file: its image data is too short for its size
large-claim: PNG file: its image data is too short for its size
bad-depth: PNG file: it has no colour type 2 with 4 bits a sample
bad-colour: PNG file: it has no colour type 5 with 8 bits a sample
bad-method: PNG file: it has an unknown compression, filter or interlace method
bad-interlace: PNG file: it has an unknown compression, filter or interlace method
cut-in-chunk: PNG file: it ends inside a chunk
no-end: PNG file: it ends before its IEND chunk
data-crc: PNG file: a chunk's CRC does not match its data
no-data: PNG file: it has no image data
split-data: PNG file: its IDAT chunks are not together
few-rows: PNG file: its image data is too short for its size
bad-filter: PNG file: a row has an unknown filter
bad-deflate: PNG file: its image data is damaged: Error -3 while decompressing data: invalid block type
unknown-critical: PNG file: it has a critical chunk of an unknown kind
no-palette: PNG file: an indexed image has no palette
grey-palette: PNG file: a grey image has a palette
odd-palette: PNG file: its palette is not 1 to 256 colours
long-palette: PNG file: its palette has more colours than its samples can name
late-palette: PNG file: a PLTE chunk is repeated or follows the image data
past-palette: PNG file: a pixel names a colour past the end of its palette
fine-damaged-text: 4 5 3 4190469787
fine-trailing-bytes: 4 5 3 4190469787
";

/// Writes the package `name` of the program and the decoder, with the lists it reads beside it.
///
/// # Errors
///
/// Fails when a file cannot be written.
fn decoder_package(name: &str) -> io::Result<Scratch> {
    let mut files = vec![("main.byn", DECODE)];
    files.extend(DECODER);
    let directory = package(name, &files)?;
    for (file, text) in [
        ("images.txt", include_str!("../fixtures/png/images.txt")),
        ("damaged.txt", include_str!("../fixtures/png/damaged.txt")),
    ] {
        fs::write(directory.join(file), text)?;
    }
    Ok(directory)
}

/// Every picture is the second decoder's, over every colour type, depth, filter and interlacing,
/// and each broken file gives an error that says what is wrong with it. A debug build also
/// checks that no sum passes an integer's range.
#[test]
fn pictures_match_a_second_decoder_and_damage_is_named() -> io::Result<()> {
    let directory = decoder_package("png-decode")?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED);
    Ok(())
}
