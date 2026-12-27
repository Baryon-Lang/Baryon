//! The drawings and paintings of `images.filters`, as in GIMP's Artistic menu (roadmap 4.8.10.14).

use super::images::{page_holds, printed};
use std::io;

/// Ink lies on the dark side of an edge, oil keeps edges and melts specks, squares of paper hide as
/// much as they should and glass bricks show the right columns, modes and sizes are those the page
/// promises, and what cannot be is refused.
#[test]
fn drawings_and_paintings_follow_their_rules() -> io::Result<()> {
    let found = printed(
        "images-paints",
        include_str!("../fixtures/images/paints.byn"),
        &[],
    )?;
    assert_eq!(found, PAINTS);
    Ok(())
}

/// What `paints.byn` prints.
const PAINTS: &str = "\
flat [51, 102, 153] [255, 255, 255]
drawn 64 True [192, 192, 192]
copied 255 True [255, 255, 255]
hard [0, 192] 3 2
faint True 255
edge [64, 85, 185, 192, 192]
soft True True
speck True 255
hidden [255, 0, 0, 255] 0
none [16, 32, 48]
covered True True
thin True True
seeds True False
columns [(9, 188), (14, 188), (15, 188), (20, 188)]
rows [6, 7, 11, 12]
whole [64, 64, 64]
L True
LA True
RGB True
RGBA True
I;16 True
RGBA;16 True
RGB;F True
(0, 5) (0, 5) (0, 5) (0, 5) (0, 5)
RGB
radius must be >= 0
black is 0 to 1, not 1.5
a setting must be finite
sharpness is 0 to 1, not 2.0
white is 0 to 1, not -0.5
radius must be <= 1000000
sharpness is 0 to 100, not nan
size must be >= 2, not 0.5
opacity is 0 to 1, not 2.0
unknown color specifier: 'no colour'
a seed is at least 0, not -1
width is 1 to 1000000, not 0
height is 1 to 1000000, not 2000000
";

/// The program of the page on paintings prints what the page says.
#[test]
fn the_page_on_paintings_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-paintings",
        include_str!("../../../../docs/reference/image-paintings.md"),
        1,
    )
}
