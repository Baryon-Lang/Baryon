//! Files whose packed parts hold far more than their headers say, built and run: a small file must
//! not make a program ask for gigabytes.

use super::{baryon_build, package};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// A chunk of an HDF5 or NetCDF-4 file, a tile of a compressed FITS image and a page of a Parquet
/// file are unpacked no further than what their headers say they hold (issue #3011): 4 MB that
/// unpack to 4 GB ended the program. Each stream planted here is cut short past what its header
/// says, so a reader that went on would raise the error of a stream cut short, and one that took
/// what it has as the values would hide the damage. An image of no width is stacked from its file
/// too, where it stopped the program.
#[test]
fn a_packed_part_is_read_no_further_than_its_header_says() -> io::Result<()> {
    let program = include_str!("../fixtures/unpacked_sizes/main.byn");
    let directory = package("unpacked-sizes", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for (kind, file) in [
        ("netcdf", "deflated.nc"),
        ("parquet", "types_gzip.parquet"),
        ("parquet", "types_zstd.parquet"),
    ] {
        fs::copy(fixtures.join(kind).join(file), directory.join(file))?;
    }
    let (built, executable) = baryon_build(&directory)?;
    assert!(built.status.success(), "{built:?}");
    let ran = Command::new(executable).current_dir(&*directory).output()?;
    assert!(ran.status.success(), "{ran:?}");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/unpacked_sizes/expected.txt")
    );
    Ok(())
}
