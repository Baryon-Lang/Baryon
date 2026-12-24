//! Photutils-Baryon's radial profiles and curves of growth, `photutils.profiles` (roadmap
//! 4.7.14), against the results Photutils 3.1.1 recorded in `tests/fixtures/profiles/`, and
//! their errors.

use super::examples::prints;
use super::library_warnings::prints_and_warns;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to the value, a result may stray from Photutils': 0, every bit, on every
/// platform, since Baryon's maths functions are correctly rounded (roadmap 3.31.3).
const TOLERANCE: &str = "0";

/// `RadialProfile`, `CurveOfGrowth`, `EllipticalCurveOfGrowth` and `EnsquaredCurveOfGrowth` give
/// Photutils' values in 180 recorded cases, 40 of them `RadialProfile`'s two fits: sources on and
/// off the image, non-finite pixels, error images, masks, every method, both normalizations, and
/// the curves read at sizes and enclosed fluxes. Every value has Photutils' bits, but the sizes
/// found from an enclosed flux, which `SciPy` finds through LAPACK, to 1e-14 relative, and the
/// fits to 1e-12.
#[test]
fn profiles_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/profiles/profiles.byn");
    let directory = package("photutils-profiles", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/profiles");
    fs::copy(
        fixtures.join("profiles.txt"),
        directory.join("profiles.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A bad method or subpixel count, an error or mask of another shape, too few, negative, zero
/// or unordered sizes, a centre that is not finite, a bad axis ratio, a bad normalization and a
/// curve with too few finite values raise Photutils' `ValueError` messages.
#[test]
fn bad_profile_arguments_raise_their_errors() -> io::Result<()> {
    prints(
        "photutils-profiles-errors",
        include_str!("../fixtures/profiles/errors.byn"),
        "Invalid method: 'foo'\n\
         subpixels must be a strictly positive integer\n\
         error must have the same shape as data\n\
         radii must be a 1D array and have at least two values\n\
         minimum radii must be >= 0\n\
         radii must be strictly increasing\n\
         mask must have the same shape as data\n\
         'positions' must not contain any nonfinite (e.g., NaN or inf) positions\n\
         radii must be > 0\n\
         half_sizes must be > 0\n\
         axis_ratio must be in the range 0 < axis_ratio <= 1\n\
         half_sizes must be strictly increasing\n\
         invalid method, must be 'max' or 'sum'\n\
         The curve-of-growth profile must have at least two finite values to be interpolated.\n",
    )
}

/// Every class's `plot` and `plot_error` save the SVG the same calls on the axes save, and its
/// `apertures` have the sizes it was given.
#[test]
fn profiles_draw_themselves_and_hold_their_apertures() -> io::Result<()> {
    prints_and_warns(
        "photutils-profiles-plots",
        include_str!("../fixtures/profiles/plots.byn"),
        "radial True\n\
         circle 1.0\n\
         annulus 1.0 3.0\n\
         circles True\n\
         [1.0, 2.0, 4.0, 8.0]\n\
         ellipses True\n\
         [(1.0, 0.5, 0.3), (2.0, 1.0, 0.3), (4.0, 2.0, 0.3), (8.0, 4.0, 0.3)]\n\
         squares True\n\
         [(2.0, 2.0), (4.0, 4.0), (8.0, 8.0), (16.0, 16.0)]\n\
         no errors True\n",
        "AstropyUserWarning: Errors were not input\n",
    )
}

/// One size or one enclosed flux gives the number that an array holding it gives, for each of the
/// three curves of growth.
#[test]
fn a_curve_reads_one_size_as_it_reads_an_array() -> io::Result<()> {
    prints(
        "photutils-profiles-one",
        r"from photutils.profiles import (
    CurveOfGrowth, EllipticalCurveOfGrowth, EnsquaredCurveOfGrowth,
)


def main() -> Raises[None, ValueError]:
    image = Array.fill((21, 21), 2.0)
    sizes = Array([1.0, 2.0, 4.0, 8.0])
    centre = (10.0, 10.0)
    circle = CurveOfGrowth(image, centre, sizes)
    ellipse = EllipticalCurveOfGrowth(image, centre, sizes, 0.5)
    square = EnsquaredCurveOfGrowth(image, centre, sizes)
    at = Array([3.0])
    print(circle.calc_ee_at_radius(3.0) == circle.calc_ee_at_radius(at)[0])
    print(ellipse.calc_ee_at_radius(3.0) == ellipse.calc_ee_at_radius(at)[0])
    print(square.calc_ee_at_half_size(3.0) == square.calc_ee_at_half_size(at)[0])
    light = Array([50.0])
    print(circle.calc_radius_at_ee(50.0) == circle.calc_radius_at_ee(light)[0])
    print(ellipse.calc_radius_at_ee(50.0) == ellipse.calc_radius_at_ee(light)[0])
    print(square.calc_half_size_at_ee(50.0) == square.calc_half_size_at_ee(light)[0])
",
        "True\nTrue\nTrue\nTrue\nTrue\nTrue\n",
    )
}

/// The reference page's two programs run and print the output the page shows.
#[test]
fn the_reference_s_profiles_examples_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-profiles.md");
    for (example, name) in [
        (1, "photutils-profiles-page"),
        (2, "photutils-profiles-fits"),
    ] {
        let block = page.split("```python\n").nth(example).unwrap_or_default();
        let program = &block[..block.find("```").unwrap_or_default()];
        let shown = page.split("```text\n").nth(example).unwrap_or_default();
        let shown = &shown[..shown.find("```").unwrap_or_default()];
        prints(name, program, shown)?;
    }
    Ok(())
}

/// Every profile and pixel aperture takes a centre in an array, as `centroid_2dg` gives, and the
/// profiles whole-number radii; `extract_stars` takes whole-pixel places and one number as
/// `size` (roadmap 4.7.53). An array of another length than two is an error.
#[test]
fn centres_and_sizes_come_in_arrays() -> io::Result<()> {
    prints(
        "photutils-array-places",
        include_str!("../fixtures/photutils/array_places.byn"),
        "\
[96.53685923 86.48661537 69.5261396  50.09631063]
[ 303.27948777 1118.39663417 2210.51068121 3312.18609136]
[1118.39663417 2210.51068121] [1.87138194 2.81195501]
[ 152.08979611  582.05503165 1210.55443619]
[ 152.13501358  581.96915981 1211.63151847]
[ 383.82381543 1380.09634918 2626.82040553] [1380.09634918]
   id  x_center  y_center  aperture_sum  aperture_sum_err
0   1      20.0      19.5   2210.510681               NaN
[2210.51068121]
[2017.14222963]
[1574.15976388]
[1909.5871864]
[570.4062075]
[1006.87400213]
[600.97672291]
2 (5, 5) True
a position must be the two numbers (x, y)
a position must be the two numbers (x, y)
",
    )
}

/// Which pixels a profile leaves out, for rows whose sums are NaN, infinite and too large.
const LEFT_OUT: &str = "\
from math import inf, nan

from photutils.profiles import RadialProfile


def left_out(
    name: str, data: Array[f64, 2], error: Array[f64, 2], mask: Array[bool, 2],
) -> Raises[None, ValueError]:
    found = RadialProfile(data, (3.0, 3.0), Array([0.0, 2.0, 3.0]), error=error, mask=mask).mask
    places: list[str] = []
    for i in range(7):
        for j in range(7):
            if found[i, j]:
                places.append(f\"{i},{j}\")
    print(name, \" \".join(places))


def main() -> Raises[None, ValueError]:
    data, error = Array.ones((7, 7)), Array.ones((7, 7))
    mask = Array.zeros((7, 7), bool)
    left_out(\"nothing\", data, error, mask)
    data[1, 1] = 1.5e308
    data[1, 5] = 1.5e308
    left_out(\"a sum too large\", data, error, mask)
    data[2, 6] = nan
    mask[2, 6] = True
    mask[0, 0] = True
    left_out(\"already masked\", data, error, mask)
    data[4, 1] = inf
    data[4, 2] = -inf
    error[6, 3] = nan
    left_out(\"not finite\", data, error, mask)
";

/// A profile leaves out the mask's pixels and those that are not finite in the data or the error,
/// and warns only when one of these was not masked; a row of finite pixels whose sum overflows
/// loses none (roadmap 4.7.58).
#[test]
fn profiles_leave_out_pixels_that_are_not_finite() -> io::Result<()> {
    prints_and_warns(
        "photutils-profile-left-out",
        LEFT_OUT,
        "nothing \n\
a sum too large \n\
already masked 0,0 2,6\n\
not finite 0,0 2,6 4,1 4,2 6,3\n",
        "AstropyUserWarning: Input data contains nonfinite values (e.g., NaN or inf) that were \
automatically masked.\n",
    )
}
