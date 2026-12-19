//! Tile-compressed FITS images (roadmap 4.2.5.3), built and run: `fits.getdata` reads the
//! images `AstroPy` 8.0.3 wrote in `tests/fixtures/fits_compressed/`, with every codec but
//! `HCOMPRESS_1`, every pixel type, dithered and plain quantized floats, NaNs and tiles cut
//! short at the edges, as the pixels `AstroPy` reads, to the bit.

use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name` with the fixture directory's files beside it, runs
/// it there, and returns what it printed and the package's directory, which is removed when it
/// is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let program = program.strip_prefix('\n').unwrap_or(program);
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fits_compressed");
    for entry in fs::read_dir(fixtures)? {
        let path = entry?.path();
        let wanted = path
            .extension()
            .is_some_and(|extension| extension == "fits" || extension == "txt");
        if let (true, Some(file)) = (wanted, path.file_name()) {
            fs::copy(&path, directory.join(file))?;
        }
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    Ok((ran, directory))
}

/// Every image `record.py` wrote, 103 in five files, reads as `AstroPy` reads it.
#[test]
fn astropy_s_compressed_images_are_read_to_the_bit() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_compressed/compressed.byn");
    let (ran, _directory) = run("fits-compressed", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A compressed image reads into an array of its own type, or of a type `BZERO` shifts it to,
/// as a plain image does; an `ext` left out is `AstroPy`'s choice, HDU 1 when the primary HDU
/// is empty; and `HCOMPRESS_1`, a plain table and a missing HDU raise `OSError`.
#[test]
fn compressed_images_read_as_their_types_and_errors_say_why() -> io::Result<()> {
    let program = r#"
import fits


def main() -> Raises[None, OSError]:
    first: Array[u8, 2] = fits.getdata("RICE_1.fits")
    print(first.shape[0], first.shape[1], first[0, 0], first[6, 8])
    signed: Array[i8, 2] = fits.getdata("RICE_1.fits", 2)
    print(signed[0, 0], signed[6, 8])
    smooth: Array[i16, 2] = fits.getdata("GZIP_1.fits", 3)
    print(smooth[0, 0], smooth[19, 30])
    shifted: Array[u16, 2] = fits.getdata("RICE_1.fits", 5)
    print(shifted[0, 0], shifted[12, 16])
    floats: Array[f32, 2] = fits.getdata("RICE_1.fits", 13)
    print(floats[0, 0], floats[11, 19])
    mask: Array[i16, 2] = fits.getdata("PLIO_1.fits", 2)
    print(mask[0, 0])
    try:
        wide: Array[i16, 2] = fits.getdata("RICE_1.fits", 6)
        print(wide[0, 0])
    except OSError as error:
        print(error.strerror)
    try:
        coded: Array[i16, 2] = fits.getdata("HCOMPRESS_1.fits")
        print(coded[0, 0])
    except OSError as error:
        print(error.strerror)
    try:
        missing: Array[i16, 2] = fits.getdata("PLIO_1.fits", 40)
        print(missing[0, 0])
    except OSError as error:
        print(error.strerror)
"#;
    let (ran, _directory) = run("fits-compressed-types", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "7 9 233 57\n\
         -36 36\n\
         -52 -248\n\
         33690 49753\n\
         1.9096029 -16.459782\n\
         5\n\
         the FITS image has BITPIX = 32, which does not read as `i16`; read it as a float array\n\
         HCOMPRESS_1.fits: HCOMPRESS_1 tiles are not read yet (roadmap 4.2.5.3)\n\
         there is no HDU 9; the file has 9\n"
    );
    Ok(())
}
