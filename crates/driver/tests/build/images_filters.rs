//! The filters a program calls from `images.filters`, a family at a time (roadmap 4.8.10). The
//! maths behind them is compared with GIMP in `gimp_images.rs`; these check that each filter hands
//! its settings on, treats every mode alike and refuses wrong settings.

use super::images::{page_holds, printed};
use std::io;

/// `gaussian_blur` gives what the paper's filter gives when it runs far past the edges, and what
/// `ndimage` gives, at sizes around the width of the strips it works in, in every mode.
#[test]
fn the_fast_blur_gives_what_slower_ways_give() -> io::Result<()> {
    let found = printed(
        "images-gauss",
        include_str!("../fixtures/images/gauss.byn"),
        &[],
    )?;
    assert_eq!(found, GAUSS);
    Ok(())
}

/// What `gauss.byn` prints.
const GAUSS: &str = "\
filters and layers, 8 and 16 bits against floats: at most 1 step True
the paper's filter: equal to 1e-6
ndimage: equal to 1e-6
exact, ndimage up to 8 deviations: equal to 1e-6
on its side: equal to 1e-6
8 bits against floats: at most 1 step True
16 bits against floats: at most 1 step True
";

/// Empty edges go, in every mode and whatever clear pixels hide, and half clear pixels become
/// clear, or what `with_layer` makes of them on the colour.
#[test]
fn empty_edges_go_and_half_clear_pixels_are_settled() -> io::Result<()> {
    let found = printed(
        "images-clear-pixels",
        include_str!("../fixtures/images/clear_pixels.byn"),
        &[],
    )?;
    assert_eq!(found, CLEARED);
    Ok(())
}

/// What `clear_pixels.byn` prints.
const CLEARED: &str = "\
half clear pixels
RGBA 5x1 200,100,0,0 200,100,0,0 200,100,0,0 200,100,0,255 200,100,0,255
RGBA 5x1 200,100,0,0 200,100,0,255 200,100,0,255 200,100,0,255 200,100,0,255
RGBA 5x1 200,100,0,0 200,100,0,0 200,100,0,0 200,100,0,0 200,100,0,0
RGBA 5x1 200,100,0,0 240,223,218,255 230,198,188,255 230,198,187,255 200,100,0,255
RGBA 5x1 200,100,0,0 115,55,109,255 146,71,93,255 147,72,92,255 200,100,0,255
RGBA True RGBA [  0   0   0 255 255]
LA True LA [  0   0   0 255 255]
RGBA;16 True RGBA;16 [  0   0   0 255 255]
LA;16 True LA;16 [  0   0   0 255 255]
RGBA;F True RGBA;F [  0   0   0 255 255]
True True
RGB RGB RGB
empty edges
RGB (180, 130) (40, 50) True True True
L (180, 130) (40, 50) True True True
RGBA (180, 130) (40, 50) True True True
RGB;16 (180, 130) (40, 50) True True True
RGBA;F (180, 130) (40, 50) True True True
(251, 150) (180, 130)
(300, 200)
(220, 160) (4, 1)
(4, 3) RGBA 2x2 43,0,0,255 46,0,0,0 | 83,0,0,0 86,0,0,9
(7, 5) (7, 5)
(0, 5) (1, 1)
refused
tolerance is 0 to 1, not 1.5
threshold is 0 to 1, not -0.1
unknown color specifier: 'whitish'
unknown color specifier: 'whitish'
";

/// `median_blur` counts the samples of 8-bit and 16-bit pictures and puts those of float ones in
/// order, tile by tile:
/// both give the same, with every alpha, and where the circle is larger than the picture.
#[test]
fn counting_and_sorting_find_the_same_medians() -> io::Result<()> {
    let found = printed(
        "images-ranks",
        include_str!("../fixtures/images/ranks.byn"),
        &[],
    )?;
    assert_eq!(found, RANKS);
    Ok(())
}

/// What `ranks.byn` prints.
const RANKS: &str = "\
1 by 1: 24 pixels, 0 samples differ
7 by 2: 336 pixels, 0 samples differ
1 by 13: 312 pixels, 0 samples differ
24 by 19: 10944 pixels, 0 samples differ
300 by 20: 24000 pixels, 0 samples differ
20 by 300: 24000 pixels, 0 samples differ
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
radius is 0 to 1000, not -1
threshold must be >= 0
opacity is 0 to 1, not 1.1
images do not match
";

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

/// Levels and curves change the one channel that is named and leave the others to the bit, at every
/// depth, and an error names the channels a picture has. Boxes of whole numbers select what those
/// of floats do, and a selection knows its bounds.
#[test]
fn one_channel_is_changed_and_a_selection_has_bounds() -> io::Result<()> {
    let found = printed(
        "images-photo-jobs",
        include_str!("../fixtures/images/photo_jobs.byn"),
        &[],
    )?;
    assert_eq!(found, PHOTO_JOBS);
    Ok(())
}

/// What `photo_jobs.byn` prints.
const PHOTO_JOBS: &str = "\
L True 2 of 2
LA True 8 of 8
RGB True 18 of 18
RGBA True 32 of 32
I;16 True 2 of 2
RGB;16 True 18 of 18
LA;F True 8 of 8
RGBA;F True 32 of 32
P RGB
a picture in mode L has no channel \"B\", only \"L\"
a picture in mode L has no channel \"A\", only \"L\"
a picture in mode L has no channel \"r\", only \"L\"
a picture in mode LA;16 has no channel \"B\", only \"L\", \"A\"
LA;16 A changed
a picture in mode LA;16 has no channel \"r\", only \"L\", \"A\"
RGB B changed
a picture in mode RGB has no channel \"A\", only \"R\", \"G\", \"B\"
a picture in mode RGB has no channel \"r\", only \"R\", \"G\", \"B\"
a picture in mode RGBA has no channel \"L\", only \"R\", \"G\", \"B\", \"A\"
True
True
True
(5, 6, 31, 27) (3, 4, 35, 28)
(4, 2, 8, 9)
(0, 0, 40, 30)
(39, 29, 40, 30)
True True 40 30
(26, 21)
a selection of nothing has no bounds
a box is left, top, right, bottom
";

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
[134, 130, 81] I;16 RGB;16 [ 51 128 204]
[134, 59, 193] I;16 RGB;16 [ 51 128 204]
parts and colours that differ from those of floats: 0
True True True True True 1 radius is 0 to 1000, not 1001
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

/// White Balance and Stretch Contrast look up the samples of a large picture, and give each the
/// sample that they work out pixel by pixel in a small one. Selective Blur, which works on a wide
/// row in pieces, gives each part of a picture what it gives the part alone.
#[test]
fn large_pictures_stretch_as_small_ones_do() -> io::Result<()> {
    let found = printed(
        "images-tiled",
        include_str!("../fixtures/images/tiled.byn"),
        &[],
    )?;
    assert_eq!(found, TILED);
    Ok(())
}

/// What `tiled.byn` prints: for each filter the samples that differ, and those of a tile that the
/// filter changed, and then for `selective_blur` the samples that differ and all of them.
const TILED: &str = "\
RGB 0/2694 0/2694 0/2688 0/2681 0/2669
RGBA 0/2694 0/2694 0/2688 0/2681 0/2669
L 0/900 0/900 0/900 0/884 0/884
LA 0/900 0/900 0/900 0/884 0/884
RGB;16 0/10800 0/10800 0/10800 0/10799 0/10800
RGBA;16 0/10800 0/10800 0/10800 0/10799 0/10800
I;16 0/3600 0/3600 0/3600 0/3600 0/3600
RGB 0/38880
RGBA 0/51840
L 0/12960
LA 0/25920
";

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

/// The blurs and the filters that work on an area give the same at every depth, leave a flat
/// picture flat up to its edges, and refuse wrong settings.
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

/// A picture without a pixel comes back from every filter as it is.
#[test]
fn filters_leave_empty_pictures_alone() -> io::Result<()> {
    let found = printed(
        "images-empty",
        include_str!("../fixtures/images/empty.byn"),
        &[],
    )?;
    assert_eq!(found, "1830 pictures without a pixel\n");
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
27 steps True True
no width (0, 5)
tiled pictures that differ: 0
low as high: True
low as high: True
low as high: True
mask 0 255 187 187
focus 0 255 187 187
blocks [0 0 0] [200 100  50]
round blocks [124 255] [124 255] 8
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
8 bits apart from 16: 0
8 bits apart from 16: 0
8 bits apart from 16: 0
8 bits apart from 16: 0
sobel of RGBA apart from floats: 0
deinterlace of RGBA apart from floats: 0
normal_map of RGBA apart from floats: 0
sobel of L apart from floats: 0
deinterlace of L apart from floats: 0
normal_map of L apart from floats: 0
sobel of RGBA;16 apart from floats: 0
deinterlace of RGBA;16 apart from floats: 0
normal_map of RGBA;16 apart from floats: 0
sobel of I;16 apart from floats: 0
deinterlace of I;16 apart from floats: 0
normal_map of I;16 apart from floats: 0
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

/// A pixel that is not a number spoils only the results that `sobel` works out from it: not its own,
/// and with one direction not those beside it.
#[test]
fn sobel_keeps_a_missing_pixel_to_its_neighbours() -> io::Result<()> {
    let program = "\
from math import nan

from images import Image
from images.filters import sobel


def main() -> Raises[None, ValueError]:
    numbers = Array.fill((5, 5), f32(0.5))
    numbers[2, 2] = f32(nan)
    picture = Image.fromarray(numbers)
    for made in [sobel(picture), sobel(picture, down=False), sobel(picture, across=False)]:
        found = made.to_array(f32)
        print([(row, column) for row in range(5) for column in range(5)
               if found[row, column, 0] != found[row, column, 0]])
";
    assert_eq!(
        printed("images-sobel-nan", program, &[])?,
        "\
[(1, 1), (1, 2), (1, 3), (2, 1), (2, 3), (3, 1), (3, 2), (3, 3)]
[(1, 1), (1, 3), (2, 1), (2, 3), (3, 1), (3, 3)]
[(1, 1), (1, 2), (1, 3), (3, 1), (3, 2), (3, 3)]
"
    );
    Ok(())
}

/// Each program of the page on colours prints what the page says.
#[test]
fn the_page_on_colours_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-colors",
        include_str!("../../../../docs/reference/image-colors.md"),
        5,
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

/// Each filter that bends a picture shows at each place what its formula says, in every mode, and
/// does not mind what lies past the edges or a number far too large.
#[test]
fn bent_pictures_show_what_the_formulas_say() -> io::Result<()> {
    let found = printed(
        "images-distorts",
        include_str!("../fixtures/images/distorts.byn"),
        &[],
    )?;
    assert_eq!(found, BENT);
    Ok(())
}

/// What `distorts.byn` prints.
const BENT: &str = "\
where pixels come from, in hundredths of a pixel
ripple 0 of 15328
ripple down 0 of 15328
waves 0 of 15328
whirl 0 of 15328
pinch 3 of 15328
lens 0 of 15328
sphere 0 of 15328
hollow 0 of 15180
column 0 of 15328
mirrors 0 of 15328
glass 0 of 15328
ring 2 of 14944
waves shapes 5.87 5.43 -5.87 4.20 3.80 -4.20 2.10 6.10 -5.90
nothing done, and undone
True True True True True True True True
65 of 15328
1 of 7808
26 of 7808
past the edges
[0, 0, 0] [0, 0, 0, 0] [0 0 0 0] [255   0   0 255]
[255, 0, 0] [255, 0, 0, 255] [255   0   0 255] [255   0   0 255]
[255, 0, 0] [255, 0, 0, 255] [255   0   0 255] [255   0   0 255]
[0, 0, 0] [0, 0, 0, 255] [  0   0   0 255] [255   0   0 255]
[255, 255, 255] [255, 255, 255, 255] [255   0   0 255] [255 255 255 255]
[0, 0, 0, 0] [255, 0, 0, 255]
in every mode
L True L True False
LA True LA True False
RGBA True RGBA True False
I;16 True I;16 True False
RGB;16 True RGB;16 True False
RGBA;F True RGBA;F True False
160 -9 9
True True
(1, 1) (1, 1) (1, 1) (1, 1) (1, 1) (1, 1)
(1, 5) (1, 5) (1, 5) (1, 5) (1, 5) (1, 5)
(0, 4) (0, 4) (0, 4) (0, 4) (0, 4) (0, 4)
[255, 0, 0] [255, 0, 0] [0, 0, 0] [255, 0, 0] [0, 0, 0] (40, 40) (40, 40)
refused
period must be > 0, not 0.0
a setting must be finite
period must be > 0, not -1.0
aspect must be > 0, not 0.0
pinch is -1 to 1, not 1.5
radius must be > 0, not 0.0
main is -1 to 1, not 2.0
zoom must be > 0, not 0.0
depth is 0 to 1, not 1.1
curvature is 0 to 1, not -0.1
mirrors is 1 to 1000, not 0
a setting must be finite
refraction is 1 to 100, not 0.9
amount is 0 to 1000000, not -1
a seed is at least 0, not -1
";

/// Reliefs have the shades of their slopes, engravings and prints the light of the picture, and
/// tiles their number, joints and lit edges, in every mode.
#[test]
fn prints_and_tiles_keep_to_their_rules() -> io::Result<()> {
    let found = printed(
        "images-prints",
        include_str!("../fixtures/images/prints.byn"),
        &[],
    )?;
    assert_eq!(found, PRINTS);
    Ok(())
}

/// What `prints.byn` prints.
const PRINTS: &str = "\
relief True
flat 0.7071 0.7071 True
engraved
0.000 0.130 0.500 1.000 
[100, 100, 100, 0, 0, 0, 0, 100, 100, 100, 100, 20, 20, 100]
printed
BLACK ROUND True
BLACK EUCLIDEAN True
BLACK DIAMOND True
BLACK LINE True
BLACK CROSS True
WHITE ROUND True
WHITE EUCLIDEAN True
WHITE DIAMOND True
WHITE LINE True
WHITE CROSS True
RGB ROUND True
RGB EUCLIDEAN True
RGB DIAMOND True
RGB LINE True
RGB CROSS True
CMYK ROUND True
CMYK EUCLIDEAN True
CMYK DIAMOND True
CMYK LINE True
CMYK CROSS True
black True
dots True 0.0 1.0
on a screen
rgbrgb rgbrgb rgbrgb rgbrgb 0.3333
rgbrgb gbrgbr brgbrg rgbrgb 0.3333
rgbrgb rgb--- rgbrgb ---rgb 0.3125
tiles
SQUARES 36 True 0.64
SQUARES 52 True 0.64
HEXAGONS 52 True 0.64
HEXAGONS 58 True 0.62
OCTAGONS 85 True 0.57
OCTAGONS 83 True 0.57
TRIANGLES 36 True 0.64
TRIANGLES 41 True 0.67
['0.000', '0.302', '0.250', '0.052', '0.000']
['1.000', '0.000', '0.000']
painted True
seeds True False
variation True True
in every mode
['L', 'RGB'] True
['LA', 'RGBA'] True
['RGB'] True
['RGBA'] True
['I;16', 'RGB;16'] True
['RGB;16'] True
['RGBA;F'] True
[128, 128, 128, 128, 128, 128, 128, 128]
[0, 0, 0, 0, 0, 0, 0, 0]
True True True True (30, 20) (30, 20) (30, 20) (30, 20)
refused
a setting must be finite
elevation is above 0 to 90, not 0.0
elevation is above 0 to 90, not nan
a setting must be finite
height is 2 to 1000000, not 1
period must be >= 1, not 0.5
period must be >= 1, not inf
a setting must be finite
black is 0 to 1, not 1.5
size must be >= 2, not 1.0
height must be >= 0
neatness is 0 to 1, not 2.0
a setting must be finite
unknown color specifier: 'reddish'
a seed is at least 0, not -1
";

/// The program of the page on prints prints what the page says.
#[test]
fn the_page_on_prints_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-prints",
        include_str!("../../../../docs/reference/image-prints.md"),
        1,
    )
}

/// Wind, spreading colours, blinds, bent sheets and curled pages show at each place what their
/// rules say, in every mode.
#[test]
fn wind_and_sheets_keep_to_their_rules() -> io::Result<()> {
    let found = printed(
        "images-sheets",
        include_str!("../fixtures/images/sheets.byn"),
        &[],
    )?;
    assert_eq!(found, SHEETS);
    Ok(())
}

/// What `sheets.byn` prints.
const SHEETS: &str = "\
one long['0.00', '1.00', '0.50', '0.00'] ['0.00', '1.00', '0.50', '0.00'] 
trails 1 12 True
blast True True 0 1.0
dark 0.0 True True 0.0
from the right True
faint True
spread [True, True, True, True, True]
[10, 200, 30, 255] [0, 0, 0, 0] [0, 0, 0, 0] [10, 200, 30, 255] True
blinds True [(0, 0)]
['240.0/1.0', '5.0/1.0', '21.0/1.0', '35.0/1.0', '240.0/1.0', '45.0/1.0']
['0.0/0.0', '11.0/1.0', '31.0/1.0', '0.0/0.0', '71.0/1.0']
curves True
['0.0/0.0', '41.8/1.0', '0.0/0.0', '21.0/1.0', '140.7/1.0', '80.8/1.0']
crossed [(0, 0)]
page RGBA;F (240, 160)
20.5/1.0 20.5  202.3/1.0 202.3  183.3/1.0 183.3  171.8/1.0 171.8  0.0/0.0 145.5  
True True True True
[255, 0, 0, 255] [255, 0, 0, 255]
[23, 12, 0] True
in every mode
['L', 'LA'] True
['LA'] True
['RGB', 'RGBA'] True
['RGBA'] True
['I;16', 'LA;16'] True
['RGB;16', 'RGBA;16'] True
['RGBA;F'] True
True True True True (30, 20) (30, 20) (30, 20)
refused
strength is 1 to 1000000, not 0
threshold is 0 to 1, not nan
a seed is at least 0, not -1
rate is 0 to 1, not 2.0
low must be <= high, not 0.5 and 0.4
angle is 0 to 90, not 91.0
slats is 1 to 1000000, not 0
border is NONE, BLACK or WHITE here
a curve needs a point
the points of a curve must go from left to right
a point is 0 to 1, not 1.5
border is NONE, BLACK or WHITE here
size is 0 to 1, not 1.1
radius must be >= 1, not 0.0
a setting must be finite
angle is 0 to 90, not nan
unknown color specifier: 'reddish'
see_through is 0 to 1, not -0.1
";

/// Pictures seen through a map, a sphere or a formula show at each place what their rules say, in
/// every mode.
#[test]
fn mapped_pictures_keep_to_their_rules() -> io::Result<()> {
    let found = printed(
        "images-mapped",
        include_str!("../fixtures/images/mapped.byn"),
        &[],
    )?;
    assert_eq!(found, MAPPED);
    Ok(())
}

/// What `mapped.byn` prints.
const MAPPED: &str = "\
relief True True True True
bent True True True False
tiled True True
dim 0.7071
pulled, in hundredths of a pixel
210 19.41 0 of 25404  160 7.65 0 of 26680  110 -4.12 0 of 27144  60 -15.88 0 of 25752  
down 0 of 25960
polar 57 of 11872
clear True
spheres
planet 7 of 28610
turned 7 of 28610
tunnel 3 of 28610
camera 0 of 28800
up 3 of 28570
formulas
fractal True 0 of 21504 0 of 26854 True
illusion -0.00 -0.00 0.00 0.00 True
in every mode
L True True
LA True True
RGB True True
RGBA True True
I;16 True True
RGB;16 True True
RGBA;F True True
True True True True (30, 20) (30, 20) (30, 20) (30, 20)
refused
a setting must be finite
elevation is above 0 to 90, not 0.0
water is 0 to 1, not 2.0
ambient is 0 to 1, not -1.0
images do not match
a setting must be finite
zoom must be > 0, not 0.0
a setting must be finite
view is above 0 to below 180, not 180.0
area must have a width and a height
depth is 0 to 1000, not -1
a setting must be finite
bailout must be >= 0, not -1.0
copies is 1 to 1000, not 0
";

/// The program of the page on mapping prints what the page says.
#[test]
fn the_page_on_mapping_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-mapping",
        include_str!("../../../../docs/reference/image-mapping.md"),
        1,
    )
}

/// The programs of the page on bending print what the page says.
#[test]
fn the_page_on_bending_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-distorts",
        include_str!("../../../../docs/reference/image-distorts.md"),
        2,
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

/// Each program of the page on filters and layers prints what the page says.
#[test]
fn the_page_on_filters_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-filters",
        include_str!("../../../../docs/reference/image-filters.md"),
        3,
    )
}

/// The program of the guide for GIMP's users prints what the guide says.
#[test]
fn the_guide_from_gimp_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "coming-from-gimp",
        include_str!("../../../../docs/guide/coming-from-gimp.md"),
        1,
    )
}
