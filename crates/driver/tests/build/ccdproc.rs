//! `ccdproc` (roadmap 4.2.15.8): the values, uncertainties, masks and cards that ccdproc 2.5.1
//! printed for the programs of `tests/fixtures/ccdproc`, the two reductions of
//! `docs/reference/ccd-reduction-guide.md`, where the results are meant to differ, and what is
//! refused.

use super::examples::prints;
use std::io;

/// The page with the two reductions.
const PAGE: &str = include_str!("../../../../docs/reference/ccd-reduction-guide.md");

/// The program and the output of the page's section `title`.
fn page(title: &str) -> (&'static str, &'static str) {
    let section = PAGE.split(&format!("\n## {title}\n")).nth(1);
    let section = section.unwrap_or_default();
    let block = |start: &str| {
        let after = section.split(start).nth(1).unwrap_or_default();
        after.split("```\n").next().unwrap_or_default()
    };
    (
        block("With Baryon:\n\n```python\n"),
        block("Both print:\n\n```text\n"),
    )
}

/// A camera with an overscan: darks and flats combined from files, and a star's frame.
#[test]
fn the_reduction_with_an_overscan_prints_what_ccdproc_does() -> io::Result<()> {
    let (program, expected) = page("With an overscan");
    prints("ccdproc-page-overscan", program, expected)
}

/// A camera without one: a scaled dark, hot pixels, uncertainties and a cosmic ray.
#[test]
fn the_reduction_without_an_overscan_prints_what_ccdproc_does() -> io::Result<()> {
    let (program, expected) = page("Without an overscan");
    prints("ccdproc-page-bias", program, expected)
}

/// Builds and runs each program of `text` that a block of its output follows, and compares them.
/// Gives how many there were.
fn examples_run(text: &str, name: &str) -> io::Result<usize> {
    let mut count = 0;
    for part in text.split("```python\n").skip(1) {
        let Some((program, rest)) = part.split_once("```\n\n```text\n") else {
            continue;
        };
        if program.contains("```") {
            continue;
        }
        let expected = rest.split("```").next().unwrap_or_default();
        prints(&format!("{name}-{count}"), program, expected)?;
        count += 1;
    }
    Ok(count)
}

/// Every example of the reference page, the loop over a folder, and the slice of a frame.
#[test]
fn the_reference_examples_run() -> io::Result<()> {
    let reference = include_str!("../../../../docs/reference/ccdproc.md");
    assert_eq!(examples_run(reference, "ccdproc-reference")?, 4);
    let folder = PAGE.split("\n## Finding the files\n").nth(1);
    let ran = examples_run(folder.unwrap_or_default(), "ccdproc-folder")?;
    assert_eq!(ran, 1);
    let frames = include_str!("../../../../docs/reference/astrobaryon-nddata.md");
    let slices = frames.split("\n### Slices\n").nth(1).unwrap_or_default();
    let slices = slices.split("\n### ").next().unwrap_or_default();
    assert_eq!(examples_run(slices, "ccdproc-slices")?, 1);
    Ok(())
}

/// `Combiner` and `combine`, of frames and of files.
#[test]
fn frames_combine_as_in_ccdproc() -> io::Result<()> {
    prints(
        "ccdproc-combine",
        include_str!("../fixtures/ccdproc/combine.byn"),
        include_str!("../fixtures/ccdproc/combine.txt"),
    )
}

/// Frames with NaN pixels, scaled by the median of the others.
#[test]
fn a_sky_flat_leaves_nan_pixels_out_as_ccdproc_does() -> io::Result<()> {
    prints(
        "ccdproc-sky-flat",
        include_str!("../fixtures/ccdproc/sky_flat.byn"),
        include_str!("../fixtures/ccdproc/sky_flat.txt"),
    )
}

/// Infinite pixels: the deviations of a median that is infinite are NaN, which once made `combine`
/// run forever, and a sigma clip marks a pixel that is infinite in every frame.
#[test]
fn infinite_pixels_combine_as_in_ccdproc() -> io::Result<()> {
    prints(
        "ccdproc-infinite",
        include_str!("../fixtures/ccdproc/infinite.byn"),
        include_str!("../fixtures/ccdproc/infinite.txt"),
    )
}

/// Each step on its own, and all in one call.
#[test]
fn every_step_gives_ccdprocs_numbers() -> io::Result<()> {
    prints(
        "ccdproc-steps",
        include_str!("../fixtures/ccdproc/steps.byn"),
        include_str!("../fixtures/ccdproc/steps.txt"),
    )
}

/// The same pixels are taken for cosmic rays and bad ones, and get the same values.
#[test]
fn cosmic_rays_are_the_pixels_astroscrappy_finds() -> io::Result<()> {
    prints(
        "ccdproc-cosmic",
        include_str!("../fixtures/ccdproc/cosmic.byn"),
        include_str!("../fixtures/ccdproc/cosmic.txt"),
    )
}

/// A frame with an uncertainty, a mask, a world coordinate system and cards, which the slices and
/// the differences below start from.
const FRAME: &str = "
from astrobaryon.nddata import CCDData, StdDevUncertainty, Uncertainty
from astrobaryon.wcs import WCS
import fits
from math import nan


def frame() -> Raises[CCDData, ValueError | KeyError]:
    data: Array[f64, 2] = Array.arange(24.0).reshape(4, 6).copy()
    header = fits.Header()
    header[\"NAXIS1\"] = 6
    header[\"NAXIS2\"] = 4
    header[\"CTYPE1\"] = \"RA---TAN\"
    header[\"CTYPE2\"] = \"DEC--TAN\"
    header[\"CRPIX1\"] = 3.0
    header[\"CRPIX2\"] = 2.0
    header[\"CRVAL1\"] = 10.0
    header[\"CRVAL2\"] = 20.0
    header[\"CDELT1\"] = -0.1
    header[\"CDELT2\"] = 0.1
    out = CCDData(data, StdDevUncertainty(data * 0.5), data > 20.0, WCS(header), unit=\"adu\")
    out.meta[\"FILTER\"] = \"r\"
    return out


def described(error: Uncertainty | None, mask: Array[bool, 2] | None, wcs: WCS | None):
    if error is not None and mask is not None and wcs is not None:
        print(error.uncertainty_type, error.array[0, 0], mask.sum(), wcs.wcs.crpix, wcs.pixel_shape)
";

/// A slice keeps the uncertainty, the mask, the cards and each pixel's place on the sky, and is a
/// copy; a step with a coordinate system, and an empty part, have an answer too.
#[test]
fn a_slice_of_a_frame_keeps_what_describes_it() -> io::Result<()> {
    let main = "

def main() -> Raises[None, ValueError | KeyError]:
    ccd = frame()
    part = ccd[1:, 2:5]
    band: str = part.meta[\"FILTER\"]
    print(part.shape, part.unit, band, part.data[0, 0])
    described(part.uncertainty, part.mask, part.wcs)
    part.data[0, 0] = -1.0
    outer = ccd[-3:-1, 4:]
    described(outer.uncertainty, outer.mask, outer.wcs)
    print(ccd.data[1, 2], ccd[2:2, :].shape, ccd[:, -2:].data[0, 0], ccd[:, 4:].shape)
    try:
        print(ccd[::2, :].shape)
    except ValueError as error:
        print(error.message)
    plain = CCDData(ccd.data, unit=\"adu\")
    print(plain[::2, ::-1].data[1, 0])
";
    prints(
        "ccdproc-slice",
        &format!("{FRAME}{main}"),
        "(3, 3) adu r 8.0\nstd 4.0 2 [1. 1.] (3, 3)\nstd 5.0 0 [-1.  1.] (2, 2)\n8.0 (0, 6) 4.0 (4, 2)\n\
         a frame with a WCS cannot be sliced with a step: set its wcs to None first\n17.0\n",
    )
}

/// Where the numbers are meant to differ from ccdproc's: the weights of a masked value do not
/// count, and a clip leaves the masked and NaN values out.
#[test]
fn masked_values_take_no_part_in_an_average() -> io::Result<()> {
    let program = "
from astrobaryon.nddata import CCDData
from ccdproc import Combiner
from math import nan


def main() -> Raises[None, ValueError]:
    frames: list[CCDData] = [CCDData(Array.fill((1, 2), 10.0), unit=\"adu\") for _ in range(3)]
    frames[2].mask = Array([[True, False]])
    combiner = Combiner(frames)
    combiner.weights = Array([1.0, 1.0, 2.0])
    print(combiner.average_combine().data)

    levels = [1.0, 1.1, 0.9, 1.05, 0.95, 50.0, nan]
    combiner = Combiner([CCDData(Array.fill((1, 1), level), unit=\"adu\") for level in levels])
    combiner.sigma_clipping(low_thresh=5, high_thresh=5, func=\"median\", dev_func=\"mad_std\")
    print(combiner.data_arr.mask.sum(), f\"{combiner.average_combine().data[0, 0]:.6f}\")
";
    prints("ccdproc-differences", program, "[[10. 10.]]\n2 1.000000\n")
}

/// NaN pixels end up near other values in the medians of the cosmic ray steps, whatever those give
/// there: the steps finish, and leave what is far from them alone.
#[test]
fn cosmic_ray_steps_finish_on_nan_pixels() -> io::Result<()> {
    let program = "from math import nan
import ccdproc
from astrobaryon.nddata import CCDData


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((40, 40))
    for i in range(40):
        for j in range(40):
            image[i, j] = 100.0 + float((i * 7 + j * 13) % 11)
    image[3:9, 4:9] = nan
    image[30, 30] = 5000.0
    ccd = CCDData(image, unit=\"electron\")
    for how in [\"median\", \"medmask\", \"meanmask\", \"idw\"]:
        for separable in [True, False]:
            clean = ccdproc.cosmicray_lacosmic(ccd, cleantype=how, sepmed=separable)
            print(f\"{how} {clean.data[30, 30] < 120.0} {(clean.data[20:, 20:] < 120.0).all()}\")
    bad = ccdproc.ccdmask(ccd)
    print(bad[30, 30], bad[20:, 20:].sum())
";
    let expected = "median True True
median True True
medmask True True
medmask True True
meanmask True True
meanmask True True
idw True True
idw True True
True 1
";
    prints("ccdproc-nan-pixels", program, expected)
}

/// What does not fit together is told in words: shapes, units, no frames, a missing card, a section
/// that cannot be read, and files that are missing or cut short.
#[test]
fn what_does_not_fit_is_refused() -> io::Result<()> {
    let program = "
from astrobaryon import units as u
from astrobaryon.nddata import CCDData
import ccdproc
import os


def tried(k: int) -> Raises[None, OSError | ValueError]:
    ccd = CCDData(Array.fill((4, 5), 10.0), unit=\"adu\")
    small = CCDData(Array.fill((4, 4), 10.0), unit=\"adu\")
    light = CCDData(Array.fill((4, 5), 10.0), unit=\"electron\")
    none: list[CCDData] = []
    nothing: list[str] = []
    if k == 0:
        ccdproc.combine([ccd, small])
    elif k == 1:
        ccdproc.combine([ccd, light])
    elif k == 2:
        ccdproc.combine(none)
    elif k == 3:
        ccdproc.combine(nothing)
    elif k == 4:
        ccdproc.combine([ccd], method=\"mode\")
    elif k == 5:
        ccdproc.combine([ccd[:, :], ccd], scale=Array([1.0]))
    elif k == 6:
        ccdproc.subtract_dark(ccd, ccd, exposure_time=\"exptime\")
    elif k == 7:
        ccdproc.subtract_overscan(ccd, fits_section=\"[1:2]\")
    elif k == 8:
        ccdproc.subtract_overscan(ccd, overscan=ccd[:, 5:])
    elif k == 9:
        ccdproc.subtract_bias(ccd, small)
    elif k == 10:
        ccdproc.subtract_bias(ccd, light)
    elif k == 11:
        ccdproc.cosmicray_lacosmic(ccd, cleantype=\"mean\")
    elif k == 12:
        ccdproc.create_deviation(light, gain=1.5 * u.electron / u.adu, readnoise=5 * u.electron)
    elif k == 13:
        ccdproc.combine([\"missing.fits\"], unit=\"adu\")
    elif k == 14:
        ccd.write(\"whole.fits\", overwrite=True)
        Array.fromfile(\"whole.fits\", u8)[:2900].tofile(\"cut.fits\")
        ccdproc.combine([\"whole.fits\", \"cut.fits\"])
    elif k == 15:
        ccdproc.trim_image(ccd, fits_section=\"[1:6, :]\")
    elif k == 16:
        ccdproc.subtract_overscan(ccd, fits_section=\"[1:5:0, :]\")


def main() -> None:
    for k in range(17):
        try:
            tried(k)
            print(k, \"passed\")
        except ValueError as error:
            print(k, error.message)
        except OSError as error:
            print(k, error.filename, error.strerror)
";
    let expected = "0 CCDData objects are not the same size.
1 CCDData objects don't have the same unit.
2 there are no frames to combine
3 there are no frames to combine
4 unrecognised combine method : mode.
5 scaling must be a function or an array the same length as the number of images.
6 the frame's meta has no number in a card exptime
7 a section of a frame has two ranges, and '[1:2]' has 1
8 the overscan is empty
9 operands could not be subtracted with shapes (4, 5) (4, 4)
10 Unit 'adu' of the uncalibrated image does not match unit 'electron' of the calibration image
11 cleantype must be one of the following values: [median, meanmask, medmask, idw]
12 units of data, gain and readnoise do not match.
13 missing.fits No such file or directory
14 cut.fits cut.fits: the file is cut short inside its pixels
15 the range '1:6' of a section goes past the frame's 5 pixels
16 the step of a FITS section must not be 0
";
    prints("ccdproc-errors", program, expected)
}
