//! `images.ImageFilter`, `images.ImageOps`, `images.ImageEnhance` and `images.ImageChops` (roadmap
//! 4.8.39), and the methods of `Image` that go with them (4.8.38).

use super::images::{page_holds, printed};
use std::io;

/// 443 calls on pictures of noise in grey, in colour and with alpha give the checksums of Pillow's
/// results.
#[test]
fn filters_and_tools_are_pillows() -> io::Result<()> {
    let found = printed(
        "images-pillow",
        include_str!("../fixtures/images/pillow.byn"),
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/pillow.txt"));
    Ok(())
}

/// 16 bits and floats give what 8 bits give, to the rounding, every error is raised, and a filter
/// of the program's own works.
#[test]
fn every_depth_agrees_and_mistakes_are_refused() -> io::Result<()> {
    let found = printed(
        "images-pillow-deep",
        include_str!("../fixtures/images/pillow_deep.byn"),
        &[],
    )?;
    assert_eq!(found, DEEP);
    Ok(())
}

/// A picture is opened and saved by a `Path` as by text, with the same errors (roadmap 4.8.57).
#[test]
fn a_path_names_a_file() -> io::Result<()> {
    let found = printed(
        "images-path-names",
        include_str!("../fixtures/images/path_names.byn"),
        &[],
    )?;
    assert_eq!(found, PATH_NAMES);
    Ok(())
}

/// Each program of the reference page prints what the page says.
#[test]
fn the_pillow_page_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-pillow",
        include_str!("../../../../docs/reference/image-pillow.md"),
        3,
    )
}

/// What `path_names.byn` prints.
const PATH_NAMES: &str = "\
(8, 6) RGB PNG
JPEG
2
shots/none.png
ValueError(message='unknown file extension: .what')
";

/// What `pillow_deep.byn` prints: how far 16 bits and floats are from 8 bits, in steps of 8 bits,
/// then the errors.
const DEEP: &str = "\
sharpen 0.5 0.5
kernel 0.5 0.5
median 0.0 0.0
smallest 0.0 0.0
largest 0.0 0.0
contrast 0.5 0.5
color 1.0 1.0
fit 1.0 1.0
invert 0.0 0.0
expand 0.0 0.0
blur 1.5
unsharp 2.0
point 0.5
gray -> ValueError(message='image has wrong mode')
bands -> ValueError(message='wrong number of bands')
band -> ValueError(message='mode mismatch')
sizes -> ValueError(message='images do not match')
even -> ValueError(message='bad filter size')
rank -> ValueError(message='bad rank value')
radius -> ValueError(message='radius must be >= 0')
weights -> ValueError(message='not enough coefficients in kernel')
nothing -> ValueError(message='the weights add up to 0: give a scale, such as 1')
name -> ValueError(message=\"no filter is called 'SHARP': images.ImageFilter has the names\")
float -> ValueError(message='image has wrong mode: images.filters has blurs for floats')
mode -> ValueError(message='ModeFilter takes 8 bits a sample: change the mode first')
deep -> ValueError(message='not supported for mode RGB;16: images.filters has levels, curves and equalize')
chops -> ValueError(message='images do not match')
bits -> ValueError(message='bits must be between or equal to 1 and 8')
box -> ValueError(message=\"box can't exceed original image size\")
pixel -> ValueError(message='image index out of range')
sample -> ValueError(message='a sample is 0 to 255, not 256')
paste -> ValueError(message='images do not match')
share -> ValueError(message='alpha must be finite')
scale -> ValueError(message='scale must be a finite number other than 0')
offset -> ValueError(message='offset must be finite')
heavy -> ValueError(message='the weights and the offset must be finite, and not too large')
sums -> ValueError(message='the weights and the offset must be finite, and not too large')
[255, 20, 174, 174] [127, 10, 87, 87]
[0, 0, 0, 0] None None
(2, 1, 6, 5) (2, 1, 6, 5)
(5, 0) stays empty
(0, 5) stays empty
";
