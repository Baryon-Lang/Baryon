//! `AstroBaryon`'s sigma clipping and robust statistics, `astrobaryon.stats` (roadmap 4.2.9.1),
//! against the values `AstroPy` 8.0.2 recorded in `tests/fixtures/astrobaryon_stats/`, its
//! sigma clipping by 8.0.3, which clips every value when a pass rejects them all, and
//! `AstroPy`'s errors for bad settings. The statistics are sums, products, square roots and one
//! `pow`, each correctly rounded or the C library's, so every value is `AstroPy`'s to the last
//! bit; `tests/fixtures/astrobaryon_stats/record.py` says how the files were recorded.

use super::examples::prints;
use super::library_warnings::prints_and_warns;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// Builds `program` as the package `name`, copies the recorded file `recorded` beside it, runs
/// it there and returns what it printed.
///
/// # Errors
///
/// When writing the package, copying the file, or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the program does not build or does not exit with status 0.
fn printed(name: &str, program: &str, recorded: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_stats");
    fs::copy(fixtures.join(recorded), directory.join(recorded))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// `sigma_clip`, `SigmaClip` and `sigma_clipped_stats` give `AstroPy`'s clipped values,
/// statistics and bounds in 120 cases, with and without an axis, on lines and images.
#[test]
fn sigma_clipping_matches_astropy_to_the_bit() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_stats/clip.byn");
    assert_eq!(
        printed("astrobaryon-stats-clip", program, "clip.txt")?,
        "done\n"
    );
    Ok(())
}

/// `median_absolute_deviation`, `mad_std` and the three biweight statistics give `AstroPy`'s
/// values in 80 cases, NaN values ignored or not.
#[test]
fn robust_statistics_match_astropy_to_the_bit() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_stats/robust.byn");
    assert_eq!(
        printed("astrobaryon-stats-robust", program, "robust.txt")?,
        "done\n"
    );
    Ok(())
}

/// The biweight statistics and Ripley's K of thousands of values, added up one stretch after
/// another and on every core, have the bits of `AstroPy`'s steps on whole arrays (roadmap
/// 4.2.9.17).
#[test]
fn statistics_of_many_values_match_those_of_whole_arrays() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_stats/many_values.byn");
    prints("astrobaryon-stats-many-values", program, "done\n")
}

/// Clipping that grows gives `AstroPy`'s kept values, bounds and statistics to the last bit in
/// 120 cases: lines and images, over the whole or along an axis, radii from 0 to 3 pixels, NaN
/// and infinite values (roadmap 4.7.27).
#[test]
fn growing_clips_match_astropy_to_the_bit() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_stats/grow.byn");
    assert_eq!(
        printed("astrobaryon-stats-grow", program, "grow.txt")?,
        "done\n"
    );
    Ok(())
}

/// Bad settings raise `ValueError` with `AstroPy`'s and `NumPy`'s messages, and the constants are
/// `AstroPy`'s.
#[test]
fn bad_settings_raise_astropys_errors() {
    let program = "\
from astrobaryon.stats import (
    SigmaClip, gaussian_fwhm_to_sigma, gaussian_sigma_to_fwhm, sigma_clip, sigma_clipped_stats,
)


def main():
    line = Array([1.0, 2.0, 3.0])
    image: Array[f64, 2] = Array.zeros((2, 3))
    try:
        SigmaClip(cenfunc=\"mode\")
    except ValueError as error:
        print(error.message)
    try:
        sigma_clip(line, stdfunc=\"iqr\")
    except ValueError as error:
        print(error.message)
    try:
        sigma_clip(image, axis=2)
    except ValueError as error:
        print(error.message)
    try:
        sigma_clip(line, axis=-2)
    except ValueError as error:
        print(error.message)
    try:
        sigma_clipped_stats(line, mask=Array([True, False]))
    except ValueError as error:
        print(error.message)
    try:
        SigmaClip(grow=-1.0)
    except ValueError as error:
        print(error.message)
    print(gaussian_sigma_to_fwhm, gaussian_fwhm_to_sigma)
";
    prints(
        "astrobaryon-stats-errors",
        program,
        "mode is an invalid cenfunc.\n\
         iqr is an invalid stdfunc.\n\
         axis 2 is out of bounds for array of dimension 2\n\
         axis -2 is out of bounds for array of dimension 1\n\
         Mask and data not compatible: data size is 3, mask size is 2.\n\
         grow must be a finite number of pixels, 0 or more.\n\
         2.3548200450309493 0.42466090014400953\n",
    )
    .unwrap();
}

/// The sky-background example prints what its `AstroPy` twin in the reference prints, digit for
/// digit: the plain, clipped and robust sky and the stars found after smoothing.
#[test]
fn sky_background_example_prints_astropys_numbers() {
    prints_and_warns(
        "example-sky-background",
        include_str!("../../../../docs/examples/sky_background.byn"),
        "plain:    mean 108.6697  std 59.4417\n\
         clipped:  mean 100.1421  median 100.0000  std 3.3887\n\
         robust:   biweight 100.2123  mad_std 4.4478\n\
         smoothed: 274 pixels above 10 sigma, peak 603.8266\n",
        "AstropyUserWarning: Input data contains invalid values (NaNs or infs), which \
         were automatically clipped.\n",
    )
    .unwrap();
}

/// A negative `maxiters` is read as each of `AstroPy`'s and Photutils' paths reads it (roadmap
/// 1.9.1379, issue #2005): with no axis no pass runs, along an axis -1 clips until nothing
/// changes and any other runs one pass, and aperture statistics clip until nothing changes for
/// each. `astropy` 8.0.3 and `photutils` 3.1.1 print the same numbers.
#[test]
fn a_negative_maxiters_is_read_as_astropy_reads_it() {
    let program = "\
from astrobaryon.stats import SigmaClip, sigma_clip
from photutils.aperture import ApertureStats, CircularAperture


def main() -> Raises[None, ValueError]:
    line = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 100.0])
    image = Array([
        [2.0, 3.0, 4.0, 5.0, 6.0],
        [7.0, 1.0, 2.0, 30.0, 4.0],
        [5.0, 6.0, 100.0, 20.0, 2.0],
        [3.0, 14.0, 5.0, 6.0, 7.0],
        [1.0, 2.0, 3.0, 4.0, 5.0],
    ])
    for limit in [-1, -5]:
        print(sigma_clip(line, sigma=1.5, maxiters=limit))
        print(sigma_clip(line, sigma=1.5, maxiters=limit, axis=0))
        clip = SigmaClip(sigma=1.5, maxiters=limit)
        found = ApertureStats(image, CircularAperture((2.0, 2.0), 2.2), sigma_clip=clip)
        print(found.mean, found.median)
";
    prints(
        "astrobaryon-stats-negative-maxiters",
        program,
        "[  1.   2.   3.   4.   5.   6.   7.   8.   9. 100.]\n\
         [nan  2.  3.  4.  5.  6.  7.  8. nan nan]\n\
         [5.2] [5.]\n\
         [  1.   2.   3.   4.   5.   6.   7.   8.   9. 100.]\n\
         [ 1.  2.  3.  4.  5.  6.  7.  8.  9. nan]\n\
         [5.2] [5.]\n",
    )
    .unwrap();
}

/// Statistics of more values than one core takes alone, as a line and as an image.
const MANY_VALUES: &str = "\
from math import nan

from astrobaryon.stats import (
    biweight_location, biweight_midvariance, biweight_scale, mad_std, median_absolute_deviation,
    sigma_clipped_stats,
)


def main() -> Raises[None, ValueError]:
    line: Array[f64, 1] = Array.zeros(30000)
    image: Array[f64, 2] = Array.zeros((150, 200))
    for i in range(30000):
        value = float((i * 7919) % 30011) * 0.01 - 5.0
        if i % 97 == 0:
            value = value * 50.0
        line[i] = value
        image[i // 200, i % 200] = value
    print(mad_std(line), median_absolute_deviation(image))
    print(biweight_location(line), biweight_scale(line), biweight_midvariance(image))
    mean, middle, spread = sigma_clipped_stats(line, sigma=2.0)
    print(mean, middle, spread)
    mean, middle, spread = sigma_clipped_stats(image, sigma=2.0, stdfunc=\"mad_std\")
    print(mean, middle, spread)
    line[29999] = nan
    print(mad_std(line), mad_std(line, ignore_nan=True))
    print(biweight_location(line), biweight_location(line, ignore_nan=True))
";

/// The robust and the clipped statistics of 30,000 values, which are read where they lie on every
/// core, are `AstroPy` 8.0.3's to the last bit, and a NaN makes them NaN unless it is ignored
/// (roadmap 4.2.9.8).
#[test]
fn statistics_of_many_values_match_astropy_to_the_bit() -> io::Result<()> {
    let expected = "\
112.36642214053957 75.78999999999999
145.2668255526985 90.81571690234128 8247.494436486197
145.05492709701318 145.06 86.63630620386974
145.0410340415502 145.05 86.64995181039562
nan 112.36642214053957
nan 145.26280906869124
";
    prints("astrobaryon-stats-many", MANY_VALUES, expected)
}

/// A large image clipped as a whole, on every core, leaves what `AstroPy`'s loop leaves when it is
/// written out, to the last bit (roadmap 4.2.9.15): images with missing and infinite values, values
/// that repeat, one value only, a mask, and few columns or few rows.
#[test]
fn large_images_are_clipped_as_by_astropys_loop() -> io::Result<()> {
    prints_and_warns(
        "astrobaryon-stats-large",
        include_str!("../fixtures/astrobaryon_stats/large_images.byn"),
        "396 results compared, 0 differ\n",
        "AstropyUserWarning: Input data contains invalid values (NaNs or infs), which were \
         automatically clipped.\n",
    )
}

/// A `mask_value` that is an infinity masks that infinity alone, and a histogram counts the
/// values beside NaN edges, given or found by a rule, as `NumPy` does (issues #3050 and #3051,
/// roadmap 4.2.9.10). `astropy` 8.0.3 with `NumPy` 2.5.5 prints the same numbers.
#[test]
fn infinite_mask_values_and_nan_edges_are_read_as_astropy_reads_them() {
    let program = "\
from math import inf, nan

from astrobaryon.stats import histogram, sigma_clipped_stats


def main() -> Raises[None, ValueError]:
    line = Array([1.0, 2.0, inf, 4.0, 5.0, 9.0])
    print(sigma_clipped_stats(line, mask_value=inf))
    print(sigma_clipped_stats(line, mask_value=-inf))
    gaps = Array([nan, 1.0, 5.0, 2.0, 3.0, nan, 4.0])
    for edges in [Array([0.0, 2.0, nan]), Array([0.0, nan, nan]), Array([nan, nan]),
                  Array([0.0, 2.5, 5.0])]:
        print(histogram(gaps, bins=edges)[0])
    print(histogram(gaps, \"scott\")[0])
    print(histogram(gaps, \"freedman\")[0])
    print(histogram(Array([1.0, 2.0, 4.0]), bins=Array([0.0, 2.0, nan]))[0])
";
    prints_and_warns(
        "astrobaryon-stats-infinite-mask-value",
        program,
        "(4.2, 4.0, 2.7856776554368237)\n\
         (4.2, 4.0, 2.7856776554368237)\n\
         [1 6]\n\
         [5 2]\n\
         [2]\n\
         [2 3]\n\
         [2]\n\
         [2]\n\
         [1 2]\n",
        "AstropyUserWarning: Input data contains invalid values (NaNs or infs), which \
         were automatically clipped.\n",
    )
    .unwrap();
}
