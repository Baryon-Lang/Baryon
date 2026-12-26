//! The filters of `images.filters` that move the pixels of a picture, print it or lay it in pieces,
//! as GIMP's menus Distorts and Map do (roadmap 4.8.10.6 to 4.8.10.10): each shows at each place what
//! its rule says.

use super::images::{page_holds, printed};
use std::io;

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

/// Pictures laid beside themselves, in pieces and in themselves show at each place what their rules
/// say, in every mode.
#[test]
fn pictures_in_pieces_keep_to_their_rules() -> io::Result<()> {
    let found = printed(
        "images-tiles",
        include_str!("../fixtures/images/tiles.byn"),
        &[],
    )?;
    assert_eq!(found, TILES);
    Ok(())
}

/// What `tiles.byn` prints.
const TILES: &str = "\
tile (500, 200) True True True
small 61.0,81.0 61.0,81.0 61.0,81.0 mirrored 179.0,81.0 179.0,81.0 in turn 61.0,81.0 179.0,81.0 179.0,79.0
one True
seamless 120.5,80.5 120.5,80.5 119.5,79.5 119.7,80.5
flat True [[200, 100, 50, 245], [200, 100, 50, 10], [200, 100, 50, 10]]
paper True True False
moved True 20 moved True 20 
gaps RGBA [(0, 255)]
fine (3, 2)
nested 10.5,10.5 11.0,41.0 22.0,42.0 71.0,61.0 True
turned 121.0,39.0 161.0,79.0 60.5,80.5
dark True
row [[255, 0, 0, 255], [255, 0, 0, 128], [255, 0, 0, 64], [0, 0, 0, 0]]
[255, 255, 255] (1, 1) (1, 1) (1, 1) (1, 1) (1, 1)
Width and height must be >= 0
an empty picture fills nothing
count is 1 to 1000000, not 0
across is 1 to 1000000, not 0
down is 1 to 1000000, not 1000001
move is 0 to 1, not 1.5
unknown color specifier: 'no colour'
a seed is at least 0, not -1
scale must be > 0, not 0.0
scale must be > 0, not inf
a setting must be finite
a setting must be finite
times is 0 to 1000, not 1001
fade is 0 to 1, not -0.1
a center is at most 1e9 pictures away
move is 0 to 1, not nan
scale must be > 0, not nan
";

/// The program of the page on pieces prints what the page says.
#[test]
fn the_page_on_pieces_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-tiles",
        include_str!("../../../../docs/reference/image-tiles.md"),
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
