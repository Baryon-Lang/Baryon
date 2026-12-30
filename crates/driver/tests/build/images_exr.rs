//! `OpenEXR` files (roadmap 4.8.20): opened as the official library opens them, damaged ones
//! refused, and written.

use super::images::page_holds;
use super::images_maths::printed_beside;
use std::io;

/// Every kind of file opens with the numbers that `record_exr.py` recorded from the official library:
/// each way of packing, lines and tiles, one part and three, and a window beside the picture. What
/// is not supported and what is damaged is an `OSError` that says `OpenEXR`.
#[test]
fn exr_files_open_as_in_the_official_library() -> io::Result<()> {
    let found = printed_beside(
        "images-exr",
        include_str!("../fixtures/images/exr.byn"),
        &[],
        &[
            "exr.npy",
            "exr_sizes.npy",
            "exr_channels.npy",
            "exr_black.npy",
        ],
    )?;
    assert_eq!(found, PRINTED);
    Ok(())
}

/// What `exr.byn` prints.
const PRINTED: &str = "\
0  ['B', 'G', 'R'] (0, 0) (37, 35) (37, 35)
1  ['A', 'Y', 'Z', 'lamp.R', 'object'] (0, 0) (19, 34) (19, 34)
2  ['A', 'B', 'G', 'R'] (0, 0) (37, 20) (37, 20)
24  ['Y'] (0, 0) (148, 148) (148, 148)
28  ['B', 'G', 'R'] (-7, -4) (37, 20) (40, 24)
29 red ['R'] (0, 0) (5, 4) (11, 9)
29 left ['left.A', 'left.B', 'left.G', 'left.R'] (0, 0) (11, 9) (11, 9)
29 grey ['Y'] (0, 0) (3, 6) (11, 9)
30 OpenEXR file: compression DWAA is not supported
31 OpenEXR file: compression DWAB is not supported
32 OpenEXR file: compression HTJ2K256 is not supported
33 OpenEXR file: compression ZSTD is not supported
channels compared: 113 True
LA;F True
RGB;F (40, 24) EXR
True 0.0 0.0
L;F (11, 9) RGBA;F
OpenEXR file: it has no channels R, G and B or Y, only R: use `images.exr`
OpenEXR file: it has 3 pages, counted from 0, and page 3 was asked for
no channel Z: the part has R
no channel was asked for
OpenEXR file: it is 5 by 4, more than the limit of 19 pixels
black: (40, 6000, 1) 1120 True
damaged: 816 True True
";

/// A picture and any channels open again as they were saved, in files that the official library was
/// seen to read, and what a file cannot hold is said.
#[test]
fn exr_files_open_as_they_were_written() -> io::Result<()> {
    let found = printed_beside(
        "images-exr-saved",
        include_str!("../fixtures/images/exr_saved.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, SAVED);
    Ok(())
}

/// What `exr_saved.byn` prints.
const SAVED: &str = "\
the same: 48
clear: -0.0
['Z', 'a', 'depth', 'lamp.G'] (-3, 5) (21, 35) (30, 50)
True True 2932643504
['Z', 'a', 'depth', 'lamp.G'] (-3, 5) (21, 35) (30, 50)
True True 3530030629
['Z', 'a', 'depth', 'lamp.G'] (-3, 5) (21, 35) (30, 50)
True True 3899779030
['Z', 'a', 'depth', 'lamp.G'] (-3, 5) (21, 35) (30, 50)
True True 2505300156
[1.0, 1.0, 1.001953125, 65504.0, 65504.0, inf, 5.960464477539063e-08, 0.0, -0.0]
RGBA;F [0.2159, 0.0, 1.0, 0.251]
RGBA;F [128, 0, 255, 64]
[0.6885, 0.0, 1.3533, 0.251]
L;F RGBA;F
a picture of mode RGBA holds no light: it needs floats
stops must be a number
1 names for 2 channels
two channels are called R
\"\" cannot be the name of a channel
\"a b\" cannot be the name of a channel
the corner or the size shown is out of range
compress_level is from 0 to 9
cannot write mode RGB as OpenEXR, which holds light: change it first, `to_light(image)` of `images.exr`
cannot write mode LA as OpenEXR, which holds light: change it first, `to_light(image)` of `images.exr`
cannot write mode RGB;16 as OpenEXR, which holds light: change it first, `to_light(image)` of `images.exr`
";

/// The programs of the reference page print what the page shows.
#[test]
fn the_page_of_exr_files_holds() -> io::Result<()> {
    page_holds(
        "image-exr",
        include_str!("../../../../docs/reference/image-exr.md"),
        2,
    )
}
