//! `hdu.section`, a part of a FITS image read without the rest, and `fits.table_to_hdu` (roadmap
//! 4.2.19.13). The cuts are those `AstroPy` 8.0.3 gives for the same program; it prints whole
//! numbers, as its arrays keep the file's type, and stops at the section of an HDU made in memory.
//! `fits.getdata(path, header=True)` too (roadmap 4.2.5.10), with the pixels and cards that
//! `AstroPy` gives. The programs run under Valgrind on Linux.

use super::time_columns::run;
use std::io;

/// Indexes, slices that run backwards, skip and pass the ends, and `...`, of an image in a file,
/// of a compressed one and of one the program made.
const CUTS: &str = r#"import fits


def show(hdu: fits.HDU) -> Raises[None, OSError | IndexError]:
    section = hdu.section
    print(section.shape)
    corner: Array[f32, 3] = section[0:1, -2:, 1:3]
    print(corner)
    plane: Array[f64, 2] = section[1, ::-1, ::4]
    print(plane)
    column: Array[f64, 1] = section[..., 2, 3]
    print(column)
    clipped: Array[f64, 2] = section[0, 2:99]
    print(clipped.shape)
    try:
        beyond: Array[f64, 2] = section[-3]
        print(beyond)
    except IndexError as error:
        print(error.message)
    try:
        most: Array[f64, 2] = section[0, 0, 0, 0]
        print(most)
    except IndexError as error:
        print(error.message)


def main() -> Raises[None, OSError | IndexError | ValueError | fits.VerifyError]:
    cube = Array.arange(48).reshape((2, 4, 6)).copy()
    raw = (cube + 32760).astype(u16)
    fits.writeto("cube.fits", raw, overwrite=True)
    fits.CompImageHDU(raw).writeto("packed.fits", overwrite=True)
    with fits.open("cube.fits") as hdul:
        show(hdul[0])
        counts: Array[u16, 1] = hdul[0].section[1, 0, 2:5]
        print(counts)
    with fits.open("packed.fits") as packed:
        show(packed[1])
    show(fits.ImageHDU(raw))
"#;

/// What [`CUTS`] prints: the same three times, and the counts read as the file stores them.
const CUTS_SHOWN: &str = "\
[2, 4, 6]
[[[32773. 32774.]
  [32779. 32780.]]]
[[32802. 32806.]
 [32796. 32800.]
 [32790. 32794.]
 [32784. 32788.]]
[32775. 32799.]
(2, 6)
Index -1 out of range.
too many indices for array
[32786 32787 32788]
[2, 4, 6]
[[[32773. 32774.]
  [32779. 32780.]]]
[[32802. 32806.]
 [32796. 32800.]
 [32790. 32794.]
 [32784. 32788.]]
[32775. 32799.]
(2, 6)
Index -1 out of range.
too many indices for array
[2, 4, 6]
[[[32773. 32774.]
  [32779. 32780.]]]
[[32802. 32806.]
 [32796. 32800.]
 [32790. 32794.]
 [32784. 32788.]]
[32775. 32799.]
(2, 6)
Index -1 out of range.
too many indices for array
";

/// Sections hold the pixels `AstroPy`'s do, whatever holds the image.
#[test]
fn sections_hold_the_pixels_picked() -> io::Result<()> {
    let (shown, _) = run("fits-section-cuts", CUTS, &[], &[])?;
    assert_eq!(shown, CUTS_SHOWN);
    Ok(())
}

/// An image read in several windows, rows far apart, scaled pixels with a missing one, a slice
/// of nothing, a section of another rank, an HDU without an image, and a file cut short.
const PLACES: &str = r#"
import fits


def failed(section: fits.Section):
    try:
        image: Array[f64, 2] = section[0:1, 0:1]
        print(image)
    except OSError as error:
        print(error.strerror)
    except IndexError as error:
        print(error.message)


def main() -> Raises[None, OSError | IndexError | ValueError | KeyError]:
    wide = (Array.arange(6000000) % 251).astype(u8).reshape((2000, 3000)).copy()
    fits.writeto("wide.fits", wide)
    with fits.open("wide.fits") as hdul:
        most: Array[u8, 2] = hdul[0].section[:, 100:2900]
        print((most == wide[:, 100:2900]).all())
        few: Array[u8, 1] = hdul[0].section[::-700, 5]
        print(few)
        rows: Array[u8, 2] = hdul[0].section[500:1900]
        print((rows == wide[500:1900, :]).all())
        nothing: Array[u8, 2] = hdul[0].section[7:7]
        print(nothing.shape)
        line: Array[u8, 1] = hdul[0].section[1999, ::-1400]
        print(line)
    fits.writeto("scaled.fits", Array([[1, -1], [3, 4]]).astype(i16))
    fits.setval("scaled.fits", "BSCALE", value=0.5)
    fits.setval("scaled.fits", "BZERO", value=10.0)
    fits.setval("scaled.fits", "BLANK", value=-1)
    with fits.open("scaled.fits") as hdul:
        half: Array[f64, 2] = hdul[0].section[:, 1:]
        print(half)
    failed(fits.ImageHDU(Array([1.0, 2.0])).section)
    failed(fits.PrimaryHDU().section)
    print(fits.PrimaryHDU().section.shape)
    stars = DataFrame({"mag": Array([1.5, 2.5])})
    table = fits.table_to_hdu(stars, name="STARS")
    print(table.name, table.columns.names, table.section.shape)
    failed(table.section)
    raw = Array.fromfile("wide.fits", u8)
    raw[:3000000].tofile("short.fits")
    with fits.open("short.fits") as hdul:
        failed(hdul[0].section)
"#;

/// What [`PLACES`] prints.
const PLACES_SHOWN: &str = "\
True
[113 230  96]
True
(0, 3000)
[ 95 201  56]
[[nan]
 [12.]]
too many indices for array
the HDU: HDU 0 of the FITS file holds no image
[]
STARS ['mag'] []
the HDU: HDU 1 of the FITS file is not an image
short.fits: the file ends inside the FITS image
";

/// A section reads right wherever its rows lie, and says why it cannot be read.
#[test]
fn sections_are_read_in_windows_and_fail_with_reasons() -> io::Result<()> {
    let (shown, _) = run("fits-section-places", PLACES, &[], &[])?;
    assert_eq!(shown, PLACES_SHOWN);
    Ok(())
}

/// Parts of images larger than one thread reads alone: whole rows, rows cut at both ends, every
/// third row, planes of a cube, a column, and rows run backwards, of numbers kept, widened and
/// shifted by `BZERO`, from a file whose name has spaces.
const LARGE: &str = r#"
import fits


def main() -> Raises[None, OSError | IndexError | ValueError]:
    name = "a large image.fits"
    image = (Array.arange(3000000) % 65521).astype(u16).reshape((1500, 2000)).copy()
    fits.writeto(name, image)
    with fits.open(name) as hdul:
        rows: Array[u16, 2] = hdul[0].section[100:1400]
        print((rows == image[100:1400, :]).all())
        cut: Array[u16, 2] = hdul[0].section[100:1400, 3:1998]
        print((cut == image[100:1400, 3:1998]).all())
        wide: Array[f64, 2] = hdul[0].section[::3, 1:]
        print((wide == image[::3, 1:].astype(f64)).all())
        column: Array[u16, 1] = hdul[0].section[:, 1234]
        print((column == image[:, 1234]).all())
        turned: Array[u16, 2] = hdul[0].section[::-1]
        print((turned == image[::-1, :]).all())
        whole: Array[f32, 2] = hdul[0].data
        print((whole == image.astype(f32)).all())
    cube = Array.arange(3000000).astype(f32).reshape((30, 250, 400)).copy()
    fits.writeto(name, cube, overwrite=True)
    with fits.open(name) as hdul:
        planes: Array[f32, 3] = hdul[0].section[1::2]
        print((planes == cube[1::2, :, :]).all())
        slab: Array[f32, 3] = hdul[0].section[4:28, 10:240, 5:]
        print((slab == cube[4:28, 10:240, 5:]).all())
"#;

/// Large parts, which every core reads together, hold the pixels their places in the file give.
#[test]
fn large_sections_are_read_on_every_core() -> io::Result<()> {
    let (shown, _) = run("fits-section-large", LARGE, &[], &[])?;
    assert_eq!(shown, "True\n".repeat(8));
    Ok(())
}

/// Parts of compressed images, picked at random but the same on every run, of tiles of several
/// shapes: beside the whole image, also where the tiles touched lie megabytes apart in the file, and
/// with a tile damaged that no part touches.
const TILED: &str = r#"
import fits
import random


def pick(rng: InOut[random.Random], size: int) -> tuple[int, int, int]:
    first = rng.randint(0, size - 1)
    if rng.random() < 0.3:
        return (first, first + 1, 1)
    return (first, rng.randint(first, size), rng.randint(1, 3))


def right(name: str, cube: Array[i16, 3]) -> Raises[int, OSError | IndexError]:
    rng = random.Random(7)
    good = 0
    with fits.open(name) as hdul:
        section = hdul[1].section
        for _ in range(12):
            a, b, s = pick(rng, cube.shape[0])
            c, d, t = pick(rng, cube.shape[1])
            e, f, u = pick(rng, cube.shape[2])
            box: Array[i16, 3] = section[a:b:s, c:d:t, e:f:u]
            wanted = cube[a:b:s, c:d:t, e:f:u].copy()
            good += 1 if box.shape == wanted.shape and (box == wanted).all() else 0
            line: Array[i16, 1] = section[a:b:s, c, e]
            good += 1 if (line == cube[a:b:s, c, e]).all() else 0
            back: Array[i16, 2] = section[a, ::-t, e:f:u]
            good += 1 if (back == cube[a, ::-t, e:f:u]).all() else 0
    return good


def main() -> Raises[None, OSError | IndexError | ValueError]:
    cube = (Array.arange(1890) * 37 % 1009).astype(i16).reshape((7, 15, 18)).copy()
    for tiles in [(1, 1, 18), (3, 8, 8), (7, 4, 5), (2, 15, 1), (7, 15, 18)]:
        fits.CompImageHDU(cube, tile_shape=tiles).writeto("tiled.fits", overwrite=True)
        print(right("tiled.fits", cube))
    for thin in [cube[:1, :, :].copy(), cube[:, :1, :].copy(), cube[:, :, :1].copy()]:
        tiles = (min(3, thin.shape[0]), min(5, thin.shape[1]), min(7, thin.shape[2]))
        fits.CompImageHDU(thin, tile_shape=tiles).writeto("tiled.fits", overwrite=True)
        print(right("tiled.fits", thin))

    large = (Array.arange(6000000) % 32003).astype(i16).reshape((2000, 3000)).copy()
    hdu = fits.CompImageHDU(large, compression_type="NOCOMPRESS", tile_shape=(200, 250))
    hdu.writeto("large.fits")
    with fits.open("large.fits") as hdul:
        part: Array[i16, 2] = hdul[1].section[150:1850, 700:760]
        print((part == large[150:1850, 700:760]).all())

    fits.CompImageHDU(cube).writeto("tiled.fits", overwrite=True)
    raw = Array.fromfile("tiled.fits", u8)
    # The descriptor of the first tile: it points past the heap.
    start = 0
    while raw[start : start + 8].tobytes().decode() != "XTENSION":
        start += 2880
    while raw[start : start + 8].tobytes().decode() != "END     ":
        start += 80
    raw[start // 2880 * 2880 + 2880 + 4] = 127
    raw.tofile("tiled.fits")
    with fits.open("tiled.fits") as hdul:
        plane: Array[i16, 2] = hdul[1].section[1]
        print((plane == cube[1, :, :]).all())
        try:
            corner: Array[i16, 1] = hdul[1].section[0, 0]
            print(corner)
        except OSError as error:
            print(error.strerror)
"#;

/// A part of a compressed image is what the whole image holds there, and only the tiles that it
/// touches are read.
#[test]
fn sections_of_compressed_images_read_the_tiles_they_touch() -> io::Result<()> {
    let (shown, _) = run("fits-section-tiled", TILED, &[], &[])?;
    let wanted = format!(
        "{}True\nTrue\ntiled.fits: the descriptor of tile 1 points past the heap\n",
        "36\n".repeat(8)
    );
    assert_eq!(shown, wanted);
    Ok(())
}

/// `fits.getdata(path, header=True)` gives an image and the header of the HDU it is in, chosen as
/// `AstroPy` chooses it, of a plain, a second and a compressed HDU, and raises `getdata`'s errors.
/// Taken apart, kept whole, returned and thrown away, nothing leaks.
#[test]
fn an_image_and_its_header_come_as_a_pair() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_pair/pairs.byn");
    let (shown, _) = run("fits-pair", program, &[], &[])?;
    assert_eq!(shown, include_str!("../fixtures/fits_pair/pairs.txt"));
    Ok(())
}
