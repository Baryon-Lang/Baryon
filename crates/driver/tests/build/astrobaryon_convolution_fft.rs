//! The rest of `AstroBaryon`'s convolution (roadmap 4.2.9.4) against `AstroPy` 8.0.3, recorded
//! in `tests/fixtures/astrobaryon_convolution/`: the ring, trapezoid, Ricker wavelet, Airy and
//! Moffat kernels, kernel arithmetic, `convolve_fft` and `interpolate_replace_nans`, and
//! `AstroPy`'s errors. The kernels and the arithmetic are `AstroPy`'s to the last bit where the
//! C library is glibc, but for `AiryDisk2DKernel`, which goes through Baryon's `j1`; the
//! transforms of `convolve_fft` are Baryon's, so its values agree to a bound, not to the bit.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The bounds `shapes.byn` reads. The first is how far, relative to the weight, a kernel
/// weight may stray from `AstroPy`'s: 0 on Linux, every bit, and elsewhere 1e-14, the bound
/// the chief designer approved for the platform's last-bit differences in its maths functions
/// (2026-12-13). The second is `AiryDisk2DKernel`'s on every platform, relative to its largest
/// weight: Baryon's `j1` and `SciPy`'s differ in their last bits, and the recorded weights
/// differ by under 1e-15 of the largest.
pub(super) fn kernel_bounds() -> &'static str {
    if cfg!(target_os = "linux") {
        "0\n1e-14\n"
    } else {
        "1e-14\n1e-14\n"
    }
}

/// How far a value of `convolve_fft` may stray from `AstroPy`'s, relative to the largest value
/// of its case: Baryon's transforms and `NumPy`'s pocketfft round differently, and the recorded
/// values differ by up to 1.2e-15 of the largest.
const TRANSFORM_BOUND: &str = "1e-14";

/// Builds `program` as the package `name`, copies the recorded file `recorded` beside it, with
/// `tolerance.txt` holding `bounds`, runs it there and returns what it printed.
///
/// # Errors
///
/// When writing the package, copying the file, or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the program does not build or does not exit with status 0.
pub(super) fn printed(
    name: &str,
    program: &str,
    recorded: &str,
    bounds: &str,
) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_convolution");
    fs::copy(fixtures.join(recorded), directory.join(recorded))?;
    fs::write(directory.join("tolerance.txt"), bounds)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The ring, trapezoid, Ricker wavelet, Airy and Moffat kernels give `AstroPy`'s weights and
/// flags in 140 cases, each sampling mode and size.
#[test]
fn other_kernels_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_convolution/shapes.byn");
    let shapes = printed("astrobaryon-shapes", program, "shapes.txt", kernel_bounds())?;
    assert_eq!(shapes, "done\n");
    Ok(())
}

/// `+`, `-` and `*` of kernels give `AstroPy`'s weights and flags in 80 cases, and `NumPy`'s
/// messages where `AstroPy` refuses a pair.
#[test]
fn kernel_arithmetic_matches_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_convolution/sums.byn");
    assert_eq!(
        printed("astrobaryon-sums", program, "sums.txt", "0")?,
        "done\n"
    );
    Ok(())
}

/// `convolve_fft` gives `AstroPy`'s values within [`TRANSFORM_BOUND`] of each case's largest
/// value in 160 cases: lines and images, odd and even kernels, every boundary, NaN treatment
/// and padding, masks, `crop` and `min_wt`.
#[test]
fn fft_convolution_matches_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_convolution/fft.byn");
    let out = printed("astrobaryon-fft", program, "fft.txt", TRANSFORM_BOUND)?;
    assert!(out.starts_with("done "), "{out}");
    Ok(())
}

/// `convolve_fft` transforms rows that are equal once and keeps its transforms in blocks (roadmap
/// 2.24), and gives the bits of `AstroPy`'s steps written out with `fftn` and `ifftn` of whole
/// padded images: for images of fewer rows than are transformed together, one group of them and
/// more, a kernel as large as the image, lines, and rows with values missing, all of them, some
/// and none, with zeros and with a `fill_value` around the data.
#[test]
fn fft_convolution_has_the_bits_of_its_steps_on_whole_images() {
    let program = include_str!("../fixtures/astrobaryon_convolution/steps.byn");
    let printed = "\
5 9 True
5 9 True
32 40 True
45 70 True
40 33 True
1 77 True
1 50 True
70 3 True
1 70000 True
";
    prints("astrobaryon-fft-steps", program, printed).unwrap();
}

/// `interpolate_replace_nans` gives `AstroPy`'s values in 60 cases: to the bit by `convolve`,
/// within [`TRANSFORM_BOUND`] by `convolve_fft`.
#[test]
fn replaced_nans_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_convolution/replace.byn");
    let out = printed(
        "astrobaryon-replace",
        program,
        "replace.txt",
        TRANSFORM_BOUND,
    )?;
    assert_eq!(out, "done\n");
    Ok(())
}

/// Bad arguments raise `AstroPy`'s errors with its messages, where `AstroPy` raises one, and a
/// few small results and flags are `AstroPy`'s.
#[test]
fn bad_fft_convolutions_raise_astropys_errors() {
    let program = "\
from astrobaryon.convolution import (
    Box1DKernel, Gaussian1DKernel, KernelSizeError, RickerWavelet1DKernel, Ring2DKernel,
    Trapezoid1DKernel, convolve_fft, interpolate_replace_nans,
)
from math import nan


def main() -> Raises[None, ValueError | KernelSizeError | IndexError]:
    line = Array([1.0, 2.0, 3.0])
    kernel = Array([1.0, 1.0, 1.0])
    try:
        convolve_fft(line, kernel, nan_treatment=\"skip\")
    except ValueError as error:
        print(error.message)
    try:
        convolve_fft(line, kernel, boundary=\"wrap\", psf_pad=True)
    except ValueError as error:
        print(error.message)
    try:
        convolve_fft(line, kernel, boundary=\"wrap\", fft_pad=True)
    except ValueError as error:
        print(error.message)
    try:
        convolve_fft(line, kernel, boundary=\"wrap\", dealias=True)
    except ValueError as error:
        print(error.message)
    try:
        convolve_fft(line, kernel, boundary=\"extend\")
    except ValueError as error:
        print(error.message)
    try:
        convolve_fft(line, kernel, boundary=\"mirror\")
    except ValueError as error:
        print(error.message)
    try:
        convolve_fft(line, Array([1.0, -1.0, 0.0]))
    except ValueError as error:
        print(error.message)
    try:
        convolve_fft(Array([1.0, nan, 3.0]), Array([1.0, -1.0, 0.0]), normalize_kernel=False)
    except ValueError as error:
        print(error.message)
    try:
        convolve_fft(Array([1.0, nan, 3.0]), kernel, nan_treatment=\"fill\", fill_value=nan)
    except ValueError as error:
        print(error.message)
    try:
        convolve_fft(line, kernel, mask=Array([True]))
    except IndexError as error:
        print(error.message)
    try:
        Trapezoid1DKernel(3.0, slope=0.0)
    except ValueError as error:
        print(error.message)
    try:
        Ring2DKernel(0.0, 0.0)
    except ValueError as error:
        print(error.message)
    print(convolve_fft(line, Array([1.0, 2.0]), normalize_kernel=False))
    print(convolve_fft(line, kernel, boundary=\"wrap\"))
    print(convolve_fft(Array([1.0, nan, 3.0]), kernel, preserve_nan=True))
    ricker = RickerWavelet1DKernel(1.0)
    print(ricker.is_bool, ricker.separable, ricker.truncation > 0.9)
    total = Box1DKernel(3.0) - Gaussian1DKernel(1.0)
    print(total.separable, total.is_bool, len(total.array))
    print(interpolate_replace_nans(line, kernel))
";
    prints(
        "astrobaryon-fft-errors",
        program,
        "\
nan_treatment must be one of 'interpolate','fill'
With boundary='wrap', psf_pad cannot be enabled.
With boundary='wrap', fft_pad cannot be enabled.
With boundary='wrap', dealias cannot be enabled.
The 'extend' option is not implemented for fft-based convolution
Invalid boundary option: must be one of None, 'fill', 'wrap', got 'mirror'
The kernel can't be normalized, because its sum is close to zero. \
         The sum of the given kernel is < 0.01. For a zero-sum kernel, set \
         normalize_kernel=False or pass a custom normalization function to normalize_kernel.
Cannot interpolate NaNs with an unnormalizable kernel
Encountered NaNs in convolve.  This is disallowed.
boolean index did not match indexed array along axis 0; size of axis is 3 \
         but size of corresponding boolean axis is 1
slope must not be 0
the ring's area must not be 0
[4. 7. 6.]
[2. 2. 2.]
[0.5 nan 1.5]
True False True
True True 9
[1. 2. 3.]
",
    )
    .unwrap();
}
