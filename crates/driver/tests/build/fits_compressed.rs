//! Tile-compressed FITS images (roadmap 4.2.5.3), built and run: `fits.getdata` reads the
//! images `AstroPy` 8.0.3 wrote in `tests/fixtures/fits_compressed/`, with every
//! codec, every pixel type, dithered and plain quantized floats, NaNs and tiles cut
//! short at the edges, as the pixels `AstroPy` reads, to the bit; and `fits.CompImageHDU`
//! writes the images of `tests/fixtures/fits_compressed_write/` as `AstroPy` writes them.

use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name` with the files of the fixture directory `fixture`
/// beside it, runs it there, and returns what it printed and the package's directory, which is
/// removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run_in(fixture: &str, name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let program = program.strip_prefix('\n').unwrap_or(program);
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture);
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

/// [`run_in`] with the read tests' fixture, `tests/fixtures/fits_compressed/`.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    run_in("fits_compressed", name, program)
}

/// Every image `record.py` wrote, 116 in six files, reads as `AstroPy` reads it.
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
/// is empty; and a tile to smooth on reading, a plain table and a missing HDU raise `OSError`.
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
        coded: Array[i16, 2] = fits.getdata("smoothed.fits")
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
         smoothed.fits: HCOMPRESS_1 tiles that ask for smoothing are not read yet\n\
         there is no HDU 9; the file has 9\n"
    );
    Ok(())
}

/// Every image `fits_compressed_write/record.py` lists, of one, two or three dimensions, is
/// written as `AstroPy` writes it: byte for byte with `RICE_1`, `PLIO_1`, `HCOMPRESS_1` and
/// `NOCOMPRESS` tiles of whole numbers, including 64-bit ones narrowed to 32 bits, and of
/// quantized floats, dithered or not, with NaNs and exact zeros (the chief designer, card 205); pixel for pixel
/// with gzip, whose tiles carry the time, quantized floats reading back bit for bit as
/// `AstroPy`'s own file does; and with the dither seed `AstroPy` takes from the first tile's
/// bytes.
#[test]
fn compressed_images_are_written_as_astropy_writes_them() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_compressed_write/write.byn");
    let (ran, _directory) = run_in("fits_compressed_write", "fits-compressed-write", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// `HCOMPRESS_1` tiles of 30 shapes, of numbers of up to 34 bits and of zeros, are written as
/// `AstroPy` 8.0.3 writes them, whose 120 files have the checksum below, and read back the same
/// (roadmap 4.2.5.18).
#[test]
fn hcompress_tiles_of_any_shape_are_astropys() -> io::Result<()> {
    let program = r#"
import fits
import zlib


def main() -> Raises[None, OSError | ValueError]:
    # The numbers of a tile take up to 34 bits, more than the 16 planes that are written together.
    kept = 0
    for rows in [4, 5, 7, 16, 17]:
        for columns in [4, 5, 6, 9, 31, 64]:
            for reach in [0, 3, 700, 2147483647]:
                image = Array.zeros((rows, columns), i32)
                for row in range(rows):
                    for column in range(columns):
                        mixed = row * 7919 + column * 104729 + row * column * 31
                        value = mixed * 48271 % 2147483647 % (reach + 1)
                        image[row, column] = i32(value if (row + column) % 3 > 0 else -value)
                image[rows - 1, columns - 1] = i32(5)
                hdu = fits.CompImageHDU(
                    image, compression_type="HCOMPRESS_1", tile_shape=(rows, columns)
                )
                hdu.writeto("tile.fits", overwrite=True)
                back: Array[i32, 2] = fits.getdata("tile.fits", 1)
                if (back != image).any():
                    print("changed", rows, columns, reach)
                kept = zlib.crc32(Array.fromfile("tile.fits", u8), kept)
    print(kept)
"#;
    let (ran, _directory) = run("fits-hcompress-shapes", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "1877526075\n");
    Ok(())
}

/// A tile of one value, which is coded and read without its bit planes being worked out (roadmap
/// 4.2.5.19), has `AstroPy`'s bytes and reads back: one CRC-32 over 175 files, made with `AstroPy`
/// 8.0.3 from the same numbers, tiles that differ in their last pixel alone among them.
///
/// # Errors
///
/// Fails when the program cannot be written or run.
#[test]
fn hcompress_tiles_of_one_value_are_astropys() -> io::Result<()> {
    let program = r#"
import fits
import zlib


def main() -> Raises[None, OSError | ValueError]:
    kept = 0
    for rows in [4, 5, 16, 17, 33]:
        for columns in [4, 6, 9, 31, 64]:
            for value in [0, 1, -6, 255, 65535, 2147483646, -2147483648]:
                image = Array.fill((rows, columns), i32(value))
                if value == 255:
                    image[rows - 1, columns - 1] = i32(256)
                hdu = fits.CompImageHDU(
                    image, compression_type="HCOMPRESS_1", tile_shape=(rows, columns)
                )
                hdu.writeto("tile.fits", overwrite=True)
                back: Array[i32, 2] = fits.getdata("tile.fits", 1)
                if (back != image).any():
                    print("changed", rows, columns, value)
                kept = zlib.crc32(Array.fromfile("tile.fits", u8), kept)
    print(kept)
"#;
    let (ran, _directory) = run("fits-hcompress-even", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "2754104928\n");
    Ok(())
}

/// `CompImageHDU.writeto` raises `ValueError` for what `AstroPy` refuses, what it writes wrongly
/// and what is not written yet, and `OSError` for a file that is there, with the messages
/// below; and the same seed gives the same file twice, and another seed another file. Each row of
/// that image is noisy enough to be quantized: a row that is not is kept with gzip, which records
/// the second it is written in, so two files would now and then differ.
#[test]
fn compressed_writes_refuse_what_they_cannot_write() -> io::Result<()> {
    let program = r#"
import fits
import zlib


def attempt(hdu: fits.CompImageHDU) -> Raises[None, OSError]:
    try:
        hdu.writeto("out.fits", overwrite=True)
        print("written")
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, OSError | ValueError]:
    image = Array.fill((4, 9), i16(3))
    image[1, 2] = i16(-1)
    attempt(fits.CompImageHDU(image, compression_type="RICE_2"))
    attempt(fits.CompImageHDU(image[0:3, :].copy(), compression_type="HCOMPRESS_1"))
    attempt(fits.CompImageHDU(image, compression_type="HCOMPRESS_1", tile_shape=(2, 9)))
    attempt(fits.CompImageHDU(image, compression_type="HCOMPRESS_1", tile_shape=(4, 8)))
    attempt(fits.CompImageHDU(image, tile_shape=(0, 3)))
    attempt(fits.CompImageHDU(image, compression_type="PLIO_1"))
    attempt(fits.CompImageHDU(Array.fill((4, 9), u16(3)), compression_type="PLIO_1"))
    huge = Array.fill((2, 3), i64(1) << i64(40))
    attempt(fits.CompImageHDU(huge))
    floats = Array.fill((4, 9), 1.5)
    attempt(fits.CompImageHDU(floats, quantize_level=0.0))
    attempt(fits.CompImageHDU(floats, quantize_method=3))
    attempt(fits.CompImageHDU(floats, quantize_method=1, dither_seed=10001))
    fits.CompImageHDU(floats).writeto("out.fits", overwrite=True)
    try:
        fits.CompImageHDU(floats).writeto("out.fits")
    except OSError as error:
        print(error.strerror)
    noisy = Array.zeros((6, 30))
    for row in range(6):
        for column in range(30):
            noisy[row, column] = float((row * 7919 + column * column * 31) % 101) / 10.0
    first = fits.CompImageHDU(noisy, quantize_method=2, dither_seed=42)
    first.writeto("first.fits")
    second = fits.CompImageHDU(noisy, quantize_method=2, dither_seed=42)
    second.writeto("second.fits")
    other = fits.CompImageHDU(noisy, quantize_method=2, dither_seed=43)
    other.writeto("other.fits")
    first_bytes = Array.fromfile("first.fits", u8)
    second_bytes = Array.fromfile("second.fits", u8)
    other_bytes = Array.fromfile("other.fits", u8)
    print(zlib.crc32(first_bytes) == zlib.crc32(second_bytes), len(first_bytes))
    print(zlib.crc32(first_bytes) == zlib.crc32(other_bytes))
"#;
    let (ran, _directory) = run("fits-compressed-refusals", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "Unknown compression type provided (supported are 'NOCOMPRESS', 'RICE_1', 'GZIP_1', \
         'GZIP_2', 'PLIO_1', 'HCOMPRESS_1')\n\
         Hcompress minimum image dimension is 4 pixels\n\
         Hcompress minimum tile dimension is 4 pixels\n\
         Last tile along 1st dimension has less than 4 pixels\n\
         tile_shape must be positive\n\
         data out of range for PLIO compression (0 - 2**24)\n\
         PLIO_1 compression does not support unsigned integers larger than 8 bits\n\
         RICE_1 compression doesn't support 64 integers, but data cannot be converted to 32 \
         bits without overflow\n\
         RICE_1 compresses whole numbers: floats kept whole need GZIP_1, GZIP_2 or NOCOMPRESS\n\
         quantize_method must be -1, 1 or 2, not 3\n\
         Seed for random dithering must be either between 1 and 10000 inclusive, 0 for \
         autogeneration from the system clock, or -1 for autogeneration from a checksum of the \
         first image tile (got 10001)\n\
         File out.fits already exists. If you mean to replace it then use the argument \
         \"overwrite=True\".\n\
         True 11520\n\
         False\n"
    );
    Ok(())
}

/// Every file of `tests/fixtures/fits_damaged/`, crafted to break a reader (Neon's issues
/// #1733 to #1745), raises `OSError` with the kind `INVALID_DATA` before any memory is asked
/// for or any loop runs on its sizes, or reads as `AstroPy` 8.0.3 reads it: a header byte past
/// ASCII as `?`, and the largest `i64` in a 16-bit image wrapped as `NumPy`'s cast wraps it.
#[test]
fn damaged_compressed_images_raise_before_reading() -> io::Result<()> {
    let program = r#"
import fits


def bytes_1(path: str) -> None:
    try:
        a: Array[u8, 1] = fits.getdata(path, checksum=True)
        print(a)
    except OSError as error:
        print(error.kind, error.strerror)


def shorts_1(path: str) -> None:
    try:
        a: Array[i16, 1] = fits.getdata(path, ext=1)
        print(a)
    except OSError as error:
        print(error.kind, error.strerror)


def main() -> None:
    bytes_1("slash_in_extname.fits")
    try:
        a: Array[i16, 2] = fits.getdata("too_many_pixels.fits", ext=1)
        print(a.shape)
    except OSError as error:
        print(error.kind, error.strerror)
    try:
        blank: Array[i16, 2] = fits.getdata("blank_and_huge.fits", ext=1)
        print(blank.shape)
    except OSError as error:
        print(error.kind, error.strerror)
    try:
        b: Array[u8, 1] = fits.getdata("too_many_axes.fits", ext=1)
        print(b)
    except OSError as error:
        print(error.kind, error.strerror)
    shorts_1("short_row.fits")
    shorts_1("huge_descriptor.fits")
    bytes_1("overflowing_axes.fits")
    shorts_1("plio_before_first.fits")
    bytes_1("non_ascii_header.fits")
    try:
        c: Array[f32, 1] = fits.getdata("text_zscale.fits", ext=1)
        print(c)
    except OSError as error:
        print(error.kind, error.strerror)
    try:
        dithered: Array[f32, 1] = fits.getdata("dither_without_quotes.fits", ext=1)
        print(dithered)
    except OSError as error:
        print(error.kind, error.strerror)
    shorts_1("missing_tform.fits")
    shorts_1("not_simple_and_huge.fits")
    shorts_1("largest_i64.fits")
    shorts_1("infinite_setting.fits")
    try:
        d: Array[f32, 2] = fits.getdata("odd_tile_length.fits", ext=1)
        print(d)
    except OSError as error:
        print(error.kind, error.strerror)
"#;
    let (ran, _directory) = run_in("fits_damaged", "fits-damaged", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "ErrorKind.INVALID_DATA Checksum verification failed for HDU ('A/B', 1).\n\
         ErrorKind.INVALID_DATA too_many_pixels.fits: the compressed image is larger than its 8 \
         bytes hold\n\
         ErrorKind.INVALID_DATA blank_and_huge.fits: the compressed image is larger than its 34 \
         bytes hold\n\
         ErrorKind.INVALID_DATA too_many_axes.fits: the FITS header has NAXIS = 999999999\n\
         ErrorKind.INVALID_DATA short_row.fits: the compressed image's column COMPRESSED_DATA \
         ends past its row\n\
         ErrorKind.INVALID_DATA huge_descriptor.fits: the descriptor of tile 1 points past the \
         heap\n\
         ErrorKind.INVALID_DATA the FITS header describes more data than a file can hold\n\
         ErrorKind.INVALID_DATA plio_before_first.fits: a PLIO_1 tile sets a pixel before its \
         first\n\
         [1 2 3 4]\n\
         ErrorKind.INVALID_DATA text_zscale.fits: the compressed image's column ZSCALE holds \
         type A\n\
         ErrorKind.INVALID_DATA dither_without_quotes.fits: the compressed image's ZQUANTIZ, \
         SUBTRACTIVE_DITHER_1, is not known\n\
         ErrorKind.INVALID_DATA missing_tform.fits: the card TFORM1 names no type\n\
         ErrorKind.INVALID_DATA the tiles of the compressed FITS image decode to 0 bytes, not \
         the 18000000000000 of the image\n\
         [-1  0]\n\
         ErrorKind.INVALID_DATA infinite_setting.fits: the card ZVAL1 does not hold a whole \
         number\n\
         ErrorKind.INVALID_DATA odd_tile_length.fits: a tile of the compressed image holds 10 \
         bytes for 4 pixels\n"
    );
    Ok(())
}

/// Images of whole numbers of 1, 2 and 4 bytes, from nearly flat to as wide as their type, with
/// jumps, read back as they were from `RICE_1` tiles long enough for the decoder's quick way, a row
/// or a part of several rows to a tile.
#[test]
fn rice_tiles_of_every_width_and_noise_read_back() -> io::Result<()> {
    let program = r#"import fits
from random import Philox


def main() -> Raises[None, OSError | ValueError]:
    draw = Philox(5)
    for bits in range(1, 32):
        whole: Array[i32, 2] = Array.zeros((20, 300), i32)
        for row in range(20):
            for column in range(300):
                jump = 2.0**bits if draw.uniform() < 0.01 else 2.0 ** (0.5 * f64(bits))
                whole[row, column] = i32(int((draw.uniform() - 0.5) * jump))
        tile = (1, 300) if bits % 2 == 0 else (7, 130)
        fits.CompImageHDU(whole, compression_type="RICE_1", tile_shape=tile).writeto(
            "wide.fits", overwrite=True
        )
        back: Array[i32, 2] = fits.getdata("wide.fits")
        same = (back == whole).all()
        if bits <= 16:
            short = whole.astype(i16)
            fits.CompImageHDU(short, compression_type="RICE_1", tile_shape=tile).writeto(
                "short.fits", overwrite=True
            )
            shorts: Array[i16, 2] = fits.getdata("short.fits")
            same = same and (shorts == short).all()
        if bits <= 7:
            byte = (whole + 64).astype(u8)
            fits.CompImageHDU(byte, compression_type="RICE_1", tile_shape=tile).writeto(
                "byte.fits", overwrite=True
            )
            bytes_back: Array[u8, 2] = fits.getdata("byte.fits")
            same = same and (bytes_back == byte).all()
        if not same:
            print(f"images of {bits} bits differ")
    print("done")
"#;
    let (ran, _directory) = run("fits-rice-widths", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// The header of a compressed image is the image's, card for card as `AstroPy` gives it, from
/// `fits.getheader` and from `fits.open`, for tables `AstroPy` and other programs write;
/// `disable_image_compression=True` gives the table's; `fits.info` prints both as `AstroPy` does;
/// and a header changed in update mode is stored in the table's, with the pixels as they were
/// (roadmap 4.2.19.26). It was the table's own header, which made a plain image written with it
/// claim to be a compressed table.
#[test]
fn a_compressed_image_has_the_image_s_header() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_compressed_headers/headers.byn");
    let (ran, _directory) = run_in(
        "fits_compressed_headers",
        "fits-compressed-headers",
        program,
    )?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let expected = [
        include_str!("../fixtures/fits_compressed_headers/headers.txt"),
        "INFO\n",
        include_str!("../fixtures/fits_compressed_headers/info.txt"),
        "UPDATED\n",
        include_str!("../fixtures/fits_compressed_headers/updated.txt"),
        "KEPT True True True\nPIXELS 1.0 [5, 8]\nFalse 12\n",
    ];
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected.concat());
    Ok(())
}
