//! `wcs_to_celestial_frame` of `astrobaryon.wcs.utils` and a `transform_to` that takes what it found
//! (roadmap 3.32.7), against what `AstroPy` 8.0.3 prints, and the reference page's example.

use super::examples::prints;
use std::io;

/// Eleven headers give the frames `AstroPy` gives, one position and two go into each, and three
/// headers without a frame on the sky raise `AstroPy`'s error.
#[test]
fn the_frame_of_a_header_is_astropy_s() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-celestial-frames",
        include_str!("../fixtures/wcs/celestial_frames.byn"),
        include_str!("../fixtures/wcs/celestial_frames.txt"),
    )
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_reference_s_example_of_the_frame_of_an_image_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page.split("\n### The frame of an image\n").nth(1);
    let section = section.unwrap_or_default();
    let program = section.split("```python\n").nth(1).unwrap_or_default();
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    prints(
        "astrobaryon-wcs-celestial-frame-page",
        &program[..program.find("```").unwrap_or_default()],
        &shown[..shown.find("```").unwrap_or_default()],
    )
}

/// Many positions that are in the image's own frame give the pixels each gives alone, and those of
/// their angles, with either axis first and in the Galactic frame; positions that went through
/// another frame, held in radians, give the same pixels but for rounding (roadmap 4.2.4.18).
#[test]
fn many_positions_in_the_image_s_frame_give_each_one_s_pixels() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-same-framer",
        "from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.wcs import WCS


def main() -> Raises[None, ValueError]:
    lon = Array([0.0, 359.99, 10.0, 10.25, 9.5])
    lat = Array([-0.0, 0.5, 20.0, 20.5, 19.75])
    for names in [[\"RA---TAN\", \"DEC--TAN\"], [\"DEC--TAN\", \"RA---TAN\"], [\"GLON-CAR\", \"GLAT-CAR\"]]:
        w = WCS(naxis=2)
        w.wcs.ctype = names.copy()
        galactic = names[0] == \"GLON-CAR\"
        swapped = names[0] == \"DEC--TAN\"
        w.wcs.crval = Array([20.0, 10.0]) if swapped else Array([10.0, 20.0])
        w.wcs.cdelt = Array([0.5, 0.25])
        w.wcs.crpix = Array([3.0, 4.0])
        if galactic:
            sky = SkyCoord(l=lon * u.deg, b=lat * u.deg, frame=\"galactic\")
        else:
            sky = SkyCoord(ra=lon * u.deg, dec=lat * u.deg, frame=\"icrs\")
        x, y = w.world_to_pixel(sky)
        # The same positions out of their frame and back, whose angles are held in radians.
        x1, y1 = w.world_to_pixel(sky.fk5.icrs)
        p, q = w.world_to_pixel_values(lat if swapped else lon, lon if swapped else lat)
        same = True
        for i in range(len(x)):
            one = w.world_to_pixel(sky[i])
            same = same and one[0] == x[i] and one[1] == y[i] and p[i] == x[i] and q[i] == y[i]
        print(same, abs(x1 - x).max() < 1.0e-6 and abs(y1 - y).max() < 1.0e-6, x[2], y[2])
",
        "True True 2.0 3.0\nTrue True 2.0 3.0\nTrue True 2.0 2.9999999999999747\n",
    )
}
