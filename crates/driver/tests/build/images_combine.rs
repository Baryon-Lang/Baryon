//! Pictures by depth, film strips and image maps, as in GIMP's menus Combine and Web (roadmap
//! 4.8.10.19).

use super::images::{page_holds, printed};
use std::io;

/// The nearer picture shows, film has its sizes, a page's HTML is safe, and what cannot be is
/// refused.
#[test]
fn pictures_are_put_together_as_asked() -> io::Result<()> {
    let found = printed(
        "images-combine",
        include_str!("../fixtures/images/combine.byn"),
        &[],
    )?;
    assert_eq!(found, COMBINE);
    Ok(())
}

/// What `combine.byn` prints.
const COMBINE: &str = "\
6 [0, 0, 255] 8 [0, 0, 255] 1 [0, 0, 255] 9 [0, 0, 255] 
soft [188, 0, 188] [225, 0, 137] [255, 0, 0]
glass RGBA [255, 0, 0, 128] [0, 0, 0, 0]
endless [0. 0. 1.]
strip (52, 35) RGB [0, 0, 0] [255, 0, 0] [255, 0, 0] [0, 0, 0] [0, 0, 255] [0, 0, 255] [0, 0, 0]
holes [0, 255, 0] [0, 0, 0] [0, 255, 0] [0, 0, 0] [255, 0, 0]
fitted (104, 70)
numbers L (304, 140) True True
LA RGBA I;16 RGB;F (2, 1)
<img src=\"plan.png\" width=\"240\" height=\"120\" alt=\"A house\" usemap=\"#plan\">
<map name=\"plan\">
  <area shape=\"rect\" coords=\"10,20,110,80\" href=\"a.html?x=1&amp;y=2\" alt=\"Kitchen &amp; bath\">
  <area shape=\"circle\" coords=\"160,50,24\" href=\"b.html\" alt=\"The &quot;tower&quot;\">
  <area shape=\"poly\" coords=\"0,0,9,0,0,9\" href=\"c.html\" alt=\"&lt;corner&gt;\">
  <area shape=\"default\" href=\"index.html\" alt=\"A house\">
</map>
<img src=\"a&#x27;b.png\" width=\"0\" height=\"0\" alt=\"\" usemap=\"#map\">
<map name=\"map\">
</map>
images do not match
images do not match
overlap must be >= 0
a setting must be finite
a film strip needs a picture
a film strip needs pictures with pixels
height is 1 to 10000, not 0
number must be >= 0, not -1
unknown color specifier: 'no colour'
a rectangle needs a width and a height
radius must be > 0, not 0
a polygon needs at least 3 points, not 2
an area begins at 0, not -5
the name of a map is one word
the name of a map is one word
a size is at least 0
";

/// The program of the page on them prints what the page says.
#[test]
fn the_page_on_combining_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-combine",
        include_str!("../../../../docs/reference/image-combine.md"),
        1,
    )
}
