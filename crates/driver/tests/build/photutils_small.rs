//! Small members of Photutils-Baryon that a check of every public member added (roadmap 4.7.46),
//! and how its classes print (4.7.62), against what Photutils 3.1.1 and 3.2.0 printed in
//! `tests/fixtures/photutils_small/` and `photutils_prints/`; the faults of 3.1.1 that Photutils
//! 3.2.0 fixes, against what 3.2.0 printed in `tests/fixtures/photutils_later/`; the angles of pixel
//! apertures, in `tests/fixtures/photutils_angles/` (roadmap 4.7.71); measures of a large image, in
//! `tests/fixtures/photutils_large/`; and that whole apertures measured at once give what their
//! masks give pixel by pixel.

use super::examples::prints;
use std::io;

/// Boxes inside, across and off the edges of an image, and an aperture's mask, share the pixels
/// Photutils says. The labels of two segmentation images map to each other both ways as in
/// Photutils, pixels that became background included, and wrong calls are refused with its
/// messages.
#[test]
fn overlaps_and_label_mappings_match_photutils() -> io::Result<()> {
    prints(
        "photutils-small",
        include_str!("../fixtures/photutils_small/small.byn"),
        include_str!("../fixtures/photutils_small/small.txt"),
    )
}

/// Sigma-clipped statistics, the Gini coefficient, the detection threshold and the total error of
/// an image of 310,000 pixels, which every core works on, and `ShepardIDWInterpolator` among
/// points that tie and points that do not, give `AstroPy`'s and Photutils' values (roadmap 4.7.86).
#[test]
fn measures_of_a_large_image_match_photutils() -> io::Result<()> {
    prints(
        "photutils-large",
        include_str!("../fixtures/photutils_large/large.byn"),
        include_str!("../fixtures/photutils_large/large.txt"),
    )
}

/// Every class that Photutils writes in its own words prints them: apertures on pixels and on the
/// sky, one, two and 600 of them, what is measured on an image, finders, PSF models and their
/// photometry, and windows, by `print` and inside a list.
#[test]
fn classes_print_as_in_photutils() -> io::Result<()> {
    prints(
        "photutils-prints",
        include_str!("../fixtures/photutils_prints/prints.byn"),
        include_str!("../fixtures/photutils_prints/prints.txt"),
    )
}

/// Where Photutils 3.1.1 is wrong, Baryon gives what 3.2.0 gives (roadmap 4.7.64): infinite pixels
/// and flat images have no peaks, a box with exactly the allowed share of masked pixels is used, the
/// sky of overlapping stars is drawn once, a star's image whose origin is near a corner is drawn
/// whole, and two stars with fewer pixels than parameters between them are not fitted.
#[test]
fn faults_fixed_in_photutils_3_2_are_not_here() -> io::Result<()> {
    prints(
        "photutils-later",
        include_str!("../fixtures/photutils_later/later.byn"),
        include_str!("../fixtures/photutils_later/later.txt"),
    )
}

/// Circles, ellipses and their rings, whose pixels are settled a few rows at a time and a circle's
/// edge pixels worked out in batches (roadmap 4.7.48 and 4.7.68), and rectangles and polygons,
/// convex and not, whose exact fractions are found a column at a time (roadmap 4.7.84), sum to the
/// last bit what the weights of their masks, found one pixel at a time, sum: from a part of a pixel
/// to more edge pixels than a batch and more rows than a strip hold, on pixel centres, on their
/// edges, between and across the edges of the image, by every method, with NaN and infinite pixels
/// left out by the statistics and by a mask.
#[test]
fn apertures_sum_what_their_masks_weigh() -> io::Result<()> {
    prints(
        "photutils-apertures-and-masks",
        "\
from math import cos, isfinite, pi, sin

from photutils.aperture import ApertureMask, ApertureStats, CircularAnnulus, CircularAperture
from photutils.aperture import EllipticalAnnulus, EllipticalAperture, PixelAperture
from photutils.aperture import PolygonAperture, RectangularAnnulus, RectangularAperture
from photutils.aperture import aperture_photometry


def weighed(mask: ApertureMask, data: Array[f64, 2]) -> tuple[f64, f64]:
    total = 0.0
    area = 0.0
    for i in range(mask.data.shape[0]):
        for j in range(mask.data.shape[1]):
            y = mask.bbox.iymin + i
            x = mask.bbox.ixmin + j
            if y < 0 or x < 0 or y >= data.shape[0] or x >= data.shape[1]:
                continue
            if mask.data[i, j] > 0.0 and isfinite(data[y, x]):
                total += data[y, x] * mask.data[i, j]
                area += mask.data[i, j]
    return (total, area)


def differences[A: PixelAperture](
    data: Array[f64, 2], aperture: A, masks: list[ApertureMask], method: str, subpixels: int,
) -> Raises[int, ValueError]:
    table = aperture_photometry(
        data, aperture, mask=~isfinite(data), method=method, subpixels=subpixels,
    )
    stats = ApertureStats(data, aperture, sum_method=method, subpixels=subpixels)
    found = 0
    for k in range(len(masks)):
        total, area = weighed(masks[k], data)
        if area > 0.0 and (stats.sum[k] != total or stats.sum_aper_area[k] != area):
            found += 1
        if area > 0.0 and table.aperture_sum[k] != total:
            found += 1
    return found


def outline(corners: int, r: float, depth: float) -> Array[f64, 2]:
    found: Array[f64, 2] = Array.zeros((2 * corners, 2))
    for k in range(2 * corners):
        far = r if k % 2 == 0 else r * depth
        found[k, 0] = far * cos(pi * k / corners + 0.1)
        found[k, 1] = far * sin(pi * k / corners + 0.1)
    return found


def main() -> Raises[None, ValueError]:
    data = Array.zeros((90, 100))
    for i in range(90):
        for j in range(100):
            data[i, j] = 1.0 + float((i * 31 + j * 17) % 23) / 7.0
    data[40, 50] = float(\"nan\")
    data[45, 45] = float(\"inf\")
    places = [(50.0, 45.0), (49.5, 44.5), (50.0, 44.5), (47.31, 41.87), (0.2, 3.9), (97.6, 88.1)]
    different = 0
    for method, subpixels in [(\"exact\", 5), (\"center\", 5), (\"subpixel\", 5)]:
        for r in [0.1, 0.4, 0.5, 0.71, 1.0, 1.5, 3.0, 4.7, 8.0, 30.0]:
            circle = CircularAperture(places, r)
            masks = circle.to_mask(method=method, subpixels=subpixels)
            different += differences(data, circle, masks, method, subpixels)
            ellipse = EllipticalAperture(places, r, 0.6 * r, theta=0.4)
            masks = ellipse.to_mask(method=method, subpixels=subpixels)
            different += differences(data, ellipse, masks, method, subpixels)
            box = RectangularAperture(places, r, 0.6 * r, theta=0.4)
            masks = box.to_mask(method=method, subpixels=subpixels)
            different += differences(data, box, masks, method, subpixels)
            for corners in [3, 5, 16, 70]:
                for depth in [1.0, 0.45]:
                    shape = PolygonAperture(places, outline(corners, r, depth))
                    masks = shape.to_mask(method=method, subpixels=subpixels)
                    different += differences(data, shape, masks, method, subpixels)
            for width in [0.05, 0.6, 4.0]:
                far = r + width
                ring = CircularAnnulus(places, r, far)
                masks = ring.to_mask(method=method, subpixels=subpixels)
                different += differences(data, ring, masks, method, subpixels)
                oval = EllipticalAnnulus(places, r, far, 0.6 * far, theta=2.0)
                masks = oval.to_mask(method=method, subpixels=subpixels)
                different += differences(data, oval, masks, method, subpixels)
                frame = RectangularAnnulus(places, r, far, 0.6 * far, theta=2.0)
                masks = frame.to_mask(method=method, subpixels=subpixels)
                different += differences(data, frame, masks, method, subpixels)
    print(different)
",
        "0\n",
    )
}

/// `theta` of an ellipse, a rectangle and their rings carries its unit, so a PSF or another aperture
/// turned by it is turned as in Photutils (roadmap 4.7.71). A PSF read the plain radians as degrees.
#[test]
fn an_aperture_s_angle_goes_into_a_psf_as_in_photutils() -> io::Result<()> {
    prints(
        "photutils-angles",
        include_str!("../fixtures/photutils_angles/angles.byn"),
        include_str!("../fixtures/photutils_angles/angles.txt"),
    )
}

/// Sources, apertures and stars without one good pixel (roadmap 4.7.72): moments are NaN off the
/// image, under a mask and where every pixel is NaN or infinite, also of a source whose smoothed
/// image is finite there, and bad errors under stars that are not fitted raise nothing.
#[test]
fn nothing_is_measured_without_a_good_pixel() -> io::Result<()> {
    prints(
        "photutils-hard",
        include_str!("../fixtures/photutils_later/hard.byn"),
        include_str!("../fixtures/photutils_later/hard.txt"),
    )
}

/// The bits of the flags of apertures, sources and stars as numbers, of one value, a list and an
/// array, and `ApertureStats.copy` and `properties`, print what Photutils 3.2.0 prints.
#[test]
fn flag_bits_match_photutils() -> io::Result<()> {
    prints(
        "photutils-flag-bits",
        include_str!("../fixtures/photutils/flag_bits.byn"),
        include_str!("../fixtures/photutils/flag_bits.txt"),
    )
}

/// `find_peaks` with a border of its own for rows and columns, with each kind of box and
/// threshold, and `SourceCatalog.copy` and `properties`, print what Photutils 3.2.0 prints.
#[test]
fn border_pairs_and_catalog_copies_match_photutils() -> io::Result<()> {
    prints(
        "photutils-peaks-and-catalogs",
        include_str!("../fixtures/photutils/peaks_and_catalogs.byn"),
        include_str!("../fixtures/photutils/peaks_and_catalogs.txt"),
    )
}
