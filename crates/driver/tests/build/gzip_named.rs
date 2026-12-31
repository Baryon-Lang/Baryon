//! Files whose name ends in `.gz` (roadmap 4.2.19.48): each writer of FITS files, tables, CSV files
//! and tables of numbers writes a gzip file of the bytes that it writes under a plain name, and
//! each reader reads it back. A name that promises another compression is refused, and the file that was
//! there stays. The programs run under Valgrind on Linux.

use super::time_columns::run;
use std::io;

/// Each writer, under a plain name and under one that ends in `.gz`.
const WRITTEN: &str = r#"
from astrobaryon.nddata import CCDData
from astrobaryon.table import Table
import astrobaryon.units as u
import fits
import gzip


class Star(Struct):
    id: int
    flux: float


def same(plain: str, packed: str) -> Raises[None, OSError]:
    held = Array.fromfile(packed, u8)
    bytes = gzip.decompress(held)
    wanted = Array.fromfile(plain, u8)
    print(packed, len(bytes) == len(wanted) and (bytes == wanted).all(), len(held) < len(wanted))


def main() -> Raises[None, OSError | ValueError | KeyError | fits.VerifyError]:
    image = Array.arange(12.0).reshape((3, 4))
    header = fits.Header()
    header["OBJECT"] = "M31"
    frame = DataFrame([Star(1, 2.5), Star(2, 0.5)])
    for end in ["", ".gz"]:
        fits.writeto(f"image.fits{end}", image, header)
        hdu = fits.PrimaryHDU(image)
        hdu.writeto(f"hdu.fits{end}")
        fits.HDUList([hdu, fits.BinTableHDU(frame)]).writeto(f"both.fits{end}")
        fits.append(f"added.fits{end}", image)
        fits.writeto(f"frame.fits{end}", frame)
        CCDData(image, unit=u.adu).write(f"ccd.fits{end}")
        fits.CompImageHDU(Array.zeros((64, 64), i16)).writeto(f"tiled.fits{end}")
        Table.write(frame, f"table.fits{end}")
        for format in ["ascii.ecsv", "ascii.csv", "votable", "ascii.fixed_width", "ascii.mrt"]:
            Table.write(frame, f"{format}{end}", format=format)
        frame.to_csv(f"frame.csv{end}")
        Array.savetxt(f"plain.txt{end}", image)
        Array.savetxt(f"row.txt{end}", image[0])
        Array.savetxt(f"format.txt{end}", image, fmt="%.2f", header="four numbers")
    names = ["image.fits", "hdu.fits", "both.fits", "added.fits", "frame.fits", "ccd.fits"]
    names.extend(["tiled.fits", "table.fits", "ascii.ecsv", "ascii.csv", "votable"])
    names.extend(["ascii.fixed_width", "ascii.mrt", "frame.csv", "plain.txt", "format.txt"])
    names.append("row.txt")
    for name in names:
        same(name, name + ".gz")
    for format in ["ascii.ecsv", "ascii.csv", "votable", "ascii.fixed_width", "ascii.mrt"]:
        back: DataFrame[Star] = Table.read(f"{format}.gz", format=format)
        print(format, back.id.sum(), back.flux.sum())
    again: DataFrame[Star] = DataFrame.read_csv("frame.csv.gz")
    print(again.id.sum(), again.flux.sum())
    print((Array.loadtxt("plain.txt.gz") == image).all())
    print(Array.loadtxt("format.txt.gz", skiprows=2, usecols=[3, 0], max_rows=1))
    row: Array[f64, 1] = Array.loadtxt("row.txt.gz")
    print(row)
"#;

/// What [`WRITTEN`] prints. The last column says whether the file is smaller, which three lines of
/// text are not.
const WRITTEN_SHOWN: &str = "\
image.fits.gz True True
hdu.fits.gz True True
both.fits.gz True True
added.fits.gz True True
frame.fits.gz True True
ccd.fits.gz True True
tiled.fits.gz True True
table.fits.gz True True
ascii.ecsv.gz True True
ascii.csv.gz True False
votable.gz True True
ascii.fixed_width.gz True False
ascii.mrt.gz True True
frame.csv.gz True False
plain.txt.gz True True
format.txt.gz True True
row.txt.gz True True
ascii.ecsv 3 3.0
ascii.csv 3 3.0
votable 3 3.0
ascii.fixed_width 3 3.0
ascii.mrt 3 3.0
3 3.0
True
[[7. 4.]]
[0. 1. 2. 3.]
";

/// A file under a name that ends in `.gz` holds, gzipped, the bytes of the file under a plain name.
#[test]
fn a_name_that_ends_in_gz_gives_a_gzip_file() -> io::Result<()> {
    let (shown, _) = run("gzip-named-written", WRITTEN, &[], &[])?;
    assert_eq!(shown, WRITTEN_SHOWN);
    Ok(())
}

/// What is refused, and what is left of the files that were there; and a file of several members.
const REFUSED: &str = r#"
from pathlib import Path
import fits
import gzip
import os


class Star(Struct):
    id: int


def main() -> Raises[None, OSError | ValueError]:
    image = Array.zeros((2, 2))
    fits.writeto("old.fits.gz", image)
    before = Array.fromfile("old.fits.gz", u8)
    try:
        fits.writeto("old.fits.gz", Array.ones((2, 2)))
    except OSError as error:
        print(error.strerror)
    print((Array.fromfile("old.fits.gz", u8) == before).all())
    fits.writeto("old.fits.gz", Array.ones((2, 2)), overwrite=True)
    held: Array[f64, 2] = fits.getdata("old.fits.gz")
    print(held.sum())
    for end in ["bz2", "xz", "zst", "zip", "Z"]:
        try:
            fits.writeto(f"new.fits.{end}", image)
        except OSError as error:
            print(error)
    try:
        DataFrame([Star(1)]).to_csv("new.csv.XZ")
    except OSError as error:
        print(error)
    try:
        Array.savetxt("new.txt.bz2", image)
    except OSError as error:
        print(error)
    try:
        Array.savetxt("nowhere/new.txt.gz", image)
    except OSError as error:
        print(error)
    try:
        fits.writeto("nowhere/new.fits.gz", image)
    except OSError as error:
        print(error)
    print(len(list(Path(".").glob("new*"))), len(list(Path(".").glob("*.plain"))))
    # A plain file under such a name, as Baryon 1.0.0 wrote it, is still read.
    Path("plain.csv.gz").write_text("id\n7\n")
    stars: DataFrame[Star] = DataFrame.read_csv("plain.csv.gz")
    print(stars.id[0], Array.loadtxt("plain.csv.gz", skiprows=1))
    # Two members, of 4 MiB and of the rest.
    wide = Array.arange(600000).astype(f64)
    fits.writeto("wide.fits.gz", wide)
    fits.writeto("wide.fits", wide)
    unpacked = gzip.decompress(Array.fromfile("wide.fits.gz", u8))
    print(len(unpacked), (unpacked == Array.fromfile("wide.fits", u8)).all())
    cut = Array.fromfile("wide.fits.gz", u8)
    cut[:1000].copy().tofile("cut.csv.gz")
    try:
        broken: DataFrame[Star] = DataFrame.read_csv("cut.csv.gz")
        print(len(broken))
    except OSError as error:
        print(error)
"#;

/// What [`REFUSED`] prints.
const REFUSED_SHOWN: &str = r#"File old.fits.gz already exists. If you mean to replace it then use the argument "overwrite=True".
True
4.0
a .bz2 file is not written; end the name in .gz, or leave .bz2 out: 'new.fits.bz2'
a .xz file is not written; end the name in .gz, or leave .xz out: 'new.fits.xz'
a .zst file is not written; end the name in .gz, or leave .zst out: 'new.fits.zst'
a .zip file is not written; end the name in .gz, or leave .zip out: 'new.fits.zip'
a .Z file is not written; end the name in .gz, or leave .Z out: 'new.fits.Z'
a .XZ file is not written; end the name in .gz, or leave .XZ out: 'new.csv.XZ'
a .bz2 file is not written; end the name in .gz, or leave .bz2 out: 'new.txt.bz2'
[Errno 2] No such file or directory: 'nowhere/new.txt.gz'
[Errno 2] No such file or directory: 'nowhere/new.fits.gz'
0 0
7 [[7.]]
4803840 True
Compressed file ended before the end-of-stream marker was reached: 'cut.csv.gz'
"#;

/// A name that promises a compression that is not written is an error, as is a folder that is not
/// there, and no file is left behind.
#[test]
fn other_compressed_names_are_refused() -> io::Result<()> {
    let (shown, _) = run("gzip-named-refused", REFUSED, &[], &[])?;
    assert_eq!(shown, REFUSED_SHOWN);
    Ok(())
}
