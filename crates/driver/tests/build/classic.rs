//! The image library's readers and writers of the classic picture formats (roadmap 4.8.19), built
//! and run. A program cannot import their files, so each test puts copies of them beside the program.
//!
//! The files and what they were made from are in `tests/fixtures/classic`; its `README.md` says how
//! they were made.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;

/// The library's files that every reader needs, and what the test programs share, by name.
const SHARED: [(&str, &str); 3] = [
    (
        "images_limit.byn",
        include_str!("../../library/images_limit.byn"),
    ),
    (
        "images_palette.byn",
        include_str!("../../library/images_palette.byn"),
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

/// The same for the text and byte formats of Netpbm and for PFM, with samples of 1 to 16 bits and
/// floats. A text file cut in its last number, or after it, still gives a picture.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn pnm_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-pnm",
        &[
            ("main.byn", include_str!("../fixtures/classic/pnm.byn")),
            ("pnm_read.byn", include_str!("../../library/pnm_read.byn")),
            ("pnm_write.byn", include_str!("../../library/pnm_write.byn")),
        ],
        &[
            ("pnm.txt", include_str!("../fixtures/classic/pnm.txt")),
            (
                "pnm_damaged.txt",
                include_str!("../fixtures/classic/pnm_damaged.txt"),
            ),
        ],
        PNM,
    )
}

/// What `pnm.byn` prints.
const PNM: &str = "\
83 pictures agree
empty: PNM file: the first bytes are not a PNM file's
not-pnm: PNM file: the first bytes are not a PNM file's
no-space: PNM file: the first bytes are not a PNM file's
only-start: PNM file: it ends inside the header
cut-header: PNM file: it ends inside the header
cut-comment: PNM file: it ends inside the header
zero-width: PNM file: its width or height is 0
zero-height: PNM file: its width or height is 0
negative: PNM file: '-3' in its header is not a whole number of up to 9 digits
words: PNM file: 'three' in its header is not a whole number of up to 9 digits
ten-digits: PNM file: '1000000000' in its header is not a whole number of up to 9 digits
long-word: PNM file: its header is damaged
strange-byte: PNM file: its header is damaged
past-limit: PNM file: it is 2000 by 2000, more than the limit of 1000000 pixels
zero-most: PNM file: the largest sample is 1 to 65535, not 0
large-most: PNM file: the largest sample is 1 to 65535, not 65536
no-end: PNM file: its header is damaged
cut-bytes: PNM file: its image data is cut short
cut-words: PNM file: its image data is cut short
cut-bits: PNM file: its image data is cut short
cut-floats: PNM file: its image data is cut short
cut-text: PNM file: its image data is cut short
large-byte: PNM file: a sample is larger than its header says
large-word: PNM file: a sample is larger than its header says
large-text: PNM file: a sample is larger than its header says
large-bit: PNM file: a sample is larger than its header says
text-words: PNM file: its image data is not all numbers
text-negative: PNM file: its image data is not all numbers
scale-0: PNM file: the scale of its floats is 0
scale-word: PNM file: the scale of its floats is not a number
pam-no-width: PNM file: its width or height is 0
pam-no-depth: PNM file: pictures of 0 channels are not supported
pam-no-most: PNM file: the largest sample is 1 to 65535, not 0
pam-deep: PNM file: pictures of 5 channels are not supported
pam-strange-name: PNM file: 'COLOUR' in its header is not known
pam-no-end: PNM file: it ends inside the header
56 cut files and 11301 changed ones give a picture
10 files written the same
a PNM file needs at least one pixel
a PFM file has no alpha
";

/// The same for TGA, plain and run-length encoded, with every meaning of its alpha bits.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn tga_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-tga",
        &[
            ("main.byn", include_str!("../fixtures/classic/tga.byn")),
            ("tga_read.byn", include_str!("../../library/tga_read.byn")),
            ("tga_write.byn", include_str!("../../library/tga_write.byn")),
        ],
        &[
            ("tga.txt", include_str!("../fixtures/classic/tga.txt")),
            (
                "tga_damaged.txt",
                include_str!("../fixtures/classic/tga_damaged.txt"),
            ),
        ],
        TGA,
    )
}

/// What `tga.byn` prints.
const TGA: &str = "\
58 pictures agree
empty: TGA file: it ends inside the header
cut-header: TGA file: it ends inside the header
kind-0: TGA file: its header makes no sense
kind-32: TGA file: its header makes no sense
png: TGA file: its header makes no sense
strange-palette: TGA file: its header makes no sense
zero-width: TGA file: its width or height is 0
zero-height: TGA file: its width or height is 0
past-limit: TGA file: it is 2000 by 2000, more than the limit of 1000000 pixels
bits-12: TGA file: 12 bits a pixel are not supported for pictures of kind 2
greys-24: TGA file: 24 bits a pixel are not supported for pictures of kind 3
palette-8: TGA file: palettes of 8 bits a colour are not supported
no-palette: TGA file: its palette is missing
interleaved: TGA file: interleaved rows are not supported
cut-note: TGA file: it ends before its image data
cut-palette: TGA file: it ends before its image data
cut-pixels: TGA file: its image data is cut short
few-packets: TGA file: its image data is cut short
cut-packet: TGA file: its image data is cut short
cut-between: TGA file: its image data is cut short
long-packet: TGA file: its image data runs past the picture
lost-colour: TGA file: a pixel names a colour that its palette lacks
before-first: TGA file: a pixel names a colour that its palette lacks
52 cut files and 18647 changed ones give a picture
8 files written the same, 116 pictures read back
52 pictures of long runs read back
a TGA file is 1 to 65535 pixels wide and high, not 65536 by 1
";

/// The same for QOI and farbfeld.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn qoi_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-qoi",
        &[
            ("main.byn", include_str!("../fixtures/classic/qoi.byn")),
            (
                "farbfeld_files.byn",
                include_str!("../../library/farbfeld_files.byn"),
            ),
            ("qoi_read.byn", include_str!("../../library/qoi_read.byn")),
            ("qoi_write.byn", include_str!("../../library/qoi_write.byn")),
        ],
        &[
            ("qoi.txt", include_str!("../fixtures/classic/qoi.txt")),
            (
                "qoi_damaged.txt",
                include_str!("../fixtures/classic/qoi_damaged.txt"),
            ),
        ],
        QOI,
    )
}

/// What `qoi.byn` prints.
const QOI: &str = "\
76 pictures agree
empty: QOI file: the first bytes are not a QOI file's
not-qoi: QOI file: the first bytes are not a QOI file's
cut-header: QOI file: it ends inside the header
zero-width: QOI file: its width or height is 0
zero-height: QOI file: its width or height is 0
two-channels: QOI file: its header is damaged
strange-space: QOI file: its header is damaged
past-limit: QOI file: it is 2000 by 2000, more than the limit of 1000000 pixels
few-bytes: QOI file: its image data is cut short
cut-pixels: QOI file: its image data is cut short
cut-whole: QOI file: its image data is cut short
cut-alpha: QOI file: its image data is cut short
cut-step: QOI file: its image data is cut short
farbfeld-cut-header: farbfeld file: it ends inside the header
farbfeld-zero: farbfeld file: its width or height is 0
farbfeld-past-limit: farbfeld file: it is 2000 by 2000, more than the limit of 1000000 pixels
farbfeld-cut: farbfeld file: its image data is cut short
560 cut files and 24605 changed ones give a picture
26 files written the same, 74 pictures read back
[[[7 7 7]
  [9 9 9]]]
[[[  7   7   7   0]
  [  9   9   9 255]]]
[[[    7     7     7 65535]
  [  900   900   900 65535]]]
[[[  7   7   7 300]]]
a QOI file cannot be 5 by 0 pixels
a farbfeld file cannot be 0 by 5 pixels
";

/// The same for PCX, SGI and Sun raster files.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn raster_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-raster",
        &[
            ("main.byn", include_str!("../fixtures/classic/raster.byn")),
            ("pcx_files.byn", include_str!("../../library/pcx_files.byn")),
            ("sgi_files.byn", include_str!("../../library/sgi_files.byn")),
            ("sun_files.byn", include_str!("../../library/sun_files.byn")),
        ],
        &[
            ("raster.txt", include_str!("../fixtures/classic/raster.txt")),
            (
                "raster_damaged.txt",
                include_str!("../fixtures/classic/raster_damaged.txt"),
            ),
        ],
        RASTER,
    )
}

/// What `raster.byn` prints.
const RASTER: &str = "\
85 pictures agree
empty: Sun raster file: the first bytes are not a Sun raster file's
pcx-cut-header: PCX file: it ends inside the header
pcx-no-width: PCX file: its width or height is 0 or less
pcx-narrow: PCX file: its rows are shorter than its width
pcx-past-limit: PCX file: it is 1000 by 1001, more than the limit of 1000000 pixels
pcx-2-bits: PCX file: 1 planes of 2 bits a pixel are not supported
pcx-4-bytes: PCX file: 4 planes of 8 bits a pixel are not supported
pcx-no-palette: PCX file: colours without a palette are not supported
pcx-cut-plain: PCX file: its image data is cut short
pcx-cut-runs: PCX file: its image data is cut short
pcx-cut-count: PCX file: its image data is cut short
pcx-few-bytes: PCX file: its image data is cut short
sun-start: Sun raster file: it ends inside the header
sun-cut-header: Sun raster file: it ends inside the header
sun-no-width: Sun raster file: its width or height is 0
sun-4-bits: Sun raster file: 4 bits a pixel are not supported
sun-kind-4: Sun raster file: files of kind 4 are not supported
sun-raw-palette: Sun raster file: palettes of kind 2 are not supported
sun-lost-palette: Sun raster file: palettes of kind 0 are not supported
sun-odd-palette: Sun raster file: its palette is damaged
sun-past-limit: Sun raster file: it is 1000 by 1001, more than the limit of 1000000 pixels
sun-lost-colour: Sun raster file: a pixel names a colour that its palette lacks
sun-cut: Sun raster file: its image data is cut short
sun-few-bytes: Sun raster file: its image data is cut short
sun-cut-run: Sun raster file: its image data is cut short
sun-cut-count: Sun raster file: its image data is cut short
sun-long-run: Sun raster file: its image data runs past the picture
sgi-cut-header: SGI file: it ends inside the header
sgi-storage-2: SGI file: its header is damaged
sgi-4-bytes: SGI file: its header is damaged
sgi-4-sides: SGI file: its header is damaged
sgi-palette: SGI file: palettes are not supported
sgi-no-width: SGI file: its width or height is 0
sgi-5-channels: SGI file: pictures of 5 channels are not supported
sgi-past-limit: SGI file: it is 2000 by 2000, more than the limit of 1000000 pixels
sgi-cut: SGI file: its image data is cut short
sgi-cut-tables: SGI file: its image data is cut short
sgi-far-row: SGI file: its image data is damaged
sgi-long-run: SGI file: its image data is damaged
sgi-short-row: SGI file: its image data is damaged
sgi-cut-copy: SGI file: its image data is damaged
0 cut files and 16671 changed ones give a picture
24 files written the same
8 pictures of long runs read back
a PCX file has no alpha
a PCX file is 1 to 65535 pixels wide and high, not 2 by 0
a Sun raster file has no alpha
a Sun raster file cannot be 2 by 0 pixels
an SGI file is 1 to 65535 pixels wide and high, not 2 by 0
";
