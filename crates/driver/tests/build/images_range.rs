//! Tests of tone mapping and dithering in `images.filters` (roadmap 4.8.6).

use super::images::{page_holds, printed};
use super::images_maths::printed_beside;
use std::io;

/// Each filter against the formulas of its paper.
#[test]
fn tones_and_dots_follow_their_papers() -> io::Result<()> {
    let found = printed_beside(
        "images-range-maths",
        include_str!("../fixtures/images/range_maths.byn"),
        &[
            (
                "images_range.byn",
                include_str!("../../library/images_range.byn"),
            ),
            (
                "images_stress.byn",
                include_str!("../../library/images_stress.byn"),
            ),
            (
                "images_dither.byn",
                include_str!("../../library/images_dither.byn"),
            ),
            (
                "images_gauss.byn",
                include_str!("../../library/images_gauss.byn"),
            ),
            (
                "images_gauss_lines.byn",
                include_str!("../../library/images_gauss_lines.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
        ],
        &[],
    )?;
    assert_eq!(found, MATHS);
    Ok(())
}

/// The filters as a program calls them.
#[test]
fn a_wide_range_fits_every_picture() -> io::Result<()> {
    let found = printed(
        "images-range",
        include_str!("../fixtures/images/range.byn"),
        &[],
    )?;
    assert_eq!(found, RANGE);
    Ok(())
}

/// Each program of the reference page prints what the page says.
#[test]
fn the_range_page_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-range",
        include_str!("../../../../docs/reference/image-range.md"),
        4,
    )
}

/// What `range_maths.byn` prints. The numbers up to the limits are those of the formulas in
/// `NumPy`, with the same random numbers.
const MATHS: &str = "\
adapted 0.1593886 0.8223217 0.2636758
    0.6870152 0.3100765 0.6237310 819.471992
adapted otherwise 0.3117696 0.9150698 0.4599578
    0.7537386 0.4015094 0.7005877 938.863604
stressed 0.0753777 0.6715101 0.1597567
    0.1927489 0.0599965 0.1900340 504.768412
greyed 0.4028745 0.4028745 0.4028745
    0.1542300 0.1542300 0.1542300 608.567951
stressed near 0.0374197 0.4836582 0.0733560
    0.2310348 0.0112792 0.1301016 530.479210
greyed near 0.2586901 0.2586901 0.2586901
    0.0932615 0.0932615 0.0932615 618.919603
diffused 0.0000000 0.0908417 0.0000000
    0.0000000 0.0908417 0.0331048 214.411949
ordered 0.0000000 0.0908417 0.0159963
    0.0000000 0.0000000 0.0331048 224.179980
limits 1.0 8191.0 2048.0
nearest dots 5
0.25 1.00 0.600000
1.00 0.25 0.600000
0.26 1.00 0.600000
";

/// What `range.byn` prints: for each filter a pixel, how many of 255 steps the depths differ by,
/// whether alpha stays, and the same pixel of a grey picture; then what each is for.
const RANGE: &str = "\
tone_map [218 152 213 128] 0 True L 190
stress [173  70 168 128] 0 True L 84
color_to_grey [178 178 178 128] 0 True L 149
retinex [190 102 180 128] 1 True L 175
dither [170   0 170 128] 0 True L 85
bayer [  0   0  85 128] 0 True L 0
blue noise [  0   0  85 128] 0 True L 0
random [  0   0  85 128] 0 True L 0
tone_map [0.         0.32387188 0.6271506  0.77011776 0.940269   1.        ]
desaturate 114 106
color_to_grey 248 172
dither 0.0 1.0 0.001
dither 0.0 1.0 0.005
dither 0.0 1.0 0.000
dither 0.0 1.0 0.003
nan 0.0 4095.0
nan 0.0 4095.0
a part True 65535 0
a long radius 0.0
16 bits 20.0 0 [216 158   9]
16 bits 20.0 0 [175 175 175]
16 bits 0.0 0 [222 124  24]
16 bits 0.0 0 [168 168 168]
one pixel [128 128 128] [112 112 112]
0 brightness is from -8 to 8, not 9.0
1 contrast is above 0 and at most 1, not 0.0
2 chromatic is 0 to 1, not 1.5
3 local is 0 to 1, not nan
4 radius must be >= 0
5 samples is 1 to 1000, not 0
6 rounds is 1 to 1000, not 1001
7 a scale is above 0, not 0.0
8 cut is at least 0 and below 0.5, not 0.5
9 levels is 2 to 256, not 1
10 radius is 0 or at least 1, not 0.3
11 radius is 0 or at least 1, not 0.99
";
