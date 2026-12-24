//! Data files with altered bytes, built and run: a file that claims more data than memory holds,
//! or says too little for its values to be the ones that were written, raises an error that a
//! program can catch, never ends the program and never reads as other values (roadmap 1.9.2196).
//!
//! Each case was found by reading damaged copies of files that Python's libraries wrote.
//! `tests/fixtures/damaged_data_files/README.md` says where the two enormous files come from.

use super::{baryon_build, package};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command;

/// The file `name` of the directory `directory` of `tests/fixtures`.
fn fixture(directory: &str, name: &str) -> io::Result<Vec<u8>> {
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    fs::read(fixtures.join(directory).join(name))
}

/// `file` with the first bytes `from` after byte `start` replaced by `to`, of the same length.
fn altered(file: &[u8], start: usize, (from, to): (&str, &str)) -> Vec<u8> {
    assert_eq!(from.len(), to.len());
    let found = file[start..]
        .windows(from.len())
        .position(|bytes| bytes == from.as_bytes());
    assert!(found.is_some(), "the fixture has no {from}");
    let at = start + found.unwrap_or_default();
    let mut altered = file.to_vec();
    altered[at..at + to.len()].copy_from_slice(to.as_bytes());
    altered
}

/// Builds `program` as the package `name`, runs it beside `files`, each a name and its bytes, and
/// returns what it printed.
///
/// # Errors
///
/// Fails when the package or a file cannot be written, or the program cannot be run.
fn run(name: &str, program: &str, files: &[(&str, Vec<u8>)]) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    for (file, bytes) in files {
        fs::write(directory.join(file), bytes)?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{ran:?}");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// A dataset of 2^58 numbers raises when it is read, whole or a third of it, and the numbers a
/// program can hold still read (issue #2851): the program ended with "out of memory", or, listing
/// a `NetCDF` variable's positions, was aborted.
#[test]
fn a_dataset_larger_than_memory_raises() -> io::Result<()> {
    let program = r#"
import h5by
from netCDF4 import Dataset


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    f = h5by.File("enormous.h5")
    try:
        all: Array[f64, 1] = f["d"][...]
        print(all.size)
    except OSError as error:
        print(error.kind, error.strerror)
    try:
        some: Array[f64, 1] = f["d"][::3]
        print(some.size)
    except OSError as error:
        print(error.kind, error.strerror)
    few: Array[f64, 1] = f["d"][:3]
    print(few)
    ds = Dataset("enormous.nc")
    try:
        air: Array[f64, 1] = ds.variables["air"][:]
        print(air.size)
    except OSError as error:
        print(error.kind, error.strerror)
    first: Array[f64, 1] = ds.variables["air"][:2]
    print(first.size)
"#;
    let files = [
        ("enormous.h5", fixture("damaged_data_files", "enormous.h5")?),
        ("enormous.nc", fixture("damaged_data_files", "enormous.nc")?),
    ];
    assert_eq!(
        run("damaged-enormous", program, &files)?,
        "ErrorKind.INVALID_DATA the values picked of the HDF5 dataset /d do not fit in memory\n\
         ErrorKind.INVALID_DATA the values picked of the HDF5 dataset /d do not fit in memory\n\
         [0. 0. 0.]\n\
         ErrorKind.INVALID_DATA the values picked of the NetCDF variable air do not fit in memory\n\
         2\n"
    );
    Ok(())
}

/// A compressed image of floats whose header no longer says how its whole numbers become floats
/// raises (issue #2854): it read as other pixels with nothing said.
#[test]
fn a_compressed_image_without_its_scaling_raises() -> io::Result<()> {
    // The image `ext=16` of `RICE_1.fits` is dithered from the seed 17; its header starts here.
    let header = 89_280;
    let whole = fixture("fits_compressed", "RICE_1.fits")?;
    let zero_card = altered(&whole, header, ("TTYPE4  = 'ZZERO", "TTYPE4  = 'OTHER"));
    let neither = altered(
        &zero_card,
        header,
        ("TTYPE3  = 'ZSCALE", "TTYPE3  = 'OTHERS"),
    );
    // The same, not dithered, with one scale for all tiles in the header.
    let quantize = (
        "ZQUANTIZ= 'SUBTRACTIVE_DITHER_1'",
        "ZSCALE  =                  0.5  ",
    );
    // Tiles of all 12 rows, where the table holds three tiles of 4.
    let four = "ZTILE2  =                    4";
    let twelve = "ZTILE2  =                   12";
    let program = r#"
import fits


def main() -> None:
    for name in ["whole", "zero", "card", "seed", "kind", "tiles"]:
        try:
            pixels: Array[f32, 2] = fits.getdata(f"{name}.fits", ext=16)
            print(name, pixels.shape)
        except OSError as error:
            print(error.kind, error.strerror)
"#;
    let files = [
        ("whole.fits", whole.clone()),
        ("zero.fits", zero_card),
        ("card.fits", altered(&neither, header, quantize)),
        ("tiles.fits", altered(&whole, header, (four, twelve))),
        (
            "seed.fits",
            altered(&whole, header, ("ZDITHER0=", "OTHER   =")),
        ),
        (
            "kind.fits",
            altered(&whole, header, ("TFORM3  = '1D", "TFORM3  = '1B")),
        ),
    ];
    assert_eq!(
        run("damaged-tiles", program, &files)?,
        "whole (12, 20)\n\
         ErrorKind.INVALID_DATA zero.fits: the compressed image has no ZZERO column, which its \
         pixels need\n\
         ErrorKind.INVALID_DATA card.fits: the compressed image gives ZSCALE or ZZERO in its \
         header, not in a column, which is not read\n\
         ErrorKind.INVALID_DATA seed.fits: the compressed image is dithered but has no ZDITHER0 \
         card\n\
         ErrorKind.INVALID_DATA kind.fits: the widths of the compressed image's columns do not \
         add up to NAXIS1\n\
         ErrorKind.INVALID_DATA tiles.fits: the compressed image has 3 tiles, not 1\n"
    );
    Ok(())
}

/// Images that `AstroPy` kept without loss read, though their headers name a dither: with no
/// `ZSCALE` column no pixel was made a whole number, so the header lacks nothing.
#[test]
fn a_lossless_image_whose_header_names_a_dither_is_read() -> io::Result<()> {
    let program = r#"
import fits


def main() -> Raises[None, OSError]:
    for ext in [1, 2]:
        pixels: Array[f32, 2] = fits.getdata("lossless.fits", ext=ext)
        print(pixels[0, 1], pixels[2, 4])
"#;
    let files = [(
        "lossless.fits",
        fixture("damaged_data_files", "lossless.fits")?,
    )];
    assert_eq!(
        run("damaged-lossless", program, &files)?,
        "1.1 15.400001\n1.1 15.400001\n"
    );
    Ok(())
}

/// A machine-readable table whose description puts a column past every byte of its lines reads it
/// as missing, as `AstroPy` does, and never adds past an `int` (issue #2855): it panicked with
/// "integer overflow".
#[test]
fn a_column_far_past_its_line_does_not_overflow() -> io::Result<()> {
    let stars = String::from_utf8_lossy(&fixture("machine_readable", "stars.mrt")?).into_owned();
    let (near, far) = (
        "77-79  F3.1",
        "9223372036854775800-9223372036854775806 F3.1",
    );
    assert!(stars.contains(near));
    let program = r#"
from astrobaryon.table import Table


class Star(Struct):
    name: str
    ratio: f64 | None


def main() -> None:
    try:
        rows: DataFrame[Star] = Table.read("far.mrt", format="ascii.mrt")
        print(rows)
    except OSError as error:
        print(error.kind, error.strerror)
    except ValueError as error:
        print(error.message)
"#;
    let files = [("far.mrt", stars.replace(near, far).into_bytes())];
    assert_eq!(
        run("damaged-bytes", program, &files)?,
        "         name  ratio\n\
         0        Vega   <NA>\n\
         1  it's a \"b\"   <NA>\n\
         2       é Per   <NA>\n"
    );
    Ok(())
}

/// A FITS table whose columns lost their names is described, and one with two columns of one name
/// raises, as `AstroPy` does (issue #2856): `Table.info` looked each column up by its name, found
/// the first one's type for both and panicked, or counted the missing values of the wrong one.
#[test]
fn fits_columns_without_a_name_of_their_own_do_not_stop_the_program() -> io::Result<()> {
    let times = fixture("fits_units", "times.fits")?;
    let nameless = altered(&times, 0, ("TTYPE1  =", "OTHER1  ="));
    let nameless = altered(&nameless, 0, ("TTYPE2  =", "OTHER2  ="));
    let twice = altered(&times, 0, ("TTYPE3  = 'tcb", "TTYPE3  = 'tai"));
    let program = r#"
from astrobaryon.table import Table


def main() -> None:
    for name in ["nameless.fits", "twice.fits"]:
        try:
            info = Table.info(name)
            print(info)
        except OSError as error:
            print(error.kind, error.strerror)
        except ValueError as error:
            print(error.message)
"#;
    let files = [("nameless.fits", nameless), ("twice.fits", twice)];
    assert_eq!(
        run("damaged-names", program, &files)?,
        "nameless.fits: 5 rows, 10 columns\n\
         name  type     unit\n      int64\n      Time     d\ntcb   Time     d\n\
         tcg   Time     d\ntdb   Time     d\ntt    Time     d\nut1   Time     d\n\
         utc   Time     d\nflux  float32  Jy\nleap  Time     d\n\
         twice.fits: two columns of the table are named 'tai'\n"
    );
    Ok(())
}
