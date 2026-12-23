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

/// The colour filters that look at the whole picture give the same at every depth, keep the alpha
/// and find every letter on a page lit from one side.
#[test]
fn whole_picture_filters_agree_at_every_depth() -> io::Result<()> {
    let found = printed(
        "images-balance",
        include_str!("../fixtures/images/balance.byn"),
        &[],
    )?;
    assert_eq!(found, BALANCE);
    Ok(())
}

/// What `balance.byn` prints.
const BALANCE: &str = "\
nothing RGBA [ 60  70  90 128] [190 177 151 128]
stretch_contrast RGBA [  0  52  98 128] [255 236 198 128]
stretch_contrast apart RGBA [  0   0   0 128] [255 255 255 128]
stretch_contrast of numbers RGBA [  0  20  59 128] [255 230 179 128]
stretch_contrast_hsv RGBA [  0   0   0 128] [255 203  98 128]
color_enhance RGBA [  0  77 209 128] [223 170   0 128]
white_balance RGBA [  0   0   0 128] [255 255 255 128]
equalize RGBA [  1   1   1 128] [255 255 255 128]
shadows RGBA [ 71  83 106 128] [196 183 156 128]
highlights RGBA [ 58  68  87 128] [165 154 131 128]
match_colors RGBA [ 74  86  35 128] [214  90  60 128]
local_threshold RGBA [  0   0   0 128] [255 255 255 128]
letters: 0 pixels wrong
shadows is -3 to 3, not 4.0
highlights is -1.5 to 1.5, not -2.0
radius must be >= 0
radius must be >= 0
low must be <= high
";

/// The blurs and the filters that work on an area give the same at every depth, leave a flat picture
/// flat up to its edges, and refuse wrong settings.
#[test]
fn area_filters_agree_at_every_depth() -> io::Result<()> {
    let found = printed(
        "images-areas",
        include_str!("../fixtures/images/areas.byn"),
        &[],
    )?;
    assert_eq!(found, AREAS);
    Ok(())
}

/// What `areas.byn` prints.
const AREAS: &str = "\
box_blur RGB [130 124 118] [130 124 118]
selective_blur RGB [109 100  90] [108  98  89]
mean_curvature_blur RGB [255 255 255] [100  90  80]
pixelize RGB [106  97  89] [106  97  89]
convolve RGB [198 196 194] [134 128 122]
motion_blur RGB [143 137 133] [143 137 133]
zoom_blur RGB [245 245 245] [114 106  98]
circular_blur RGB [241 241 240] [117 109 102]
lens_blur RGB [114 106  99] [114 106  99]
variable_blur RGB [147 142 137] [128 121 115]
focus_blur RGB [112 104  96] [111 103  94]
tileable_blur RGB [141 136 131] [123 116 110]
mask 0 255 187 187
focus 0 255 187 187
blocks [0 0 0] [200 100  50]
past the edge 0
past the edge 255
past the edge 255
radius is 0 to 1000000, not -1
radius is 0 to 1000000, not 9223372036854775807
threshold is 0 to 1, not 1.5
steps is 0 to 10000, not -1
size is 1 to 1000000, not 0
ratio is 0 to 1, not 2.0
unknown color specifier: 'clouds'
weights must have an odd number of rows and columns
divisor must not be 0
length must be <= 1000000
a setting must be finite
factor is -1 to 1, not 2.0
angle is 0 to 360, not -5.0
low must be < high
images do not match
size and aspect must be > 0
midpoint must be > 0 and < 1
radius must be >= 0
";

/// Each program of the page on colours prints what the page says.
#[test]
fn the_page_on_colours_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-colors",
        include_str!("../../../../docs/reference/image-colors.md"),
        3,
    )
}

/// The program of the page on blurs prints what the page says.
#[test]
fn the_page_on_blurs_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-blurs",
        include_str!("../../../../docs/reference/image-blurs.md"),
        1,
    )
}
