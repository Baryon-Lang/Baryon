//! The edges of the `fits` module that bug hunts found, built and run: HDUs counted from the end,
//! headers nothing keeps, codec bytes no coder writes, and quantize levels past an `f32`
//! (roadmap 1.9.1250, 1.9.1264 to 1.9.1267, 1.9.1290, 1.9.1292, 1.9.1301 and 1.9.2262).

use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name`, with the files of the fixture `fixture` beside it.
///
/// # Errors
///
/// Fails when the package or a file cannot be written.
fn built(name: &str, fixture: &str, program: &str) -> io::Result<(std::path::PathBuf, Scratch)> {
    let program = program.strip_prefix('\n').unwrap_or(program);
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture);
    for entry in fs::read_dir(fixtures)? {
        let path = entry?.path();
        if let (Some("fits"), Some(file)) = (
            path.extension().and_then(|extension| extension.to_str()),
            path.file_name(),
        ) {
            fs::copy(&path, directory.join(file))?;
        }
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Ok((executable, directory))
}

/// Runs `executable` in `directory`, under Valgrind set to fail on an error or a lost block
/// when `checked` and Valgrind is there.
///
/// # Errors
///
/// Fails when the program cannot be run.
fn ran(executable: &Path, directory: &Scratch, checked: bool) -> io::Result<Output> {
    let valgrind = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let mut command = if checked && valgrind {
        let mut command = Command::new("valgrind");
        command.args([
            "--quiet",
            "--error-exitcode=99",
            "--leak-check=full",
            "--errors-for-leak-kinds=definite",
            "--show-leak-kinds=definite",
        ]);
        command.arg(executable);
        command
    } else {
        Command::new(executable)
    };
    command.current_dir(&**directory).output()
}

/// The program of [`a_negative_hdu_counts_from_the_end`].
const HDUS: &str = r#"
import fits


class Row(Struct):
    a: i32


def main() -> Raises[None, OSError | ValueError]:
    last: Array[i16, 1] = fits.getdata("hdus.fits", -1)
    packed: Array[i16, 2] = fits.getdata("hdus.fits", ext=-2)
    rows: DataFrame[Row] = fits.getdata("hdus.fits", -3)
    second: Array[i16, 1] = fits.getdata("hdus.fits", -4)
    chosen: Array[i16, 1] = fits.getdata("hdus.fits")
    print(last, packed.shape, rows.a.sum(), second, chosen)
    print(len(fits.getheader("hdus.fits", -5).cards), len(fits.getheader("hdus.fits").cards))
    for ext in [-5, -6, 5]:
        try:
            missing: Array[i16, 1] = fits.getdata("hdus.fits", ext)
            print(missing)
        except OSError as error:
            print(error.strerror)
    try:
        fits.getheader("hdus.fits", -6)
    except OSError as error:
        print(error.strerror)
    try:
        none: DataFrame[Row] = fits.getdata("hdus.fits", -6)
        print(none)
    except OSError as error:
        print(error.strerror)
"#;

/// `ext=-1` is the file's last HDU, as in `AstroPy`, for an image, a compressed image, a table
/// and a header, and leaving `ext` out still chooses as `AstroPy` does (roadmap 1.9.1250,
/// Neon's issue #1771). Before, `getdata(path, -1)` read the first HDU with data.
#[test]
fn a_negative_hdu_counts_from_the_end() -> io::Result<()> {
    let (executable, directory) = built("fits-hdus", "fits_edges", HDUS)?;
    let ran = ran(&executable, &directory, false)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[20 21] (2, 3) 11 [10 11] [10 11]\n\
         4 4\n\
         HDU -5 of the FITS file holds no image\n\
         there is no HDU -6; the file has 5\n\
         there is no HDU 5; the file has 5\n\
         there is no HDU -6; the file has 5\n\
         hdus.fits: the file has no HDU -6\n"
    );
    Ok(())
}

/// The program of [`an_image_with_an_empty_axis_is_the_one_read`].
const EMPTY: &str = r#"
import fits


def shown(path: str):
    try:
        image: Array[f64, 2] = fits.getdata(path)
        print(image.shape)
    except OSError as error:
        print(error.strerror)


def main() -> Raises[None, OSError | ValueError]:
    fits.writeto("rows.fits", Array[f64, 2].zeros((0, 3)))
    shown("rows.fits")
    fits.writeto("columns.fits", Array[f64, 2].zeros((3, 0)))
    shown("columns.fits")
    shown("empty_then_image.fits")
    shown("no_axes_then_empty.fits")
"#;

/// With no `ext`, a primary image with an axis of length 0 is the image read, alone in its file
/// or before another; a primary HDU with no axes sends the reader to HDU 1; each as in `AstroPy`
/// (roadmap 1.9.1309, Neon's issue #1849). Before, the first two raised `OSError`.
#[test]
fn an_image_with_an_empty_axis_is_the_one_read() -> io::Result<()> {
    let (executable, directory) = built("fits-empty-axis", "fits_edges", EMPTY)?;
    let ran = ran(&executable, &directory, false)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "(0, 3)\n(3, 0)\n(0, 3)\n(0, 3)\n"
    );
    Ok(())
}

/// The program of [`a_header_without_axes_has_no_data_whatever_its_pcount`].
const PCOUNT: &str = r#"
import fits


class Row(Struct):
    a: i32


def main() -> Raises[None, OSError | ValueError]:
    fits.info("no_axes_with_pcount.fits")
    pixels: Array[f64, 1] = fits.getdata("no_axes_with_pcount.fits", 2)
    rows: DataFrame[Row] = fits.getdata("no_axes_with_pcount.fits", 3)
    print(pixels, rows.a.sum())
"#;

/// A header with `NAXIS = 0` has no data after it, whatever its `PCOUNT` says, so the image and
/// the table after one are read, as in `AstroPy` (roadmap 1.9.2262, issue #3491). Before, the
/// file was "cut short inside a header".
#[test]
fn a_header_without_axes_has_no_data_whatever_its_pcount() -> io::Result<()> {
    let (executable, directory) = built("fits-no-axes-pcount", "fits_edges", PCOUNT)?;
    let ran = ran(&executable, &directory, false)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let shown = String::from_utf8_lossy(&ran.stdout);
    let lines: Vec<&str> = shown.lines().map(str::trim_end).skip(2).collect();
    assert_eq!(
        lines,
        [
            "  0  PRIMARY       1 PrimaryHDU       4   ()",
            "  1                1 ImageHDU         5   ()",
            "  2                1 ImageHDU         6   (4,)   uint8",
            "  3                1 BinTableHDU     10   2R x 1C   [J]",
            "[1. 2. 3. 4.] 11",
        ]
    );
    Ok(())
}

/// The program of [`a_header_nothing_keeps_is_freed`].
const DISCARDED: &str = r#"
import fits
import h5by
from netCDF4 import Dataset


def attributes(ds: Dataset) -> int:
    return len(ds.ncattrs())


def keys(f: h5by.File) -> int:
    return len(f.keys())


def main() -> Raises[None, OSError | ValueError]:
    fits.getheader("hdus.fits")
    print(len(fits.getheader("hdus.fits", 1).cards))
    nc = Dataset("made.nc", "w", format="NETCDF3_CLASSIC")
    nc.close()
    Dataset("made.nc")
    Dataset("made.nc", "w", format="NETCDF3_CLASSIC")
    print(attributes(Dataset("made.nc")))
    print(attributes(Dataset("made.nc", "w", format="NETCDF3_CLASSIC")))
    with h5by.File("made.h5", "w") as f:
        f.attrs["n"] = 1
    h5by.File("made.h5", "r")
    print(keys(h5by.File("made.h5", "r")))
"#;

/// A `fits.Header`, `netCDF4.Dataset` or `h5by.File` that a call gives and nothing binds is freed
/// with the statement, passed to a function or not (roadmap 1.9.1290 and 1.9.1308, Neon's issues
/// #1828 and #1848). Before, a header's list of cards and a file's list of names were lost.
#[test]
fn a_header_nothing_keeps_is_freed() -> io::Result<()> {
    let (executable, directory) = built("fits-discarded", "fits_edges", DISCARDED)?;
    let ran = ran(&executable, &directory, true)?;
    assert_eq!(stderr(&ran), "");
    assert!(ran.status.success());
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "6\n0\n0\n0\n");
    Ok(())
}

/// The program of [`codec_bytes_no_coder_writes_read_as_in_astropy`].
const CODECS: &str = r#"
import fits


def floats(path: str):
    try:
        a: Array[f32, 1] = fits.getdata(path, 1)
        print(a)
    except OSError as error:
        print(error.kind, error.strerror)


def wholes(path: str):
    try:
        a: Array[i32, 1] = fits.getdata(path, 1)
        print(a)
    except OSError as error:
        print(error.kind, error.strerror)


def main() -> Raises[None, OSError]:
    floats("nan_zblank.fits")
    floats("smallest_seed.fits")
    seeded: Array[f32, 2] = fits.getdata("largest_seed.fits", 1)
    print(seeded)
    runs: Array[i16, 1] = fits.getdata("plio_unknown_code.fits", 1)
    print(runs)
    wholes("rice_unused_bytes.fits")
    wholes("rice_split_30.fits")
"#;

/// A `ZBLANK` of NaN marks no pixel; a `ZDITHER0` at either end of an `i64` picks a random number
/// without overflow; `PLIO_1`'s codes past 7 do nothing, or, for 15, write zeros; `RICE_1`'s
/// splits past 25 lose the bits `CFITSIO` loses; and bytes after a tile's last pixel raise
/// `OSError`: each as `AstroPy` 8.0.3 reads the file, but for the smallest seed, which `CFITSIO`
/// overflows (roadmap 1.9.1264 to 1.9.1267, Neon's issues #1790 to #1793).
#[test]
fn codec_bytes_no_coder_writes_read_as_in_astropy() -> io::Result<()> {
    let (executable, directory) = built("fits-codecs", "fits_damaged", CODECS)?;
    let ran = ran(&executable, &directory, false)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[1. 2. 3. 4.]\n\
         [0.72313416 1.7161348  3.0775402  4.217844  ]\n\
         [[0.6341173 1.6099813 2.9560518 4.360805 ]\n \
         [5.242831  6.266401  7.3983626 8.280589 ]]\n\
         [0 0 0 0]\n\
         ErrorKind.INVALID_DATA rice_unused_bytes.fits: a RICE_1 tile has unused bytes at its \
         end\n\
         [-1610612735 -1879048191 -2013265919 -2080374783]\n"
    );
    Ok(())
}

/// The program of [`tiles_that_cannot_be_quantized_are_kept_whole`].
const LEVELS: &str = r#"
import fits
from math import nan


def error_of(image: Array[f64, 2], codec: str, level: f64, method: int) -> float:
    """The largest difference between `image` and what is read back once written."""
    try:
        fits.CompImageHDU(
            image, compression_type=codec, quantize_level=level, quantize_method=method
        ).writeto("levels.fits", overwrite=True)
        back: Array[f64, 2] = fits.getdata("levels.fits", 1)
        return max((back - image).max(), (image - back).max())
    except ValueError as error:
        print(error.message)
    except OSError as error:
        print(error.strerror)
    return -1.0


def main():
    image: Array[f64, 2] = Array.zeros((4, 16))
    for i in range(16):
        image[0, i] = float((i * 3) % 7) + 0.1 * float(i)
    far = image + 1.0e20
    for method in [-1, 1, 2]:
        for level in [1.0e-100, -1.0e-100]:
            print(error_of(image, "RICE_1", level, method), end=" ")
        print(error_of(far, "RICE_1", -1.0, method))
    print(error_of(image, "RICE_1", 1.0e100, 1))
    print(error_of(image, "RICE_1", nan, 1))
    print(error_of(Array.fill((10, 10), 42.0), "PLIO_1", 16.0, 1))
"#;

/// A tile whose step is zero as an `f32`, or whose numbers are too far from zero to count in
/// steps, keeps its floats whole; a level past an `f32` is a `ValueError`; and a `PLIO_1` tile
/// kept whole reads back, its descriptor counting its bytes (roadmap 1.9.1301 and 1.9.1292,
/// Neon's issues #1839 and #1830). Before, the first two panicked, and the last could not be read.
#[test]
fn tiles_that_cannot_be_quantized_are_kept_whole() -> io::Result<()> {
    let (executable, directory) = built("fits-levels", "fits_edges", LEVELS)?;
    let ran = ran(&executable, &directory, false)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "0.0 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n\
         quantize_level must be a number an f32 can hold, not 1e+100\n-1.0\n\
         quantize_level must be a number an f32 can hold, not nan\n-1.0\n\
         0.0\n"
    );
    Ok(())
}
