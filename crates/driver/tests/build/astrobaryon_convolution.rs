//! `AstroBaryon`'s convolution, `astrobaryon.convolution` (roadmap 4.2.9.1), against the
//! kernels and convolutions `AstroPy` 8.0.2 recorded in `tests/fixtures/astrobaryon_stats/`,
//! and `AstroPy`'s errors. The convolution is sums of products, so every value is `AstroPy`'s
//! to the last bit everywhere; the Gaussian kernels go through the C library's `exp`, `sin`
//! and `cos`, so their weights are `AstroPy`'s to the last bit where it is glibc's.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to the value, a kernel weight may stray from `AstroPy`'s where the C
/// library is not glibc, as `AstroPy`'s was when it recorded them: 1e-14, the bound the chief
/// designer approved for the platform's last-bit differences in its maths functions
/// (2026-12-13). On Linux it is 0, every bit.
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0"
    } else {
        "1e-14"
    }
}

/// Builds `program` as the package `name`, copies the recorded file `recorded` beside it, with
/// `tolerance.txt` holding [`tolerance`], runs it there and returns what it printed.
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
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The Gaussian, box and top-hat kernels give `AstroPy`'s weights in 100 cases, each sampling
/// mode and size, on Linux to the last bit and elsewhere to [`tolerance`].
#[test]
fn kernels_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_stats/kernels.byn");
    assert_eq!(
        printed("astrobaryon-kernels", program, "kernels.txt")?,
        "done\n"
    );
    Ok(())
}

/// `convolve` gives `AstroPy`'s values in 150 cases: lines and images, every boundary, NaN
/// values interpolated over or filled, masks, and kernels normalized or not.
#[test]
fn convolution_matches_astropy_to_the_bit() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_stats/convolve.byn");
    assert_eq!(
        printed("astrobaryon-convolve", program, "convolve.txt")?,
        "done\n"
    );
    Ok(())
}

/// Bad arguments raise `AstroPy`'s errors with its messages, and a kernel's properties are
/// `AstroPy`'s.
#[test]
fn bad_convolutions_raise_astropys_errors() {
    let program = "\
from astrobaryon.convolution import (
    Box2DKernel, CustomKernel, Gaussian1DKernel, KernelSizeError, convolve,
)
from math import nan


def main() -> Raises[None, ValueError | KernelSizeError | IndexError]:
    line = Array([1.0, 2.0, 3.0])
    try:
        convolve(line, Array([1.0, 1.0, 1.0]), boundary=\"mirror\")
    except ValueError as error:
        print(error.message)
    try:
        convolve(line, Array([1.0, 1.0, 1.0]), nan_treatment=\"skip\")
    except ValueError as error:
        print(error.message)
    try:
        convolve(line, Array([1.0, 1.0]))
    except KernelSizeError as error:
        print(error.message)
    try:
        convolve(line, Array([1.0, 1.0, 1.0, 1.0, 1.0]), boundary=None)
    except KernelSizeError as error:
        print(error.message)
    try:
        convolve(line, Array([1.0, -1.0, 0.0]))
    except ValueError as error:
        print(error.message)
    try:
        convolve(Array([1.0, nan, 3.0]), Array([1.0, -1.0, 0.0]), normalize_kernel=False)
    except ValueError as error:
        print(error.message)
    try:
        convolve(line, Array([1.0]), mask=Array([True]))
    except IndexError as error:
        print(error.message)
    try:
        CustomKernel(Array([1.0, 2.0]))
    except KernelSizeError as error:
        print(error.message)
    try:
        Gaussian1DKernel(1.0, mode=\"sample\")
    except ValueError as error:
        print(error.message)
    try:
        kernel = Box2DKernel(3.0)
        kernel.normalize(\"area\")
    except ValueError as error:
        print(error.message)
    try:
        Gaussian1DKernel(1.0, mode=\"integrate\")
    except ValueError as error:
        print(error.message)
    box = Box2DKernel(3.0)
    print(box.shape, box.center, box.dimension, box.separable, box.is_bool, box.truncation)
    marked = CustomKernel(Array([0.0, 1.0, 0.0]))
    print(marked.is_bool)
";
    prints(
        "astrobaryon-convolve-errors",
        program,
        "Invalid boundary option: must be one of [None, 'fill', 'wrap', 'extend']\n\
         nan_treatment must be one of 'interpolate','fill'\n\
         Kernel size must be odd in all axes.\n\
         for boundary=None all kernel axes must be smaller than array's - use boundary in \
         ['fill', 'extend', 'wrap'] instead.\n\
         The kernel can't be normalized, because its sum is close to zero. The sum of the \
         given kernel is < 0.01. For a zero-sum kernel, set normalize_kernel=False or pass a \
         custom normalization function to normalize_kernel.\n\
         Setting nan_treatment='interpolate' requires the kernel to be normalized, but the \
         input kernel has a sum close to zero. For a zero-sum kernel and data with NaNs, set \
         nan_treatment='fill'.\n\
         boolean index did not match indexed array along axis 0; size of axis is 3 but size \
         of corresponding boolean axis is 1\n\
         Kernel size must be odd in all axes.\n\
         Invalid (mode, ndim) combination for discretize_model. Got mode='sample', ndim=1\n\
         invalid mode, must be 'integral' or 'peak'\n\
         mode='integrate' is not provided yet; 'oversample' with a large factor is close\n\
         (3, 3) [1, 1] 2 True True 0.0\n\
         True\n",
    )
    .unwrap();
}

/// One oversampled point is the kernel's centre, `[1.]` as in `AstroPy`, not NaN (roadmap
/// 1.9.1118, Neon's issue #1536), and a width of 0 raises `ValueError` where `AstroPy` raises
/// `ZeroDivisionError` (roadmap 1.9.1119, Neon's issue #1537); before, the weights were all NaN
/// or all 0.
#[test]
fn one_point_kernels_and_zero_widths() {
    let program = "\
from astrobaryon.convolution import (
    Box1DKernel, Box2DKernel, Gaussian1DKernel, Gaussian2DKernel, Tophat2DKernel,
)


def zero(kind: str) -> Raises[None, ValueError]:
    if kind == \"gauss1\":
        k1 = Gaussian1DKernel(0.0)
        print(k1.array)
    elif kind == \"gauss2\":
        k2 = Gaussian2DKernel(0.0)
        print(k2.array)
    elif kind == \"gauss2y\":
        k3 = Gaussian2DKernel(1.0, 0.0)
        print(k3.array)
    elif kind == \"box1\":
        k4 = Box1DKernel(0.0)
        print(k4.array)
    elif kind == \"box2\":
        k5 = Box2DKernel(0.0)
        print(k5.array)
    else:
        k6 = Tophat2DKernel(0.0)
        print(k6.array)


def main() -> Raises[None, ValueError]:
    line = Gaussian1DKernel(1.0, x_size=1, mode=\"oversample\", factor=1)
    print(line.array)
    image = Gaussian2DKernel(1.0, x_size=1, y_size=1, mode=\"oversample\", factor=1)
    print(image.array)
    for kind in [\"gauss1\", \"gauss2\", \"gauss2y\", \"box1\", \"box2\", \"tophat\"]:
        try:
            zero(kind)
        except ValueError as error:
            print(kind, error.message)
";
    prints(
        "astrobaryon-kernel-edges",
        program,
        "[1.]\n[[1.]]\ngauss1 stddev must not be 0\ngauss2 x_stddev must not be 0\n\
         gauss2y y_stddev must not be 0\nbox1 width must not be 0\nbox2 width must not be 0\n\
         tophat radius must not be 0\n",
    )
    .unwrap();
}
