//! The image library against GIMP 3.2.2 (roadmap 4.8.26): a built program compares what it gives
//! with what GIMP gave for the same pictures, by the pass marks of
//! `docs/design/image-editing-roadmap.md`.
//!
//! GIMP's results, and the scripts that recorded them, are in `tests/fixtures/gimp`; its
//! `README.md` says where the two differ and why. A program cannot import the library's internal
//! files, so the test puts copies of those it needs beside the program.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// What the program prints when every case is within its mark.
const EXPECTED: &str = "\
linear light: within 1e-05
Lab: within 0.01
LCh: within 0.01
HSV: within 1e-05
HSL: within 1e-05
CMYK: within 1e-05
levels: within 1e-05
levels, linear: within 1e-05
levels, backwards: within 1e-05
exposure up: within 1e-05
exposure down: within 1e-05
posterize to 3: within 1e-05
posterize to 8: within 1e-05
threshold: within 1e-05
threshold by luma: within 1e-05
luminance: within 1e-05
luma: within 1e-05
lightness: within 1e-05
average: within 1e-05
value: within 1e-05
invert: within 1e-05
linear invert: within 1e-05
value invert: within 1e-05
saturation up: within 1e-05
saturation down: within 1e-05
sepia: within 1e-05
channel mixer: within 1e-05
channel mixer, preserving: within 1e-05
mono mixer: within 1e-05
mono mixer, preserving: within 1e-05
clip: within 1e-05
curve 1: within 1e-05
curve 2: within 1e-05
curve 3: within 1e-05
curve 4: within 1e-05
curve 5: within 1e-05
curve 6: within 1e-05
hue: within 1e-05
hue and lighter: within 1e-05
hue and darker: within 1e-05
reds with overlap: within 1e-05
cyans: within 1e-05
colorize, lighter: within 1e-05
colorize, darker: within 1e-05
hue in LCh: within 0.01
less chroma: within 0.01
hue and chroma: within 0.01
colder: within 0.5
warmer: within 0.5
colour to alpha 1: within 1e-05
colour to alpha 2: within 1e-05
colour to alpha 3: within 1e-05
stretch together: within 1e-05
stretch apart: within 1e-05
stretch together, perceptual: within 1e-05
stretch apart, perceptual: within 1e-05
stretch in HSV: within 1e-05
colour enhance: within 0.01
equalize, 8 bits: within 1e-05
normal: within 1e-05
lighten: within 1e-05
luma lighten: within 1e-05
screen: within 1e-05
dodge: within 1e-05
addition: within 1e-05
darken: within 1e-05
luma darken: within 1e-05
multiply: within 1e-05
burn: within 1e-05
linear burn: within 1e-05
overlay: within 1e-05
soft light: within 1e-05
hard light: within 1e-05
vivid light: within 1e-05
pin light: within 1e-05
linear light: within 1e-05
hard mix: within 1e-05
difference: within 1e-05
exclusion: within 1e-05
subtract: within 1e-05
grain extract: within 1e-05
grain merge: within 1e-05
divide: within 1e-05
HSV hue: within 1e-05
HSV saturation: within 1e-05
HSL color: within 1e-05
HSV value: within 1e-05
LCh hue: within 0.01
LCh chroma: within 0.01
LCh color: within 0.01
LCh lightness: within 0.01
luminance: within 1e-05
normal, union: within 1e-05
multiply, union: within 1e-05
normal, to backdrop: within 1e-05
multiply, to backdrop: within 1e-05
normal, to layer: within 1e-05
multiply, to layer: within 1e-05
normal, intersection: within 1e-05
multiply, intersection: within 1e-05
gaussian blur: within 1e-05
gaussian blur, across: within 1e-05
box blur: within 1e-05
box blur, wide: within 1e-05
motion blur, level: within 1e-05
motion blur, slanted: within 1e-05
matrix, border none: within 1e-05
matrix, alpha not weighed: within 1e-05
matrix, border loop: within 1e-05
matrix, border black: within 1e-05
matrix, border white: within 1e-05
matrix, normalized: within 1e-05
matrix, negative sum: within 1e-05
matrix, zero sum: within 1e-05
pixelize, offset: within 1e-05
pixelize, square: within 1e-05
pixelize, diamond: within 1e-05
pixelize, round: within 1e-05
gaussian blur, exact: within 1e-05
median: within 1e-05
median, other places: within 1e-05
median, circle: within 1e-05
median, diamond: within 1e-05
median, smallest: within 1e-05
selective gaussian blur: within 1e-05
selective gaussian blur, narrow: within 1e-05
mean curvature, once: within 1e-05
mean curvature, repeated: within 1e-05
lens blur: within 1e-05
lens blur, wide: within 1e-05
lens blur, highlights: within 1e-05
gaussian blur, recursive, even: within 1e-05
gaussian blur, recursive, uneven: within 1e-05
gaussian blur, recursive, turned: within 1e-12
edge, sobel: within 1e-05
edge, prewitt: within 1e-05
edge, laplace: within 1e-05
edge, border loop: within 1e-05
edge, border white: within 1e-05
unsharp mask: within 1e-05
high pass: within 1e-05
difference of gaussians: within 1e-05
sobel: within 1e-05
sobel, across: within 1e-05
sobel, down: within 1e-05
image gradient: within 1e-05
image gradient, direction: within 1e-05
unsharp mask, wide: within 1e-05
unsharp mask, threshold: within 1e-05
high pass, more contrast: within 1e-05
local threshold, plain: within 1e-05
local threshold: within 1e-05
local threshold, a band: within 1e-05
dilate: within 1e-05
erode: within 1e-05
distance map: within 1e-05
distance map, open edges: within 1e-05
distance map, manhattan: within 1e-05
distance map, chebyshev: within 1e-05
distance map, three levels: within 1e-05
distance map, normalized: within 1e-05
distance map, nothing dark: within 1e-05
normal map: within 1e-05
normal map, full z: within 1e-05
normal map, tiled: within 1e-05
parts of HSV: within 1e-05
HSV put together: within 1e-12
parts of HSL: within 1e-05
HSL put together: within 1e-12
parts of CMYK: within 1e-05
CMYK put together: within 1e-12
parts of Lab: within 0.01
Lab put together: within 1e-12
parts of LCh: within 0.01
LCh put together: within 1e-12
parts of BT.601: within 1e-05
BT.601 put together: within 1e-12
parts of BT.709: within 1e-05
BT.709 put together: within 1e-12
gradient map: within 1e-05
palette map: within 1e-05
hues moved: ['200.0', '240.0', '280.0', '31.0', '329.0']
backwards: ['280.0', '240.0', '200.0', '31.0', '329.0']
and back: ['330.0', '0.0', '30.0', '199.0']
rotated red: 0.2000 0.2000 0.8000
rotated green: 0.2000 0.8000 0.2000
rotated grey: 0.5000 0.5000 0.5000
rotated grey, changed: 0.5000 0.2500 0.2500
rotated grey, treated: 0.2500 0.2500 0.5000
one colour: 0.25 0.25 0.25 0
rgb8.png: RGB, equal
rgba8.png: RGBA, equal
grey8.png: L, equal
indexed.png: P, equal
rgb16.png: RGB;16, equal
rgba16.png: RGBA;16, equal
grey16.png: LA;16, equal
";

/// The program with its parts, and copies of the internal files of the library that it calls.
const SOURCES: &[(&str, &str)] = &[
    ("main.byn", include_str!("../fixtures/gimp/marks.byn")),
    ("tones.byn", include_str!("../fixtures/gimp/tones.byn")),
    ("hues.byn", include_str!("../fixtures/gimp/hues.byn")),
    ("signals.byn", include_str!("../fixtures/gimp/signals.byn")),
    (
        "images_signals.byn",
        include_str!("../../library/images_signals.byn"),
    ),
    ("spread.byn", include_str!("../fixtures/gimp/spread.byn")),
    ("blend.byn", include_str!("../fixtures/gimp/blend.byn")),
    ("blur.byn", include_str!("../fixtures/gimp/blur.byn")),
    ("smooth.byn", include_str!("../fixtures/gimp/smooth.byn")),
    ("edges.byn", include_str!("../fixtures/gimp/edges.byn")),
    (
        "images_edges.byn",
        include_str!("../../library/images_edges.byn"),
    ),
    ("local.byn", include_str!("../fixtures/gimp/local.byn")),
    (
        "images_local.byn",
        include_str!("../../library/images_local.byn"),
    ),
    ("maps.byn", include_str!("../fixtures/gimp/maps.byn")),
    ("parts.byn", include_str!("../fixtures/gimp/parts.byn")),
    (
        "images_parts.byn",
        include_str!("../../library/images_parts.byn"),
    ),
    (
        "images_recolor.byn",
        include_str!("../../library/images_recolor.byn"),
    ),
    (
        "images_maps.byn",
        include_str!("../../library/images_maps.byn"),
    ),
    ("lens.byn", include_str!("../fixtures/gimp/lens.byn")),
    (
        "images_lens.byn",
        include_str!("../../library/images_lens.byn"),
    ),
    (
        "images_smooth.byn",
        include_str!("../../library/images_smooth.byn"),
    ),
    (
        "images_areas.byn",
        include_str!("../../library/images_areas.byn"),
    ),
    (
        "images_blur.byn",
        include_str!("../../library/images_blur.byn"),
    ),
    (
        "images_convolved.byn",
        include_str!("../../library/images_convolved.byn"),
    ),
    (
        "images_gauss.byn",
        include_str!("../../library/images_gauss.byn"),
    ),
    (
        "images_tables.byn",
        include_str!("../../library/images_tables.byn"),
    ),
    (
        "images_taps.byn",
        include_str!("../../library/images_taps.byn"),
    ),
    (
        "images_blend.byn",
        include_str!("../../library/images_blend.byn"),
    ),
    (
        "images_spread.byn",
        include_str!("../../library/images_spread.byn"),
    ),
    (
        "images_hues.byn",
        include_str!("../../library/images_hues.byn"),
    ),
    (
        "images_tones.byn",
        include_str!("../../library/images_tones.byn"),
    ),
    (
        "images_colors.byn",
        include_str!("../../library/images_colors.byn"),
    ),
];

/// Every case is within its mark.
#[test]
fn results_are_within_the_marks_of_gimp() -> io::Result<()> {
    let directory = package(
        "gimp-images",
        &[
            ("main.byn", include_str!("../fixtures/gimp/marks.byn")),
            ("tones.byn", include_str!("../fixtures/gimp/tones.byn")),
            ("hues.byn", include_str!("../fixtures/gimp/hues.byn")),
            ("spread.byn", include_str!("../fixtures/gimp/spread.byn")),
            ("blend.byn", include_str!("../fixtures/gimp/blend.byn")),
            ("blur.byn", include_str!("../fixtures/gimp/blur.byn")),
            ("smooth.byn", include_str!("../fixtures/gimp/smooth.byn")),
            ("edges.byn", include_str!("../fixtures/gimp/edges.byn")),
            (
                "images_edges.byn",
                include_str!("../../library/images_edges.byn"),
            ),
            ("local.byn", include_str!("../fixtures/gimp/local.byn")),
            (
                "images_local.byn",
                include_str!("../../library/images_local.byn"),
            ),
            ("maps.byn", include_str!("../fixtures/gimp/maps.byn")),
            ("parts.byn", include_str!("../fixtures/gimp/parts.byn")),
            (
                "images_parts.byn",
                include_str!("../../library/images_parts.byn"),
            ),
            (
                "images_recolor.byn",
                include_str!("../../library/images_recolor.byn"),
            ),
            (
                "images_maps.byn",
                include_str!("../../library/images_maps.byn"),
            ),
            ("lens.byn", include_str!("../fixtures/gimp/lens.byn")),
            (
                "images_lens.byn",
                include_str!("../../library/images_lens.byn"),
            ),
            (
                "images_smooth.byn",
                include_str!("../../library/images_smooth.byn"),
            ),
            (
                "images_areas.byn",
                include_str!("../../library/images_areas.byn"),
            ),
            (
                "images_blur.byn",
                include_str!("../../library/images_blur.byn"),
            ),
            (
                "images_gauss.byn",
                include_str!("../../library/images_gauss.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_blend.byn",
                include_str!("../../library/images_blend.byn"),
            ),
            (
                "images_spread.byn",
                include_str!("../../library/images_spread.byn"),
            ),
            (
                "images_hues.byn",
                include_str!("../../library/images_hues.byn"),
            ),
            (
                "images_tones.byn",
                include_str!("../../library/images_tones.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
        ],
    )?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp");
    for entry in fs::read_dir(fixtures)? {
        let path = entry?.path();
        if let (Some(name), Some("npy" | "png")) = (
            path.file_name(),
            path.extension().and_then(|extension| extension.to_str()),
        ) {
            fs::copy(&path, directory.join(name))?;
        }
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED);
    Ok(())
}
