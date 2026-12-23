//! `images.render` (roadmap 4.8.11): pictures made from numbers alone.

use super::images::{page_holds, printed_beside};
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

/// Each program of the reference page prints what the page says.
#[test]
fn the_render_page_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-render",
        include_str!("../../../../docs/reference/image-render.md"),
        5,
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
a line is at most a step wide, not 4.5
ripples need a centre
a pattern must be finite
width is above 0, not 0.0
there is at least 1 round, not 0
a place in the plane must be finite
repeats is above 0, not 0.0
";
