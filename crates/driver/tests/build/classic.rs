//! The image library's readers and writers of the classic picture formats (roadmap 4.8.19), built
//! and run. A program cannot import their files, so each test puts copies of them beside the program.
//!
//! The files and what they were made from are in `tests/fixtures/classic`; its `README.md` says how
//! they were made.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;

/// The library's files that every reader needs, and what the test programs share, by name.
const SHARED: [(&str, &str); 2] = [
    (
        "images_limit.byn",
        include_str!("../../library/images_limit.byn"),
    ),
    ("checks.byn", include_str!("../fixtures/classic/checks.byn")),
];

/// Builds the package `name` of the `files` and those of `SHARED`, runs it with the `lists` of
/// pictures beside it, and expects it to print `expected`.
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
    let directory = package(name, &[files, &SHARED].concat())?;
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

/// Every BMP picture is what its file was made from, each broken file gives an error that says what
/// is wrong, a file cut or changed at any byte gives a picture or an error, and what is written has
/// the bytes the description asks for. A debug build also checks that no sum passes an integer's
/// range.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn bmp_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-bmp",
        &[
            ("main.byn", include_str!("../fixtures/classic/bmp.byn")),
            ("bmp_read.byn", include_str!("../../library/bmp_read.byn")),
            ("bmp_write.byn", include_str!("../../library/bmp_write.byn")),
        ],
        &[
            ("bmp.txt", include_str!("../fixtures/classic/bmp.txt")),
            (
                "bmp_damaged.txt",
                include_str!("../fixtures/classic/bmp_damaged.txt"),
            ),
        ],
        BMP,
    )
}

/// What `bmp.byn` prints.
const BMP: &str = "\
60 pictures agree
empty: BMP file: the first bytes are not a BMP file's
not-bmp: BMP file: the first bytes are not a BMP file's
strange-header: BMP file: the first bytes are not a BMP file's
cut-header: BMP file: it ends inside the header
cut-masks: BMP file: it ends inside the header
zero-width: BMP file: its width or height is 0 or less
negative-width: BMP file: its width or height is 0 or less
zero-height: BMP file: its width or height is 0 or less
lowest-height: BMP file: it is 4 by 2147483648, more than the limit of 1000000 pixels
past-limit: BMP file: it is 2000 by 2000, more than the limit of 1000000 pixels
bits-3: BMP file: 3 bits a pixel are not supported
bits-64: BMP file: 64 bits a pixel are not supported
jpeg: BMP file: a JPEG or PNG picture inside it is not supported
png: BMP file: a JPEG or PNG picture inside it is not supported
compression-9: BMP file: compression 9 is not supported
os2-compression: BMP file: the compressions of OS/2 are not supported
runs-of-4-bits: BMP file: compression 1 does not go with 4 bits a pixel
runs-down: BMP file: compression 1 does not go with rows from the top
masks-24: BMP file: compression 3 does not go with 24 bits a pixel
split-mask: BMP file: its colour masks are damaged
shared-mask: BMP file: its colour masks are damaged
wide-mask: BMP file: its colour masks are damaged
no-mask: BMP file: its colour masks are damaged
start-in-header: BMP file: the place of its image data is damaged
start-past-end: BMP file: the place of its image data is damaged
no-palette: BMP file: its palette is missing
cut-rows: BMP file: its image data is cut short
cut-greys: BMP file: its image data is cut short
lost-colour: BMP file: a pixel names a colour that its palette lacks
runs-wide: BMP file: its image data runs past the picture
runs-high: BMP file: its image data runs past the picture
runs-move-far: BMP file: its image data runs past the picture
runs-move-high: BMP file: its image data runs past the picture
runs-cut: BMP file: its image data is cut short
runs-cut-move: BMP file: its image data is cut short
runs-cut-piece: BMP file: its image data is cut short
runs-wide-piece: BMP file: its image data runs past the picture
0 cut files and 21160 changed ones give a picture
6 files written the same
[[[10 10 10 20]
  [30 30 30 40]]]
a BMP file needs at least one pixel
";
