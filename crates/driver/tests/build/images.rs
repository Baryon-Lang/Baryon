//! `images` (roadmap 4.6.3.3, 4.6.5.1, 4.6.5.2 and 4.6.5.4), built and run: every PNG file of
//! `tests/fixtures/png` opened, converted and saved in every mode, the number types, the errors,
//! and the reference page's programs.
//!
//! What each file holds in each mode is in `tests/fixtures/images`; its `README.md` says how it
//! was worked out.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// Builds the package `name` of one file, `main.byn` holding `text`, runs it with `inputs`, names
/// and contents, beside it, and gives what it prints.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn printed(name: &str, text: &str, inputs: &[(&str, &str)]) -> io::Result<String> {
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
ValueError: unknown file extension: .jpg
ValueError: unknown file extension: 
ValueError: compress_level is 0 to 9, not 10
OSError: ErrorKind.FILE_NOT_FOUND No such file or directory missing/picture.png
OSError: ErrorKind.INVALID_DATA cannot write mode RGB;F as PNG 
ValueError: cannot write empty image
OSError: ErrorKind.FILE_NOT_FOUND No such file or directory nowhere.png
OSError: ErrorKind.INVALID_DATA cannot identify image file numbers.txt
OSError: ErrorKind.INVALID_DATA PNG file: it ends before its IEND chunk cut.png
ValueError: image has wrong mode
ValueError: image has wrong mode
ValueError: image has wrong mode
ValueError: image has wrong mode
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

/// Pictures of noise resized with every filter, turned, cropped and pasted are Pillow's: exactly in
/// 8 bits, to one step in 16, and to the rounding of `f32` in float.
#[test]
fn sizes_turns_crops_and_pastes_are_pillows() -> io::Result<()> {
    let found = printed(
        "images-sizes",
        include_str!("../fixtures/images/sizes.byn"),
        &[("sizes.txt", include_str!("../fixtures/images/sizes.txt"))],
    )?;
    assert_eq!(found, "473 as Pillow\n");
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

/// Builds and runs `text` beside copies of `files`, which are internal files of the library that a
/// program cannot import, and of the fixtures `inputs`, and gives what it prints.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn printed_beside(
    name: &str,
    text: &str,
    files: &[(&str, &str)],
    inputs: &[&str],
) -> io::Result<String> {
    let mut sources = vec![("main.byn", text)];
    sources.extend(files);
    let directory = package(name, &sources)?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/images");
    for file in inputs {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The filters that clean a picture, on a picture of random numbers with a brighter block: they
/// give what `clean.py` worked out with `SciPy`, and noise goes while an edge keeps most of its
/// height.
#[test]
fn cleaning_filters_follow_their_papers() -> io::Result<()> {
    let found = printed_beside(
        "images-clean",
        include_str!("../fixtures/images/clean.byn"),
        &[
            (
                "images_clean.byn",
                include_str!("../../library/images_clean.byn"),
            ),
            (
                "images_blur.byn",
                include_str!("../../library/images_blur.byn"),
            ),
        ],
        &[
            "clean_in.npy",
            "clean_planes.npy",
            "clean_quiet.npy",
            "clean_neighbors.npy",
        ],
    )?;
    assert_eq!(found, CLEAN);
    Ok(())
}

/// The filters that add noise give what `noise.py` worked out with `NumPy` from the same draws,
/// and are as strong as GIMP's manual says.
#[test]
fn noise_follows_the_manual_and_the_seed() -> io::Result<()> {
    let found = printed_beside(
        "images-noise",
        include_str!("../fixtures/images/noise.byn"),
        &[(
            "images_noise.byn",
            include_str!("../../library/images_noise.byn"),
        )],
        &["clean_in.npy", "noise.npy"],
    )?;
    assert_eq!(found, NOISE);
    Ok(())
}

/// Selections by shape and by colour, and what changes them, equal what `select.py` worked out with
/// `SciPy` and scikit-image, and small shapes cover what a pencil says.
#[test]
fn selections_follow_their_definitions() -> io::Result<()> {
    let found = printed_beside(
        "images-select",
        include_str!("../fixtures/images/select.byn"),
        &[
            (
                "images_select.byn",
                include_str!("../../library/images_select.byn"),
            ),
            (
                "images_masks.byn",
                include_str!("../../library/images_masks.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            ("raster.byn", include_str!("../../library/raster.byn")),
        ],
        &[
            "select_soft.npy",
            "select_masks.npy",
            "select_colors.npy",
            "select_alike.npy",
        ],
    )?;
    assert_eq!(found, SELECT);
    Ok(())
}

/// What `select.byn` prints.
const SELECT: &str = "\
feather: equal
feather, goes on: equal
grow by 1: equal
grow by 4.3: equal
shrink by 4.3: equal
shrink, goes on: equal
border of 3: equal
without holes: equal
ellipse: equal
alike: equal
the very same colour: 1.0
connected: equal
by corners too: equal
a full one stays full: equal
nothing by nothing: equal
farther than the picture: equal
shrunk to nothing: equal
twice inverted: equal
joined with itself: equal
less itself: equal
sharp twice: equal
only the clear ones: equal
nor those: equal
from outside: equal
grown in small pictures, wrong: 0
box
[[0.    0.    0.    0.   ]
 [0.5   1.    1.    0.25 ]
 [0.25  0.5   0.5   0.125]]
triangle
[[1.  1.  0.5]
 [1.  0.5 0. ]
 [0.5 0.  0. ]]
reaching past the edges
[[1.  0.5]
 [1.  0.5]]
beside the picture: 0.0
two points: 0.0
circle: 3.14159
round corners: 3114.16 of 3114.16
";

/// What `noise.byn` prints.
const NOISE: &str = "\
case 0: equal
case 1: equal
case 2: equal
case 3: equal
case 4: equal
case 5: equal
case 6: equal
case 7: equal
settings of 0 change 0.0
normal noise of 0.2: mean 0.50, sd 0.100
even noise of 0.2: 0.300 to 0.700
hurled at 0.25: 0.25 of the pixels
";

/// What `clean.byn` prints.
const CLEAN: &str = "\
wavelet planes: equal
planes added: equal
quietened: equal
no strength: equal
no planes: equal
seven planes: equal
neighbours: equal
no neighbours: equal
one pixel: equal
even rows kept: [ 0.  2.  4. 10. 16.]
odd rows kept: [1. 1. 5. 9. 9.]
one row: [16.]
beside a clear row: [9.  9.  9.  0.5]
noise: 0.0201, then 0.0012
edge: 0.60, then 0.45
";

/// The filters and layers a program calls: nothing changes without a setting, single pixels follow
/// their formulas, the mode and the alpha stay, and wrong settings raise.
#[test]
fn filters_and_layers_keep_the_mode_and_check_their_settings() -> io::Result<()> {
    let found = printed(
        "images-filters",
        include_str!("../fixtures/images/filters.byn"),
        &[],
    )?;
    assert_eq!(found, FILTERS);
    Ok(())
}

/// What `filters.byn` prints. `NumPy` gave the same for the pixels that have a formula.
const FILTERS: &str = "\
RGBA 0 samples changed
RGBA;16 0 samples changed
LA 0 samples changed
RGB 0 samples changed
levels RGB [  0 128 255]
levels, gamma 2 RGB [114 181 228]
levels, turned round RGB [204 127  51]
brightness RGB [190 205 231]
contrast RGB [188 188 188]
hue RGB [204  51 128]
no saturation RGB [128 128 128]
16 bits RGB;16 [  0 128 255]
float RGB;F [  0 128 255]
grey L [114]
speck RGB [  0 255   0]
median RGB [0 0 0]
gaussian RGB [ 0 77  0]
flat RGB [ 51 128 204]
flat, sharper RGB [ 51 128 204]
sharper RGB [ 0 96  0]
half white RGB [188 188 188]
multiply RGB [51 61  0]
screen RGB [255 192 204]
in the picture's mode L;F [151]
on nothing RGBA [255 128   0 255]
on nothing, multiply RGBA [0 0 0 0]
nothing on it RGB [ 51 128 204]
low_input and high_input must differ
gamma must be > 0
a setting must be finite
contrast is -1 to 1, not 1.5
saturation is -1 to 1, not nan
radius must be >= 0
radius must be >= 0
threshold must be >= 0
opacity is 0 to 1, not 1.1
images do not match
";

/// Each program of the reference pages prints what its page says.
#[test]
fn the_reference_programs_print_what_the_page_says() -> io::Result<()> {
    page_holds(
        "images",
        include_str!("../../../../docs/reference/images.md"),
        6,
    )?;
    page_holds(
        "image-filters",
        include_str!("../../../../docs/reference/image-filters.md"),
        2,
    )
}

/// Checks that each of the `count` programs of a reference page, called `title`, prints what the
/// page says.
///
/// # Errors
///
/// As for `printed`.
fn page_holds(title: &str, page: &str, count: usize) -> io::Result<()> {
    let mut programs = 0;
    for part in page.split("```python\n").skip(1) {
        let (program, rest) = part.split_once("```").unwrap_or((part, ""));
        let shown = rest
            .split_once("```text\n")
            .and_then(|(_, after)| after.split_once("```"));
        let expected = shown.map_or("", |(text, _)| text);
        programs += 1;
        let name = format!("{title}-page-{programs}");
        assert_eq!(printed(&name, program, &[])?, expected);
    }
    assert_eq!(programs, count);
    Ok(())
}
