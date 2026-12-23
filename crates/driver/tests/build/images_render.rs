//! `images.render` (roadmap 4.8.11): pictures made from numbers alone.

use super::images::page_holds;
use super::images_maths::printed_beside;
use std::io;

/// Noise and cells have the values of the papers' formulas, join as tiles, and refuse settings that
/// make no sense.
#[test]
fn noise_and_cells_follow_their_formulas() -> io::Result<()> {
    let found = printed_beside(
        "images-render-noise",
        include_str!("../fixtures/images/render_noise.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, NOISE);
    Ok(())
}

/// Patterns cover each pixel by the share worked out by hand, and the sets have their known area
/// and symmetry.
#[test]
fn patterns_and_fractals_are_exact() -> io::Result<()> {
    let found = printed_beside(
        "images-render-patterns",
        include_str!("../fixtures/images/render_patterns.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, PATTERNS);
    Ok(())
}

/// Flames against a version in `NumPy`.
#[test]
fn flames_follow_their_paper() -> io::Result<()> {
    let found = printed_beside(
        "images-render-flames",
        include_str!("../fixtures/images/render_flames.byn"),
        &[(
            "images_flames_draw.byn",
            include_str!("../../library/images_flames_draw.byn"),
        )],
        &[],
    )?;
    assert_eq!(found, FLAMES);
    Ok(())
}

/// Spirograph curves, figures of Lissajous and mazes.
#[test]
fn figures_follow_their_formulas() -> io::Result<()> {
    let found = printed_beside(
        "images-figures",
        include_str!("../fixtures/images/figures.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, FIGURES);
    Ok(())
}

/// Even flames, a last map and numbers that sway each other equal a version in `NumPy`.
#[test]
fn flames_are_even_and_rows_sway() -> io::Result<()> {
    let found = printed_beside(
        "images-render-more",
        include_str!("../fixtures/images/render_more.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, MORE);
    Ok(())
}

/// Each program of the reference page prints what the page says.
#[test]
fn the_render_page_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-render",
        include_str!("../../../../docs/reference/image-render.md"),
        9,
    )
}

/// What `render_noise.byn` prints. The lines of `noise` and `cells` agree with a `NumPy` version
/// written from the papers, which differs by at most 0.0000002 anywhere in the pictures.
const NOISE: &str = "\
noise
0.5504 0.4292 0.4346, mean 0.5001
0.8135 0.5300 0.5302, mean 0.4982
0.7073 0.6101 0.6788, mean 0.4087
cells
0.4586 1.3817 0.4684, mean 0.5443
0.9208 1.8029 0.9277, mean 1.1799
0.2516 0.6718 0.1702, mean 0.7692
[[104 195 113]
 [  2 181  43]
 [111 101 187]]
tiles join as smoothly as pixels inside
True
False
True
False
True
a wider picture goes on
0.0
0.0
a whole turn, and half of one
True
True
fine octaves are left out 0.0
cells far larger than the picture 0.0
one cell to a tile 0.0
what is refused
a picture has at least one pixel, not 0 by 9
scale is at least 2 pixels, not 1.9
there is at least 1 octave, not 0
roughness is 0 to 1, not 1.5
turn must be finite
(150, 90)
rank is 1, 2 or 3, not 4
(150, 90)
norm is at least 1, not 0.5
";

/// What `render_patterns.byn` prints.
const PATTERNS: &str = "\
tiles of 2.5 pixels, half covered ones as light
[[255 255 188   0   0 255 255 188]
 [  0   0 188 255 255   0   0 188]]
[0. 1. 1. 0. 0. 1.]
lines
[[1.  1.  1.  1.  1.  1.  1. ]
 [1.  0.  0.  1.  0.  0.  1. ]
 [1.  0.5 0.5 1.  0.5 0.5 1. ]
 [1.  0.5 0.5 1.  0.5 0.5 1. ]]
[0. 0. 0. 0.] [1. 0. 0. 1.]
0.58 is 0.58
ripples
True
sets
area 1.51, 1.51 by the literature
0.0
[0.01528766 1.         1.         1.         0.01528766]
1.5288 is 1.5288
0.0
colours by brightness
[[0.  0.  0.  1. ]
 [0.5 0.  0.  1. ]
 [1.  0.  0.  1. ]
 [1.  0.5 0.5 1. ]
 [1.  1.  1.  1. ]
 [1.  1.  1.  1. ]]
[0. 0. 0. 0. 1. 1.]
what is refused
a pattern repeats after 1 pixel or more, not 0.5
a pattern must be finite
a pattern begins at most 1e9 pixels aside
a pattern begins at most 1e9 pixels aside
a line is at most a step wide, not 4.5
ripples need a centre
a pattern must be finite
width is above 0, not 0.0
there is at least 1 round, not 0
a place in the plane must be finite
repeats is above 0, not 0.0
";

/// What `render_flames.byn` prints. The numbers up to the triangle are those of a version in
/// `NumPy` with the same random numbers.
const FLAMES: &str = "\
linear -0.800000000 0.600000000 0.500000000 -1.200000000
sinusoidal -0.717356091 0.564642473 0.479425539 -0.932039086
spherical -0.800000000 0.600000000 0.295857988 -0.710059172
swirl -0.997358171 0.072640746 0.353745942 -1.250945166
horseshoe 0.280000000 -0.960000000 -0.915384615 -0.923076923
polar -0.295167235 0.000000000 0.874334084 0.300000000
handkerchief 0.072640746 -0.348995404 -1.022520408 0.160780498
heart -0.800000000 -0.600000000 -0.541044870 1.182061948
disc -0.000000000 0.295167235 -0.707351132 -0.513920680
spiral 1.441470985 -1.340302306 0.031139433 0.090089658
hyperbolic -0.800000000 0.600000000 0.295857988 -1.200000000
diamond -0.432241845 0.504882591 0.102884165 -0.889438325
ex -0.042123568 0.042890172 -0.630140780 -0.635059401
julia -0.894427191 0.447213595 0.223606798 1.118033989
bent -1.600000000 0.600000000 0.500000000 -0.600000000
fisheye 0.600000000 -0.800000000 -1.043478261 0.434782609
exponential -0.051080166 0.157208585 -0.490693611 0.356509777
power 0.600000000 -0.800000000 -1.021085855 0.425452440
cosine -0.959061508 0.374215586 0.000000000 1.509461355
RGBA;F (60, 100)
0.84015 0.56863
0.79096 0.57088
0.78221 0.57177
0.78221 0.58713
0.86800 0.47059
0.80831 0.54794
0.77993 0.53667
0.79424 0.53725
0.84084 0.53333
0.86085 0.56078
2010.9897 1547.1881 1.0
triangle 0.0 0.0 True
far 0.0
no map -> ValueError(message='a flame needs a map with a weight above 0')
no pixel -> ValueError(message='a picture has at least one pixel, not 0 by 4')
a map with nan -> ValueError(message='the numbers of a map must be finite')
a share of nan -> ValueError(message='the numbers of a map must be finite')
a weight below 0 -> ValueError(message='a weight is at least 0, not -1.0')
no weight -> ValueError(message='a flame needs a map with a weight above 0')
a shade of 2 -> ValueError(message='a shade is from 0 to 1, not 2.0')
no colour -> ValueError(message=\"unknown color specifier: 'reddish'\")
width 0 -> ValueError(message='width is above 0, not 0.0')
quality 0 -> ValueError(message='quality is above 0, not 0.0')
quality 1e300 -> ValueError(message='quality is at most 1e6, not 1e+300')
gamma 0 -> ValueError(message='gamma is above 0, not 0.0')
center nan -> ValueError(message='a place in the plane must be finite')
";

/// What `figures.byn` prints: nodes and whether they are near the curve, boxes, lengths in circles,
/// then walls and cells of two mazes, each beside what it should be.
const FIGURES: &str = "\
96 36 120 True
50 20 168 True
105 32 1752 True
3 7 240 True
4.0000 18.0000 16.0000 22.0000
10.000 10.000 90.000 70.000
24 0.999993
430.0 430 391 391
430.0 430 391 391
32.0 M 15,6 L 35,6 M 15,16 L 25,16 M 5,26 L 25,26 M 5,6 L 5,26 M 15,6 L 15,16 M 35,6 L 35,26
radius 0 -> ValueError(message='a size is above 0, not 0.0')
no tooth -> ValueError(message='teeth are from 1 to 10000, not 9 and 0')
a wheel too large -> ValueError(message='a wheel of 9 teeth does not roll in a ring of 9')
a hole of nan -> ValueError(message='a place in a figure must be finite')
a flat figure -> ValueError(message='a size is above 0, not 0.0')
no swing -> ValueError(message='swings are from 1 to 10000, not 0 and 1')
a phase of nan -> ValueError(message='a place in a figure must be finite')
no cell -> ValueError(message='a maze has from 1 to 16 million cells, not 0 by 3')
too many cells -> ValueError(message='a maze has from 1 to 16 million cells, not 100000 by 1000')
cells of 0 -> ValueError(message='a size is above 0, not 0.0')
";

/// What `render_more.byn` prints. The numbers up to the quarters, and those of the coupled maps,
/// are those of a version in `NumPy` with the same random numbers.
const MORE: &str = "\
symmetry 1 RGBA;F 24.72025 15.93610
    0.883432 0.650962
    0.000000 0.000000
    0.000000 0.000000
    0.000000 0.000000
symmetry 3 RGBA;F 1237.16284 1313.86125
    0.977868 0.639404
    0.955901 0.636360
    0.997204 0.372788
    0.946735 0.576493
symmetry -1 RGBA;F 595.33443 533.23934
    0.976240 0.724055
    0.938946 0.763018
    0.948148 0.236312
    0.932217 0.822196
symmetry -4 RGBA;F 1347.78110 1304.07130
    0.973963 0.611675
    0.960158 0.589888
    0.993073 0.427033
    0.960816 0.598905
last RGBA;F 15.20220 8.92134
    0.000000 0.000000
    0.000000 0.000000
    0.000000 0.000000
    0.000000 0.000000
quarters 0.25 0.25
coupled L;F 1367.59874 1367.59874
    0.604936 0.604936
    0.267280 0.267280
    0.532961 0.532961
    0.810003 0.810003
slow L;F 1312.86024 1312.86024
    0.368905 0.368905
    0.360541 0.360541
    0.895394 0.895394
    0.997289 0.997289
[0.934282   0.62279826 0.9698412  0.55849856]
ValueError(message='symmetry is -100 to 100 and not 0, not 0')
ValueError(message='symmetry is -100 to 100 and not 0, not 101')
ValueError(message='the numbers of a map must be finite')
ValueError(message='a picture has at least one pixel, not 0 by 3')
ValueError(message='chaos is 0 to 2, not 2.1')
ValueError(message='chaos is 0 to 2, not nan')
ValueError(message='coupling is 0 to 1, not -0.1')
ValueError(message='steps is 1 to 1000, not 0')
ValueError(message='unseen is 0 to 1000000, not -1')
";
