//! Gzipped FITS files, `.fits.gz` (roadmap 4.2.19.29): each reader gives for one what it gives for
//! the file it unzips to, whatever its name, and refuses a damaged one without using up the memory.
//! What the readers give for a plain file is compared with `AstroPy` in the other tests of FITS
//! files. The programs run under Valgrind on Linux.

use super::time_columns::run;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Every reader of one file, plain and gzipped: in one member under a name that does not say so,
/// and in two members.
const READ: &str = r#"
from astrobaryon.table import Table
import fits
import gzip


class Star(Struct):
    id: int
    flux: float | None
    name: str


def show(
    path: str
) -> Raises[None, OSError | ValueError | KeyError | IndexError | fits.VerifyError]:
    with fits.open(path) as hdul:
        hdul.info()
        image: Array[f64, 2] = hdul["SCI"].data
        print(image)
        part: Array[f64, 2] = hdul["SCI"].section[1:, ::2]
        print(part)
        wholes: Array[u16, 1] = hdul["DQ"].data
        print(wholes)
        stars: DataFrame[Star] = hdul["CAT"].data
        print(stars)
        print(hdul["CAT"].columns.names, len(hdul.filename()) > 0)
        hdul[1].header["OBSERVER"] = "me"
        hdul.writeto("back.fits", overwrite=True)
    again: Array[f64, 2] = fits.getdata("back.fits", 1)
    observer: str = fits.getheader("back.fits", 1)["OBSERVER"]
    print(again[1, 2], observer)
    first: Array[f32, 2] = fits.getdata(path)
    last: Array[u16, 1] = fits.getdata(path, -2)
    print(first, last)
    rows: DataFrame[Star] = fits.getdata(path, 3)
    print(rows.flux)
    scale: float = fits.getheader(path, 1)["BSCALE"]
    name: str = fits.getheader(path, -1)["EXTNAME"]
    print(scale, name, len(fits.getheader(path)))
    print(fits.FITSDiff(path, "plain.fits").identical)
    table: DataFrame[Star] = Table.read(path, format="fits")
    print(table.name[1])


def main() -> Raises[None, OSError | ValueError | KeyError | IndexError | fits.VerifyError]:
    science = fits.ImageHDU(Array([[1, 2, 3], [4, 5, -1]]).astype(i16), name="SCI")
    flags = fits.ImageHDU(Array([40000, 1]).astype(u16), name="DQ")
    stars = DataFrame([Star(1, 2.5, "Vega"), Star(2, None, "Deneb")])
    table = fits.BinTableHDU(stars, name="CAT")
    fits.HDUList([fits.PrimaryHDU(), science, flags, table]).writeto("plain.fits")
    fits.setval("plain.fits", "BSCALE", value=0.5, ext=1)
    fits.setval("plain.fits", "BZERO", value=10.0, ext=1)
    fits.setval("plain.fits", "BLANK", value=-1, ext=1)
    plain = Array.fromfile("plain.fits", u8)
    gzip.compress(plain).tofile("image")
    with gzip.open("parts.fits.gz", "wb") as file:
        file.write(plain[:3000].copy())
    with gzip.open("parts.fits.gz", "ab") as file:
        file.write(plain[3000:].copy())
    show("plain.fits")
    print("==")
    show("image")
    print("==")
    show("parts.fits.gz")
"#;

/// What [`READ`] prints for one file, but for the file's name.
const READ_SHOWN: &str = "\
Filename: NAME
No.    Name      Ver    Type      Cards   Dimensions   Format
  0  PRIMARY       1 PrimaryHDU       4   ()      \n  \
1  SCI           1 ImageHDU        11   (3, 2)   int16 (rescales to float32)   \n  \
2  DQ            1 ImageHDU         9   (2,)   int16 (rescales to uint16)   \n  \
3  CAT           1 BinTableHDU     15   2R x 3C   [K, D, 5A]   \n\
[[10.5 11.  11.5]
 [12.  12.5  nan]]
[[12. nan]]
[40000     1]
   id  flux   name
0   1   2.5   Vega
1   2  <NA>  Deneb
['id', 'flux', 'name'] True
nan me
[[10.5 11.  11.5]
 [12.  12.5  nan]] [40000     1]
[2.5 None]
0.5 CAT 4
True
Deneb
";

/// A gzipped file gives what the file it unzips to gives.
#[test]
fn gzipped_files_read_as_plain_ones() -> io::Result<()> {
    let (shown, _) = run("fits-gzip-read", READ, &[], &[])?;
    let shown: Vec<&str> = shown.split("==\n").collect();
    assert_eq!(shown[0], READ_SHOWN.replace("NAME", "plain.fits"));
    assert_eq!(shown[1], READ_SHOWN.replace("NAME", "image"));
    assert_eq!(shown[2], READ_SHOWN.replace("NAME", "parts.fits.gz"));
    Ok(())
}

/// Damaged files, and what is not done with a gzipped one.
const REFUSED: &str = r#"
import fits
import gzip


def tried(path: str):
    try:
        print(len(fits.open(path)))
    except OSError as error:
        print(error.strerror)
    try:
        image: Array[f64, 2] = fits.getdata(path)
        print(image.sum())
    except OSError as error:
        print(error.strerror)
    try:
        print(len(fits.getheader(path)))
    except OSError as error:
        print(error.strerror)


def header(cards: list[str], blocks: int) -> Array[u8, 1]:
    text = "".join([f"{card:<80}" for card in cards])
    return f"{text:<{2880 * blocks}}".encode()


def main() -> Raises[None, OSError | ValueError | KeyError | IndexError | fits.VerifyError]:
    fits.writeto("a.fits", Array.arange(5000).astype(f64).reshape((50, 100)).copy())
    whole = gzip.compress(Array.fromfile("a.fits", u8))
    whole[: len(whole) // 2].copy().tofile("cut.gz")
    tried("cut.gz")
    wrong = whole.copy()
    wrong[len(wrong) - 6] = wrong[len(wrong) - 6] ^ u8(1)
    wrong.tofile("sum.gz")
    tried("sum.gz")
    first = ["SIMPLE  =                    T", "BITPIX  =                    8"]
    huge = first + ["NAXIS   =                    1", "NAXIS1  =     4000000000000000", "END"]
    gzip.compress(header(huge, 1)).tofile("huge.gz")
    tried("huge.gz")
    gzip.compress("a text".encode()).tofile("text.gz")
    tried("text.gz")
    gzip.compress(header(["XTENSION= 'IMAGE   '"], 1)).tofile("other.gz")
    tried("other.gz")
    whole.tofile("a.fits.gz")
    try:
        missing: Array[f64, 2] = fits.getdata("a.fits.gz", 4)
        print(missing)
    except OSError as error:
        print(error.strerror)
    try:
        summed: Array[f64, 2] = fits.getdata("a.fits.gz", checksum=True)
        print(summed)
    except OSError as error:
        print(error.strerror)
    try:
        fits.setval("a.fits.gz", "OBJECT", value="M31")
    except OSError as error:
        print(error.strerror)
    try:
        fits.append("a.fits.gz", Array.zeros((2, 2)))
    except OSError as error:
        print(error.strerror)
    try:
        fits.open("a.fits.gz", mode="update").close()
    except OSError as error:
        print(error.strerror)
    print((Array.fromfile("a.fits.gz", u8) == whole).all())
    fits.CompImageHDU(Array.zeros((8, 8), f32)).writeto("tiled.fits")
    gzip.compress(Array.fromfile("tiled.fits", u8)).tofile("tiled.fits.gz")
    print(len(fits.getheader("tiled.fits.gz", 1)))
    tried("tiled.fits.gz")
    with fits.open("tiled.fits.gz") as hdul:
        try:
            image: Array[f64, 2] = hdul[1].data
            print(image)
        except OSError as error:
            print(error.strerror)
"#;

/// What [`REFUSED`] prints.
const REFUSED_SHOWN: &str = "\
cut.gz: the gzipped file is damaged: Compressed file ended before the end-of-stream \
    marker was reached
cut.gz: the gzipped file is damaged: Compressed file ended before the end-of-stream \
    marker was reached
cut.gz: the gzipped file is damaged: Compressed file ended before the end-of-stream \
    marker was reached
sum.gz: the gzipped file is damaged: CRC check failed
sum.gz: the gzipped file is damaged: CRC check failed
6
huge.gz: the FITS header describes more data than the file holds
huge.gz: the FITS header describes more data than the file holds
huge.gz: the FITS header describes more data than the file holds
text.gz: the gzipped file is not a FITS file: it is too short
text.gz: the gzipped file is not a FITS file: it is too short
text.gz: the gzipped file is not a FITS file: it is too short
other.gz: the gzipped file is not a FITS file: it does not start with SIMPLE
other.gz: the gzipped file is not a FITS file: it does not start with SIMPLE
other.gz: the gzipped file is not a FITS file: it does not start with SIMPLE
a.fits.gz: there is no HDU 4; the file has 1
the file is gzipped; unpack it first, with gunzip
a.fits.gz: a gzipped file cannot be changed in place; unpack it first, with gunzip
a.fits.gz: a gzipped file cannot be changed in place; unpack it first, with gunzip
a.fits.gz: a gzipped file cannot be changed in place; unpack it first, with gunzip
True
7
2
the HDU: a tile-compressed image inside a gzipped file is not read yet; unpack it with gunzip
4
the HDU: a tile-compressed image inside a gzipped file is not read yet; unpack it with gunzip
";

/// A damaged file is an error, one that claims more than it holds uses no memory, and a gzipped
/// file is never changed.
#[test]
fn damaged_gzipped_files_are_refused() -> io::Result<()> {
    let (shown, _) = run("fits-gzip-refused", REFUSED, &[], &[])?;
    assert_eq!(shown, REFUSED_SHOWN);
    Ok(())
}

/// A header that goes on without its `END` card.
const ENDLESS: &str = r#"
import fits
import gzip


def main() -> Raises[None, OSError]:
    blanks = Array.fill((2880 * 4001,), u8(32))
    blanks[:80] = f"{'SIMPLE  =                    T':<80}".encode()
    gzip.compress(blanks, 1).tofile("endless.gz")
    try:
        print(len(fits.open("endless.gz")))
    except OSError as error:
        print(error.strerror)
"#;

/// A header without an end is given up on. Without Valgrind, which reads it 50 times as slowly.
#[test]
fn a_gzipped_header_without_an_end_is_refused() -> io::Result<()> {
    let directory = package("fits-gzip-endless", &[("main.byn", ENDLESS)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(executable).current_dir(&*directory).output()?;
    let shown = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(shown, "endless.gz: a header has no END card\n");
    Ok(())
}
