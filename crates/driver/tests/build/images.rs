//! `images` (roadmap 4.6.3.3, 4.6.5.1, 4.6.5.2 and 4.6.5.4), built and run: every PNG file of
//! `tests/fixtures/png` opened, converted and saved in every mode, the number types, the errors,
//! and the reference page's programs.
//!
//! What each file holds in each mode is in `tests/fixtures/images`; its `README.md` says how it
//! was worked out.

use super::images_maths::printed_beside;
use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;

/// Builds the package `name` of one file, `main.byn` holding `text`, runs it with `inputs`, names
/// and contents, beside it, and gives what it prints.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
pub(crate) fn printed(name: &str, text: &str, inputs: &[(&str, &str)]) -> io::Result<String> {
    let directory = package(name, &[("main.byn", text)])?;
    for (file, contents) in inputs {
        fs::write(directory.join(file), contents)?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// Each of the 155 files opens in the mode its samples call for, has the expected samples in all
/// 12 modes, and is the same after saving in the 8 modes PNG can hold.
#[test]
fn files_have_the_expected_samples_in_every_mode() -> io::Result<()> {
    let found = printed(
        "images-modes",
        include_str!("../fixtures/images/modes.byn"),
        &[
            ("images.txt", include_str!("../fixtures/png/images.txt")),
            ("modes.txt", include_str!("../fixtures/images/modes.txt")),
        ],
    )?;
    assert_eq!(
        found,
        "1860 pictures as expected, 1240 the same after saving\n"
    );
    Ok(())
}

/// Every 8-bit and 16-bit value goes to the nearest of another type and comes back from a wider
/// one, floats are clipped, and each misuse raises the error the reference page lists.
#[test]
fn number_types_keep_their_scale_and_errors_are_pillows() -> io::Result<()> {
    let found = printed(
        "images-numbers",
        include_str!("../fixtures/images/numbers.byn"),
        &[],
    )?;
    assert_eq!(found, NUMBERS);
    Ok(())
}

/// What `numbers.byn` prints.
const NUMBERS: &str = "\
0 values off
True True
True
L;F [  0 128 255   0 255   0] [    0 32768 65535     0 65535     0]
[-0.5  0.5  1.7  nan  inf -inf]
fine.PNG (3, 2)
ValueError: unknown file extension: .heic
ValueError: unknown file extension: 
ValueError: compress_level is 0 to 9, not 10
OSError: ErrorKind.FILE_NOT_FOUND No such file or directory missing/picture.png
OSError: ErrorKind.INVALID_DATA cannot write mode RGB;F as PNG: change it first, `image.convert(\"RGB;16\")` 
ValueError: cannot write empty image
OSError: ErrorKind.FILE_NOT_FOUND No such file or directory nowhere.png
OSError: ErrorKind.INVALID_DATA cannot identify image file numbers.txt
OSError: ErrorKind.INVALID_DATA PNG file: it ends before its IEND chunk cut.png
ValueError: image has wrong mode: no picture is in CMYK, but `decompose(image, Model.CMYK)` in `images.filters` \
gives its channels, and `compose` a picture
ValueError: image has wrong mode: there is no mode 'rgb'
ValueError: image has wrong mode: there is no mode 'F'
ValueError: image has wrong mode: there is no mode ''
ValueError: an image has 1 to 4 channels, not 0
ValueError: an image has 1 to 4 channels, not 5
RGBA;F (5, 4) 0.0
ValueError: rotate takes Resampling.NEAREST, BILINEAR or BICUBIC
ValueError: the angle must be finite
ValueError: Coordinate 'right' is less than 'left'
ValueError: Coordinate 'lower' is less than 'upper'
ValueError: height and width must be > 0
ValueError: bad transparency mask
";

/// A picture whose rows fill exactly one piece of the compressor, two, or two and a part comes back
/// the same at three levels, stored ones included.
#[test]
fn pictures_of_several_pieces_come_back_the_same() -> io::Result<()> {
    let found = printed(
        "images-pieces",
        include_str!("../fixtures/images/pieces.byn"),
        &[],
    )?;
    let expected: String = [1024, 2048, 2500]
        .iter()
        .flat_map(|height| [0, 1, 6].map(|level| format!("{height} {level} True\n")))
        .collect();
    assert_eq!(found, expected);
    Ok(())
}

/// Photographs are turned as Pillow turns them, TIFF gives every mode back, JPEG comes near, and a
/// picture over the limit, a missing page and a mode the format cannot hold are errors.
#[test]
fn jpeg_and_tiff_files_open_and_save() -> io::Result<()> {
    let found = printed(
        "images-files",
        include_str!("../fixtures/images/files.byn"),
        &[
            ("turns.txt", include_str!("../fixtures/images/turns.txt")),
            ("pages.txt", include_str!("../fixtures/images/pages.txt")),
        ],
    )?;
    assert_eq!(found, FILES);
    Ok(())
}

/// What `files.byn` prints.
const FILES: &str = "\
19 files turned as Pillow turns them
the same as TIFF: L LA RGB RGBA I;16 LA;16 RGB;16 RGBA;16 L;F LA;F RGB;F RGBA;F
L at 75: True, smaller True
L at 95: True, smaller True
RGB at 75: True, smaller True
RGB at 95: True, smaller True
pages: (3, 2) (5, 4)
all: [(3, 2), (5, 4)]
TIFF file: it is 5 by 4, more than the limit of 14 pixels
it has 2 pages, counted from 0, and page 2 was asked for
it has 2 pages, counted from 0, and page -1 was asked for
(30, 20) PNG file: it is 30 by 20, more than the limit of 599 pixels
(30, 20) JPEG file: it is 30 by 20, more than the limit of 599 pixels
(30, 20) TIFF file: it is 30 by 20, more than the limit of 599 pixels
it has 1 page, counted from 0, and page 1 was asked for
OSError cannot write mode RGBA as JPEG: change it first, `image.convert(\"RGB\")`
OSError cannot write mode I;16 as JPEG: change it first, `image.convert(\"L\")`
OSError cannot write mode L;F as PNG: change it first, `image.convert(\"I;16\")`
ValueError quality is 1 to 100, not 0
ValueError unknown file extension: .heic
ValueError cannot write empty image
";

/// The 497 files of the older formats that `classic.rs` tries on their readers open by
/// `Image.open`, every mode is saved in every format that has room for it and comes back, and the
/// rest is refused.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn classic_formats_open_and_save() -> io::Result<()> {
    let found = printed(
        "images-classic",
        include_str!("../fixtures/images/classic.byn"),
        &[
            ("bmp.txt", include_str!("../fixtures/classic/bmp.txt")),
            ("pnm.txt", include_str!("../fixtures/classic/pnm.txt")),
            ("tga.txt", include_str!("../fixtures/classic/tga.txt")),
            ("qoi.txt", include_str!("../fixtures/classic/qoi.txt")),
            ("icons.txt", include_str!("../fixtures/classic/icons.txt")),
            ("raster.txt", include_str!("../fixtures/classic/raster.txt")),
            ("hdr.txt", include_str!("../fixtures/classic/hdr.txt")),
            ("dds.txt", include_str!("../fixtures/classic/dds.txt")),
        ],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/classic_printed.txt")
    );
    Ok(())
}

/// A channel of a picture in any mode is its samples, an alpha put in leaves the colours as they
/// are, and what does not fit is refused with Pillow's words.
#[test]
fn channels_come_out_and_an_alpha_goes_in() -> io::Result<()> {
    let found = printed(
        "images-channels",
        include_str!("../fixtures/images/channels.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        "\
L LA True
LA LA True
RGB RGBA True
RGBA RGBA True
I;16 LA;16 True
LA;16 LA;16 True
RGB;16 RGBA;16 True
RGBA;16 RGBA;16 True
L;F LA;F True
LA;F LA;F True
RGB;F RGBA;F True
RGBA;F RGBA;F True
The image has no channel \"A\"
illegal image mode
images do not match
"
    );
    Ok(())
}

/// A picture with a palette keeps it in files and where pixels only move, gives what its colours
/// give everywhere else, and palettes are chosen for pictures without.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn palettes_are_kept_and_chosen() -> io::Result<()> {
    let found = printed(
        "images-palettes",
        include_str!("../fixtures/images/palettes.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/palettes_printed.txt")
    );
    Ok(())
}

/// Pictures of noise resized with every filter, turned, cropped and pasted are Pillow's: exactly in
/// 8 bits, to one step in 16, and to the rounding of `f32` in float.
#[test]
fn sizes_turns_crops_and_pastes_are_pillows() -> io::Result<()> {
    let found = printed(
        "images-sizes",
        include_str!("../fixtures/images/sizes.byn"),
        &[("sizes.txt", include_str!("../fixtures/images/sizes.txt"))],
    )?;
    assert_eq!(found, "619 as Pillow\n");
    Ok(())
}

/// A picture resized whole and in narrow or low parts, which are weighed in another way, has the
/// same samples, infinities and NaN included.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn parts_are_resized_as_the_whole() -> io::Result<()> {
    let found = printed(
        "images-resize-parts",
        include_str!("../fixtures/images/resize_parts.byn"),
        &[],
    )?;
    assert_eq!(found, "2112 0\n");
    Ok(())
}

/// `Image.transform` gives Pillow's pixels by every method, filter and 8-bit mode, and `rotate` those
/// of a 16-bit grey picture, whose checksums add up to the second line; the other depths
/// and a palette keep theirs, and a wrong call says what is wrong.
#[test]
fn transformed_pictures_are_pillows() -> io::Result<()> {
    let found = printed(
        "images-places",
        include_str!("../fixtures/images/places.byn"),
        &[("places.txt", include_str!("../fixtures/images/places.txt"))],
    )?;
    let expected = "\
411 pictures are Pillow's
164463178048
True
True
True
I;16 (9, 2) 0.489265
L;F (9, 2) 0.489261
RGBA;16 (9, 2) 0.55465
RGBA;F (9, 2) 0.554657
P
RGB
RGB
made (0, 5)
Width and height must be >= 0
this transform takes 4 numbers, not 3
this transform takes 6 numbers, not 4
this transform takes 8 numbers, not 6
the numbers of a transform must be finite
transform takes Resampling.NEAREST, BILINEAR or BICUBIC
unknown color specifier: 'nocolor'
";
    assert_eq!(found, expected);
    Ok(())
}

/// Arcs, chords, slices of a pie and polygons cover Pillow's pixels, in each kind of colour, and a
/// wrong call says what is wrong and leaves the picture as it was.
#[test]
fn arcs_slices_and_polygons_are_pillows() -> io::Result<()> {
    let found = printed(
        "images-arcs",
        include_str!("../fixtures/images/arcs.byn"),
        &[("arcs.txt", include_str!("../fixtures/images/arcs.txt"))],
    )?;
    let expected = "\
821 shapes cover Pillow's pixels
[9] [200] [0]
[77] [5]
[1, 2, 3] [4, 5, 6] [0, 0, 0]
[9, 9, 9] [9, 9, 9] [0, 0, 0]
[1, 2, 3, 4] [5, 6, 7, 8] [9, 9, 9, 9]
[0, 1, 0, 1] [255, 0, 0, 255] [9, 9, 9, 9]
an angle must be finite
an angle must be finite
an angle must be finite
unknown color specifier: 'nocolor'
x1 must be greater than or equal to x0
an ellipse is at most 46340 pixels wide and high
the outline of a slice is at most 46340 pixels wide
coordinate list must contain at least 2 coordinates
a place or a width is at most 2147483647
mode L has 1 samples a pixel
0
";
    assert_eq!(found, expected);
    Ok(())
}

/// Rectangles with round corners cover Pillow's pixels, in each kind of colour, also those that Pillow
/// refuses to draw, and a wrong call leaves the picture as it was.
#[test]
fn rounded_rectangles_are_pillows() -> io::Result<()> {
    let found = printed(
        "images-rounded",
        include_str!("../fixtures/images/rounded.byn"),
        &[(
            "rounded.txt",
            include_str!("../fixtures/images/rounded.txt"),
        )],
    )?;
    let expected = "\
644 shapes cover Pillow's pixels
[0] [255] [0]
[0, 0, 0] [255, 165, 0] [0, 0, 128]
[0, 0, 0] [4, 5, 6] [1, 2, 3]
[0, 0, 0] [7, 8, 9] [1, 2, 3]
[0, 0, 0, 0] [5, 6, 7, 8] [1, 2, 3, 4]
[0, 0, 0, 0] [9, 9, 9, 9] [1, 2, 3, 4]
[[0 0 1 1 1 1 1 1 1]
 [0 1 1 1 1 1 1 1 1]
 [1 1 1 1 1 1 1 1 1]
 [1 1 1 1 1 1 1 1 1]
 [1 1 1 1 1 1 1 1 1]
 [0 1 1 1 1 1 1 1 1]
 [0 0 1 1 1 1 1 1 1]]
x1 must be greater than or equal to x0
y1 must be greater than or equal to y0
radius must be >= 0
radius must be >= 0
width must be >= 0
unknown color specifier: 'nocolor'
a round corner is part of a circle less than 46340 pixels wide
";
    assert_eq!(found, expected);
    Ok(())
}

/// Polygons of equal sides cover Pillow's pixels, in each kind of colour, and a wrong call leaves the
/// picture as it was.
#[test]
fn regular_polygons_are_pillows() -> io::Result<()> {
    let found = printed(
        "images-regular",
        include_str!("../fixtures/images/regular.byn"),
        &[(
            "regular.txt",
            include_str!("../fixtures/images/regular.txt"),
        )],
    )?;
    let expected = "\
400 shapes cover Pillow's pixels
[0] [255] [0]
[0, 0, 0] [255, 165, 0] [0, 0, 128]
[0, 0, 0] [4, 5, 6] [1, 2, 3]
[0, 0, 0] [7, 8, 9] [1, 2, 3]
[0, 0, 0, 0] [5, 6, 7, 8] [1, 2, 3, 4]
[0, 0, 0, 0] [9, 9, 9, 9] [1, 2, 3, 4]
n_sides should be an int > 2
bounding_circle radius should be > 0
bounding_circle radius should be > 0
a place or a width is at most 2147483647
a place or a width is at most 2147483647
an angle must be finite
width must be >= 0
unknown color specifier: 'nocolor'
";
    assert_eq!(found, expected);
    Ok(())
}

/// 617 lines, rectangles and ellipses cover Pillow's pixels, 632 colours give Pillow's samples, and
/// `offset` brings back on one side what leaves on the other. Wrong colours, boxes and widths raise
/// an error and draw nothing.
#[test]
fn drawings_and_colours_are_pillows() -> io::Result<()> {
    let found = printed(
        "images-shapes",
        include_str!("../fixtures/images/shapes.byn"),
        &[
            ("shapes.txt", include_str!("../fixtures/images/shapes.txt")),
            ("colors.txt", include_str!("../fixtures/images/colors.txt")),
        ],
    )?;
    let expected = "\
617 shapes cover Pillow's pixels
632 colours are Pillow's
65535 32896 257 514
True
[1.  0.2 0.2 0.2 1. ]
[  0   0   0 255] [1 2 3 4]
0 pixels moved wrongly; (7, 5)
unknown color specifier: 'redd'
unknown color specifier: ''
unknown color specifier: '#12'
unknown color specifier: '#12345g'
unknown color specifier: 'rgb(1,2)'
unknown color specifier: 'rgb(1,2,256)'
unknown color specifier: 'rgb(1,-2,3)'
unknown color specifier: '#é'
unknown color specifier: 'nocolor'
unknown color specifier: 'nocolor'
x1 must be greater than or equal to x0
y1 must be greater than or equal to y0
an ellipse is at most 46340 pixels wide and high
a place or a width is at most 2147483647
width must be >= 0
0
";
    assert_eq!(found, expected);
    Ok(())
}

/// Each program of the reference page prints what the page says.
#[test]
fn the_reference_programs_print_what_the_page_says() -> io::Result<()> {
    page_holds(
        "images",
        include_str!("../../../../docs/reference/images.md"),
        18,
    )
}

/// Checks that each of the `count` programs of a reference page, called `title`, prints what the
/// page says, without the command a guide shows above it. The font of the tests lies beside each,
/// for those that draw text, and `printer.icc`, the profile of a made-up printer.
///
/// # Errors
///
/// As for `printed`.
pub(super) fn page_holds(title: &str, page: &str, count: usize) -> io::Result<()> {
    let mut programs = 0;
    for part in page.split("```python\n").skip(1) {
        let (program, rest) = part.split_once("```").unwrap_or((part, ""));
        let shown = rest
            .split_once("```text\n")
            .and_then(|(_, after)| after.split_once("```"));
        let shown = shown.map_or("", |(text, _)| text);
        let expected = match shown.split_once('\n') {
            Some((command, output)) if command.starts_with("$ ") => output,
            _ => shown,
        };
        programs += 1;
        let name = format!("{title}-page-{programs}");
        let found = printed_beside(&name, program, &[], &["baryon-test.ttf", "printer.icc"])?;
        assert_eq!(found, expected);
    }
    assert_eq!(programs, count);
    Ok(())
}
