//! `AstroBaryon`'s image stretches, intervals and normalizations, `astrobaryon.visualization`
//! (roadmap 4.2.10.1), against the results `AstroPy` 8.0.3 recorded in
//! `tests/fixtures/visualization/`, and `AstroPy`'s errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The bounds `stretches.byn` reads, both relative: every value to the last bit on Linux, where
/// the C library's logarithms and powers are glibc's, as `NumPy`'s were when recording, and
/// within 1e-14 elsewhere; zscale's limits within 1e-14 everywhere, as `NumPy` fits their line
/// through LAPACK and `AstroBaryon` by centred sums.
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0 1e-14"
    } else {
        "1e-14 1e-14"
    }
}

/// Every stretch and its inverse, chains of stretches, every interval, zscale with every
/// parameter, `ImageNormalize` and `simple_norm` give `AstroPy`'s values in 760 recorded cases,
/// within [`tolerance`], NaN where `AstroPy` gives NaN.
#[test]
fn stretches_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/visualization/stretches.byn");
    let directory = package("astrobaryon-stretches", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/visualization");
    fs::copy(
        fixtures.join("stretches.txt"),
        directory.join("stretches.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A stretch parameter out of range, an image with no finite value, a percentile outside 0 to
/// 100 or NaN, limits the wrong way round, an unknown stretch name and an inverse before any limits
/// raise `AstroPy`'s `ValueError` messages, or `NumPy`'s where `AstroPy` lets them through.
#[test]
fn bad_stretches_and_intervals_raise_their_errors() -> io::Result<()> {
    prints(
        "astrobaryon-stretch-errors",
        include_str!("../fixtures/visualization/errors.byn"),
        "a must be > 0\n\
         a must be > 0, but cannot be set to 1\n\
         a must be > 0, but cannot be set to 1\n\
         a must be > 0\n\
         a must be > 0\n\
         a must be > 0\n\
         a must be > 0\n\
         zero-size array to reduction operation minimum which has no identity\n\
         zero-size array to reduction operation minimum which has no identity\n\
         zero-size array to reduction operation minimum which has no identity\n\
         zero-size array to reduction operation maximum which has no identity\n\
         index -1 is out of bounds for axis 0 with size 0\n\
         Percentiles must be in the range [0, 100]\n\
         Percentiles must be in the range [0, 100]\n\
         Percentiles must be in the range [0, 100]\n\
         index 0 is out of bounds for axis 0 with size 0\n\
         vmin must be less than or equal to vmax\n\
         Unknown stretch: cube.\n\
         vmin and vmax are not set: give data or call the norm first\n",
    )
}

/// An image of one value everywhere has no spread to equalize, so its stretch is NaN, as
/// `AstroPy`'s is; one finite value alone gives 0. Undoing it is NaN too, where `AstroPy` raises
/// `NumPy`'s error for arrays of two lengths (roadmap 1.9.1298, Neon's issue #1836).
#[test]
fn a_constant_image_equalizes_to_nan() -> io::Result<()> {
    prints(
        "astrobaryon-histeq-constant",
        "from math import inf, nan\n\n\
         from astrobaryon.visualization import HistEqStretch\n\n\n\
         def main() -> Raises[None, ValueError]:\n    \
             points = Array([0.0, 0.5, 1.0])\n    \
             print(HistEqStretch(Array.fill((2, 2), 5.0))(points))\n    \
             undone = HistEqStretch(Array.fill(4, 5.0)).inverse\n    \
             print(undone(points))\n    \
             print(HistEqStretch(Array([1.0, 1.0, inf]))(points))\n    \
             print(HistEqStretch(Array([1.0, nan]))(points))\n",
        "[nan nan nan]\n[nan nan nan]\n[nan nan nan]\n[0. 0. 0.]\n",
    )
}

/// An equalization of 65,536 points or more looks up the span of 0 to 1 that a value lies in, and
/// its points need not start at 0 when it undoes an inverse made from data: a value below the first
/// point still gets the first point's value (roadmap 4.2.9.11).
#[test]
fn a_value_below_many_points_gets_the_first_one_s() -> io::Result<()> {
    prints(
        "astrobaryon-histeq-below",
        "from astrobaryon.visualization import InvertedHistEqStretch\n\n\n\
         def main() -> None:\n    \
             undone = InvertedHistEqStretch(Array.linspace(0.2, 0.7, 70000)).inverse\n    \
             print(undone(Array([-0.5, 0.0, 0.1, 0.2, 0.45, 0.7, 0.9, 1.0])))\n",
        "[0.  0.  0.  0.  0.5 1.  1.  1. ]\n",
    )
}

/// The inverse of a `SinhStretch` or an `AsinhStretch` whose `a` is so small that the inverse's
/// would be 0 stops the program with `AstroPy`'s message; before, its values were all NaN
/// (roadmap 1.9.1296, Neon's issue #1834).
#[test]
fn a_stretch_too_steep_to_undo_panics() -> io::Result<()> {
    for (name, stretch) in [("Sinh", "0.001"), ("Asinh", "1.0e-320")] {
        let program = format!(
            "from astrobaryon.visualization import {name}Stretch\n\n\n\
             def main() -> Raises[None, ValueError]:\n    \
                 undone = {name}Stretch({stretch}).inverse\n    \
                 print(undone(0.5))\n"
        );
        let directory = package(
            &format!("astrobaryon-steep-{name}"),
            &[("main.byn", &program)],
        )?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).current_dir(&directory).output()?;
        assert_eq!(ran.status.code(), Some(101));
        assert!(stderr(&ran).contains("a must be > 0"), "{}", stderr(&ran));
    }
    Ok(())
}

/// The reference page's example runs in its own directory, prints the output the page shows
/// and draws its image.
#[test]
fn the_visualization_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-visualization.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    let directory = package("astrobaryon-visualization-page", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), shown);
    assert!(fs::read_to_string(directory.join("star.svg"))?.contains("<image"));
    Ok(())
}

/// The inverse of a stretch that sends every value to one.
const FLAT: &str = "\
from astrobaryon.visualization import LinearStretch


def main() -> None:
    undone = LinearStretch(0.0, 0.5).inverse
    print(undone(Array([0.0, 1.0])))
";

/// Nothing undoes a linear stretch of slope 0, so asking for its inverse stops the program with
/// Python's message, where it gave NaN (roadmap 1.9.2002, issue #1859).
#[test]
fn a_flat_stretch_has_no_inverse() -> io::Result<()> {
    let directory = package("astrobaryon-flat-stretch", &[("main.byn", FLAT)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert_eq!(ran.status.code(), Some(101));
    assert!(
        stderr(&ran).contains("float division by zero"),
        "{}",
        stderr(&ran)
    );
    Ok(())
}

/// Images on both sides of the size from which rows are shared among the cores, each beside its
/// pixels sent as one line.
const ROWS: &str = "\
from astrobaryon.visualization import AsinhStretch, ImageNormalize, LogStretch, MinMaxInterval
from astrobaryon.visualization import SqrtStretch


def main() -> Raises[None, ValueError]:
    for side in [5, 90]:
        image: Array[f64, 2] = Array.zeros((side, side + 1))
        line: Array[f64, 1] = Array.zeros(side * (side + 1))
        for i in range(len(line)):
            line[i] = float((i * 7919) % 8209) * 0.001 - 0.5
            image[i // (side + 1), i % (side + 1)] = line[i]
        norm = ImageNormalize(vmin=0.25, vmax=6.0, stretch=AsinhStretch())
        clipped = ImageNormalize(vmin=0.25, vmax=6.0, stretch=LogStretch(), clip=True)
        flat = ImageNormalize(vmin=2.0, vmax=2.0)
        both = SqrtStretch() + MinMaxInterval()
        stretched = AsinhStretch()(image)
        normed, held, level, scaled = norm(image), clipped(image), flat(image), both(image)
        one_stretched = AsinhStretch()(line)
        one_normed, one_held = norm(line), clipped(line)
        one_level, one_scaled = flat(line), both(line)
        for i in range(len(line)):
            row, column = i // (side + 1), i % (side + 1)
            assert stretched[row, column] == one_stretched[i]
            assert normed[row, column] == one_normed[i]
            assert held[row, column] == one_held[i]
            assert level[row, column] == one_level[i]
            assert scaled[row, column] == one_scaled[i]
        print(len(line))
";

/// An image's rows, stretched and normalized on every core, hold what its pixels give as one line,
/// with and without clipping, with equal limits, and through an interval and a stretch together
/// (roadmap 4.2.9.8).
#[test]
fn image_rows_stretch_as_one_line_does() -> io::Result<()> {
    prints("astrobaryon-stretched-rows", ROWS, "30\n8190\n")
}

/// Images on both sides of the size from which zscale reads one where it lies, whole and with a
/// value that is not finite, each beside its pixels sent as one line.
const SAMPLED: &str = "\
from math import nan

from astrobaryon.visualization import AsinhStretch, ImageNormalize, ZScaleInterval


def main() -> Raises[None, ValueError]:
    for side in [90, 600]:
        for broken in [False, True]:
            image: Array[f64, 2] = Array.zeros((side, side + 7))
            line: Array[f64, 1] = Array.zeros(side * (side + 7))
            for i in range(len(line)):
                line[i] = float((i * 7919) % 8209) * 0.001 - 0.5
            if broken:
                line[len(line) // 3] = nan
            for i in range(len(line)):
                image[i // (side + 7), i % (side + 7)] = line[i]
            for samples in [1000, 4097]:
                zscale = ZScaleInterval(n_samples=samples)
                limits = zscale.get_limits(line)
                assert zscale.get_limits(image) == limits
                norm = ImageNormalize(image, interval=zscale, stretch=AsinhStretch())
                assert norm.vmin == limits[0] and norm.vmax == limits[1]
                later = ImageNormalize(interval=zscale, stretch=AsinhStretch())
                scaled = later(image)
                assert later.vmin == limits[0] and later.vmax == limits[1]
                assert scaled[side - 1, side + 6] == norm(line)[len(line) - 1]
            print(len(line), broken)
";

/// The zscale limits of an image are those of its pixels as one line, whether it is read where it
/// lies or, with a value that is not finite, copied first, through the interval and through
/// `ImageNormalize` (roadmap 4.2.14.15).
#[test]
fn an_image_has_the_zscale_limits_of_its_pixels() -> io::Result<()> {
    prints(
        "astrobaryon-zscale-image",
        SAMPLED,
        "8730 False\n8730 True\n364200 False\n364200 True\n",
    )
}

/// The limits of an image read where it lies are those of its pixels as one line, with values that
/// are not finite among them, and an image without a finite value raises the same error. A large
/// image, whose rows run on every core, has the colours of the small one it repeats (roadmap
/// 4.2.10.10).
#[test]
fn an_image_has_the_extremes_of_its_pixels() -> io::Result<()> {
    let program = "\
from math import inf, nan, sin

from astrobaryon.visualization import (
    ImageNormalize, LinearStretch, ManualInterval, MinMaxInterval, SymmetricInterval,
    make_lupton_rgb, make_rgb,
)


def pair(limits: tuple[f64, f64]) -> str:
    return f\"{limits[0]} {limits[1]}\"


def shown(image: Array[f64, 2]) -> Raises[None, ValueError]:
    line = image.copy().reshape(image.shape[0] * image.shape[1]).copy()
    same = pair(MinMaxInterval().get_limits(image)) == pair(MinMaxInterval().get_limits(line))
    for by_hand in [
        ManualInterval(), ManualInterval(0.5), ManualInterval(None, 0.5), ManualInterval(0.25, 0.5)
    ]:
        same = same and pair(by_hand.get_limits(image)) == pair(by_hand.get_limits(line))
    around = SymmetricInterval(midpoint=0.1)
    same = same and pair(around.get_limits(image)) == pair(around.get_limits(line))
    norm = ImageNormalize(image, stretch=LinearStretch())
    print(same, pair(MinMaxInterval().get_limits(image)), norm.vmin, norm.vmax)


def main() -> Raises[None, ValueError | OSError]:
    image: Array[f64, 2] = Array.zeros((37, 53))
    for i in range(37):
        for j in range(53):
            image[i, j] = sin(f64(i * j))
    shown(image)
    image[0, 0], image[20, 3], image[36, 52] = nan, inf, -inf
    image[12, 40], image[13, 0] = -7.5, 1.0e300
    shown(image)
    shown(image * 0.0)
    large: Array[f64, 2] = Array.zeros((111, 106))
    for i in range(111):
        for j in range(106):
            large[i, j] = image[i % 37, j % 53]
    shown(large)
    fixed = ManualInterval(-1.0, 2.0)
    lupton = make_lupton_rgb(large, large * 0.5, large + 0.2, fixed)
    basic = make_rgb(large, large * 0.5, large + 0.2, fixed)
    one = make_lupton_rgb(image, image * 0.5, image + 0.2, fixed)
    other = make_rgb(image, image * 0.5, image + 0.2, fixed)
    print((lupton[74:, 53:, :] == one).all(), (basic[74:, 53:, :] == other).all(), basic.sum())
    for by_hand in [ManualInterval(0.0, None), ManualInterval(None, 1.0)]:
        try:
            print(by_hand.get_limits(image * nan))
        except ValueError as error:
            print(error.message)
    print(pair(ManualInterval(0.0, 1.0).get_limits(image * nan)))
";
    prints(
        "astrobaryon-image-extremes",
        program,
        "True -0.9999908622413068 0.9999130566754362 -0.9999908622413068 0.9999130566754362\n\
         True -7.5 1e+300 -7.5 1e+300\n\
         True 0.0 0.0 0.0 0.0\n\
         True -7.5 1e+300 -7.5 1e+300\n\
         True True 3182682\n\
         zero-size array to reduction operation maximum which has no identity\n\
         zero-size array to reduction operation minimum which has no identity\n\
         0.0 1.0\n",
    )
}
