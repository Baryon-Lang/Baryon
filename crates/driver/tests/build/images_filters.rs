//! The filters a program calls from `images.filters`, a family at a time (roadmap 4.8.10). The maths
//! behind them is compared with GIMP in `gimp_images.rs`; these check that each filter hands its
//! settings on, treats every mode alike and refuses wrong settings.

use super::images::{page_holds, printed};
use std::io;

/// The colour adjustments give what their formulas say for one pixel, agree between 8 bits, 16 bits
/// and floats, and keep the alpha.
#[test]
fn colour_adjustments_hand_their_settings_on() -> io::Result<()> {
    let found = printed(
        "images-adjust",
        include_str!("../fixtures/images/adjust.byn"),
        &[],
    )?;
    assert_eq!(found, ADJUST);
    Ok(())
}

/// What `adjust.byn` prints.
const ADJUST: &str = "\
curves RGB [104 201 241] L [190]
exposure RGB [ 73 176 255] L [157]
posterize RGB [ 85 170 170] L [85]
invert RGB [204 127  51] L [141]
value_invert RGB [13 32 51] L [141]
threshold RGB [255 255 255] L [0]
desaturate RGB [123 123 123] L [114]
luma RGB [115 115 115] L [114]
sepia RGB [157 140 109] L [139]
saturation RGB [ 96 126 170] L [114]
mono_mixer RGB [142 142 142] L [114]
channel_mixer RGB [204 128  51] L [114]
hue_saturation RGB [204  51 128] L [114]
hue_saturation of others RGB [ 51 128 204] L [114]
hue_chroma RGB [123 123 123] L [114]
color_balance RGB [140  74 240] L [113]
color_temperature RGB [ 45 130 250] L [115]
colorize RGB [  0 123 169] L [85]
gradient_map RGB [246 131   0] L [140]
palette_map RGB [220  20  60] L [84]
rotate_colors RGB [204  51  51] L [114]
color_to_alpha RGBA [  0  96 191 204] LA [  0 141]
[149, 191, 204] I;16 RGB;16 [ 51 128 204]
[149, 153, 128] I;16 RGB;16 [ 51 128 204]
[241, 164, 0, 101] I;16 RGB;16 [ 51 128 204]
[132, 124, 80] I;16 RGB;16 [ 51 128 204]
[132, 60, 188] I;16 RGB;16 [ 51 128 204]
[114, 178, 83] I;16 RGB;16 [ 51 128 204]
[117, 174, 86] I;16 RGB;16 [ 51 128 204]
a curve needs a point
the points of a curve must go from dark to light
black must be below 2 ** -stops
count is 2 to 65536, not 1
low must be <= high
strength is 0 to 1, not 1.5
scale must be >= 0
a setting must be finite
overlap is 0 to 1, not 2.0
shadows is -1 to 1, not 2.0
a temperature is 2000 to 15000 kelvins, not 1000.0
saturation is 0 to 1, not -0.5
unknown color specifier: 'whitish'
a colour is needed
a sweep is -360 to 360, not 400.0
the model has 3 parts, not 1
below is 0 to 1, not 2.0
";

/// Each program of the page on colours prints what the page says.
#[test]
fn the_page_on_colours_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-colors",
        include_str!("../../../../docs/reference/image-colors.md"),
        2,
    )
}
