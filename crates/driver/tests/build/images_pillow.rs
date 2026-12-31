//! `images.ImageFilter`, `images.ImageOps`, `images.ImageEnhance`, `images.ImageChops` and
//! `images.ImageStat` (roadmap 4.8.39 and 4.8.59), and the methods of `Image` that go with them
//! (4.8.38 and 4.8.59).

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

/// Pasting through a mask, `blend` and `offset` give what they are defined as, in every depth.
#[test]
fn mixes_follow_their_definitions() -> io::Result<()> {
    let found = printed(
        "images-mixes",
        include_str!("../fixtures/images/mixes.byn"),
        &[],
    )?;
    let expected = "\
L True
RGB True
RGBA True
LA;16 True
RGB;16 True
RGB;F True
blend True True True
";
    assert_eq!(found, expected);
    Ok(())
}

/// The methods that everyday scripts use, `ImageStat` and shapes in colours of numbers give Pillow's
/// results on pictures of noise.
#[test]
fn everyday_methods_are_pillows() -> io::Result<()> {
    let found = printed(
        "images-pillow-methods",
        include_str!("../fixtures/images/pillow_methods.byn"),
        &[],
    )?;
    let expected = include_str!("../fixtures/images/pillow_methods.txt");
    assert_eq!(found, expected);
    Ok(())
}

/// The same methods work on 16 bits, floats and palettes, and refuse what makes no sense.
#[test]
fn everyday_methods_take_every_depth_and_refuse_mistakes() -> io::Result<()> {
    let found = printed(
        "images-pillow-methods-deep",
        include_str!("../fixtures/images/pillow_methods_deep.byn"),
        &[],
    )?;
    let expected = include_str!("../fixtures/images/pillow_methods_deep.txt");
    assert_eq!(found, expected);
    Ok(())
}

/// `Image.transform` makes a wide picture and its narrow parts in two ways, which agree, and weighs
/// every 8-bit colour by every alpha as Pillow's formulas say.
#[test]
fn both_ways_of_turning_agree() -> io::Result<()> {
    let found = printed(
        "images-turned-ways",
        include_str!("../fixtures/images/turned_ways.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        "wide and narrow: 0\ntogether and alone: 0\ncolours with alpha: 0\n"
    );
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
        4,
    )
}

/// What `path_names.byn` prints.
const PATH_NAMES: &str = "\
(8, 6) RGB PNG
JPEG
2
shots/none.png
unknown file extension: .what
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
gray -> image has wrong mode
bands -> wrong number of bands
band -> mode mismatch
sizes -> images do not match: (27, 19) and (3, 3)
even -> bad filter size
rank -> bad rank value
radius -> radius must be >= 0
weights -> not enough coefficients in kernel
nothing -> the weights add up to 0: give a scale, such as 1
name -> no filter is called 'SHARP': images.ImageFilter has the names
float -> image has wrong mode: images.filters has blurs for floats
mode -> ModeFilter takes 8 bits a sample: change the mode first
deep -> not supported for mode RGB;16: images.filters has levels, curves and equalize
chops -> images do not match
bits -> bits must be between or equal to 1 and 8
box -> box can't exceed original image size
pixel -> image index out of range
sample -> a sample is 0 to 255, not 256
paste -> images do not match
share -> alpha must be finite
scale -> scale must be a finite number other than 0
offset -> offset must be finite
heavy -> the weights and the offset must be finite, and not too large
sums -> the weights and the offset must be finite, and not too large
[255, 20, 174, 174] [127, 10, 87, 87]
[0, 0, 0, 0] None None
(2, 1, 6, 5) (2, 1, 6, 5)
(5, 0) stays empty
(0, 5) stays empty
";
