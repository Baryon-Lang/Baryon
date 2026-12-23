//! The filters a program calls from `images.filters`, a family at a time (roadmap 4.8.10). The maths
//! behind them is compared with GIMP in `gimp_images.rs`; these check that each filter hands its
//! settings on, treats every mode alike and refuses wrong settings.

use super::images::{page_holds, printed, printed_beside};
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
color_balance RGB [115  90 230] L [114]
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
stretch_contrast RGBA [  0  52  98 128] [255 236 198 128]
stretch_contrast apart RGBA [  0   0   0 128] [255 255 255 128]
stretch_contrast of numbers RGBA [  0  20  59 128] [255 230 179 128]
stretch_contrast_hsv RGBA [  0   0   0 128] [255 203  98 128]
color_enhance RGBA [  0  77 209 128] [223 170   0 128]
white_balance RGBA [  0   0   0 128] [255 255 255 128]
equalize RGBA [  1   1   1 128] [255 255 255 128]
match_colors RGBA [ 74  86  35 128] [214  90  60 128]
local_threshold RGBA [  0   0   0 128] [255 255 255 128]
letters: 0 pixels wrong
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
zoom_blur RGB [240 240 240] [120 112 106]
circular_blur RGB [242 242 242] [110 102  93]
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

/// The filters for edges, detail and noise give the same at every depth, measure in the units their
/// documentation names, and refuse wrong settings.
#[test]
fn detail_filters_agree_at_every_depth() -> io::Result<()> {
    let found = printed(
        "images-detail",
        include_str!("../fixtures/images/detail.byn"),
        &[],
    )?;
    assert_eq!(found, DETAIL);
    Ok(())
}

/// What `detail.byn` prints.
const DETAIL: &str = "\
high_pass RGB [194 198 201] [120 119 117]
difference_of_gaussians RGB [91 92 93] [58 58 59]
edge RGB [0 0 0] [255 255 255]
edge PREWITT RGB [0 0 0] [47 49 53]
sobel RGB [0 0 0] [151 153 154]
sobel signed RGB [188 188 188] [220 221 222]
laplace RGB [0 0 0] [155 165 175]
dilate RGB [255 255 255] [255 255 255]
erode RGB [100  90  80] [100  90  80]
normal_map RGB [128 128 255] [  6 128 166]
symmetric_nearest_neighbor RGB [149 145 140] [100  90  80]
deinterlace RGB [100  90  80] [100  90  80]
noise_reduction RGB [255 255 255] [100  90  80]
rgb_noise RGB [238 255 233] [ 96 115  69]
hurl RGB [255 255 255] [205 100 229]
pick RGB [100  90  80] [100  90  80]
slur RGB [100  90  80] [100  90  80]
spread RGB [100  90  80] [100  90  80]
distance L;F 5.656854
distance L;F 8.0
distance L;F 4.0
nothing dark 18.0
a dark frame 5.0
gradient L;F 0.1414 towards -2.3562
detail below 0: True
RGB 4 RGB;F True
L 4 L;F True
RGBA;16 4 RGB;F True
added 0.100 left 0.004
True False
hurled 0.25
radius must be >= 0
a setting must be finite
wide must be <= 1000000
amount must be >= 0
across or down must be True
steps is 0 to 10000, not -1
low is 0 to 1, not 2.0
levels is 0 to 256, not 257
a setting must be finite
strength must be >= 0
levels is 1 to 16, not 64
radius is 0 to 1000000, not -1
levels is 1 to 16, not 0
amount is 0 to 1, not 1.5
share is 0 to 1, not 1.5
repeat is 0 to 10000, not -1
share is 0 to 1, not nan
across is 0 to 1000000, not -1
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

/// The programs of the page on detail, edges and noise print what the page says.
#[test]
fn the_page_on_detail_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-detail",
        include_str!("../../../../docs/reference/image-detail.md"),
        2,
    )
}

/// The filters that follow published rules or our own, not GIMP's, give what those rules say.
#[test]
fn own_rules_give_the_numbers_worked_out() -> io::Result<()> {
    let found = printed_beside(
        "images-rules",
        include_str!("../fixtures/images/rules.byn"),
        &[
            (
                "images_blur.byn",
                include_str!("../../library/images_blur.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            (
                "images_edges.byn",
                include_str!("../../library/images_edges.byn"),
            ),
            (
                "images_gauss.byn",
                include_str!("../../library/images_gauss.byn"),
            ),
            (
                "images_hues.byn",
                include_str!("../../library/images_hues.byn"),
            ),
            (
                "images_lens.byn",
                include_str!("../../library/images_lens.byn"),
            ),
            (
                "images_spread.byn",
                include_str!("../../library/images_spread.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_tones.byn",
                include_str!("../../library/images_tones.byn"),
            ),
        ],
        &["motion_in.npy", "motion_out.npy"],
    )?;
    assert_eq!(found, RULES);
    Ok(())
}

/// What `rules.byn` prints.
const RULES: &str = "\
brighter: 0.6000 1.0000
darker: 0.1000 0.0000
contrast 0.5: 0.2000 0.5000 0.8000
contrast -0.5: 0.4000 0.5000 0.6000
contrast 1: 0.0000 0.5000 1.0000
contrast -1: 0.5000 0.5000 0.5000
there and back: 0.4500
red of grey 0.0: 0.4000 0.0000 0.0000
red of grey 0.5: 0.6000 0.7000 0.6000
red of grey 1.0: 1.0000 1.0000 0.6000
alike in all: 0.5000 0.5000 0.3000
lightness kept: 0.6250 0.3750 0.3750 0.5000
5 given up: 0.0000 0.5000 1.0000
6 are not: 0.2500 0.6250 1.0000
three pixels: 0.0000 0.3333 1.0000
gradient: 0.0000 0.2500 0.0000 0.0000 0.5000 0.0000
roberts: 0.0000 0.3536 0.0000 0.0000 0.7071 0.0000
differential: 0.0000 0.5000 0.0000 0.0000 1.0000 0.0000
laplace: 0.0000 0.2500 0.0000 0.0000
zoom: 0.002 at most, 0.0002 on average
zoom outwards, off centre: 0.011 at most, 0.0005 on average
a quarter turn: 0.014 at most, 0.0002 on average
a whole turn, off centre: 0.007 at most, 0.0001 on average
a whole turn and the part inside: 0.001 apart
far away, one colour: True True
";
