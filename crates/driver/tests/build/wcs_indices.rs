//! Array indices from world coordinate systems and back, what their axes are, and axes dropped and
//! swapped (roadmap 4.2.18.70), and many points of a cube at once (4.2.18.73), against what
//! `AstroPy` 8.0.3 prints for the headers of `tests/fixtures/wcs/`, the reference page's example
//! and what is said of an axis there is not.

use super::examples::prints;
use super::wcs::fixture_output;
use std::io;

/// The kinds of 43 systems' axes, the images and the cube with their axes dropped, swapped or
/// sorted, and the elements that hold places near the edges of pixels are `AstroPy`'s.
#[test]
fn indices_and_axes_match_astropy() -> io::Result<()> {
    let ran = fixture_output(
        "astrobaryon-wcs-indices",
        include_str!("../fixtures/wcs/indices.byn"),
        &["cd.fits", "pc.fits", "crota.fits", "sip.fits"],
    )?;
    let expected = include_str!("../fixtures/wcs/indices.txt");
    for (line, (ours, theirs)) in ran.lines().zip(expected.lines()).enumerate() {
        assert_eq!(ours, theirs, "line {}", line + 1);
    }
    assert_eq!(ran.lines().count(), expected.lines().count());
    Ok(())
}

/// The reference page's example, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_index_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page
        .split("## Array indices and the order of the axes\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-wcs-indices-page", program, shown)
}

/// Axes that cannot be dropped, swapped or put first, and a place no pixel shows.
const REFUSED: &str = "\
from astrobaryon.wcs import WCS


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    try:
        print(w.reorient_celestial_first().naxis)
    except ValueError as e:
        print(e)
    w.wcs.ctype = [\"RA---TAN\", \"DEC--TAN\"]
    for axis in [2, -3, 1]:
        try:
            print(w.dropaxis(axis).naxis)
        except ValueError as e:
            print(e)
    try:
        print(w.swapaxes(0, 5).naxis)
    except ValueError as e:
        print(e)
    try:
        print(WCS(naxis=1).dropaxis(0).naxis)
    except ValueError as e:
        print(e)
    print(w.world_to_array_index_values(180.0, 0.0))
    rows, columns = w.world_to_array_index_values(Array([0.0, 180.0]), Array([0.0, 0.0]))
    print(rows, columns)
";

/// An axis there is not says so, and a place no pixel shows has no index.
#[test]
fn axes_that_are_not_there_say_so() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-indices-refused",
        REFUSED,
        "no axis is of the sky, a spectrum, Stokes's parameters or time\n\
         axis 2 is out of range for a system of 2 axes\n\
         axis -3 is out of range for a system of 2 axes\n\
         a longitude or a latitude is alone: the CTYPEi need one of each, such as 'RA---TAN' \
         and 'DEC--TAN'\n\
         axis 5 is out of range for a system of 2 axes\n\
         the only axis of a system cannot be dropped\n\
         (-9223372036854775808, -9223372036854775808)\n\
         [                  -1 -9223372036854775808] [                  -1 -9223372036854775808]\n",
    )
}

/// A cube's points, 9 one at a time, 300 in blocks and 4,001 on every core, hold the bits each
/// point has alone, with the axes on the sky in either order and a matrix that joins them, NaN
/// among them (roadmap 4.2.18.73).
#[test]
fn many_points_of_a_cube_map_as_each_does_alone() -> io::Result<()> {
    let program = r#"import fits
from astrobaryon.wcs import WCS


def cube(sky: str, first: int, second: int, other: int) -> Raises[WCS, KeyError | ValueError]:
    header = fits.Header()
    header["NAXIS"] = 3
    names, values = ["RA---" + sky, "DEC--" + sky, "FREQ"], [180.1, -30.2, 1.42e9]
    steps, middles = [-0.05, 0.05, 1.0e5], [257.0, 301.0, 1.0]
    places = [first, second, other]
    for k in range(3):
        header[f"CTYPE{places[k]}"] = names[k].copy()
        header[f"CRVAL{places[k]}"] = values[k]
        header[f"CDELT{places[k]}"] = steps[k]
        header[f"CRPIX{places[k]}"] = middles[k]
    header["PC1_2"] = 0.1
    header["PC3_1"] = -0.2
    return WCS(header)


def strayed(many: f64, alone: f64) -> int:
    return int(many != alone and not (many != many and alone != alone))


def main() -> Raises[None, KeyError | ValueError]:
    for count in [9, 300, 4001]:
        place = Array.arange(f64(count))
        x, y, z = (place * 37.3) % 1400.0, (place * 91.7) % 1400.0, place % 97.0
        x[1], y[2], z[3], x[4] = 256.0, 300.0, 0.0, float("nan")
        strays = 0
        for sky in ["SIN", "TAN", "CAR"]:
            for w in [cube(sky, 1, 2, 3), cube(sky, 3, 1, 2)]:
                a, b, c = w.pixel_to_world_values(x, y, z)
                p, q, r = w.world_to_pixel_values(a, b, c)
                for k in range(0, count, 1 + count // 300):
                    d, e, f = w.pixel_to_world_values(x[k], y[k], z[k])
                    strays += strayed(a[k], d) + strayed(b[k], e) + strayed(c[k], f)
                    s, t, v = w.world_to_pixel_values(d, e, f)
                    strays += strayed(p[k], s) + strayed(q[k], t) + strayed(r[k], v)
        print(count, strays)
"#;
    prints("wcs-cube-many", program, "9 0\n300 0\n4001 0\n")
}
