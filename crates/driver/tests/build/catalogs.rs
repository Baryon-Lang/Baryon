//! Offline catalog lookup (decision 0080, roadmap 4.2.4.3), built and run: a program describes
//! catalogs in every format the lookup reads, looks names up as people write them, and gets the
//! positions `AstroPy` reads from the same files; a map that does not fit its file is a
//! `ValueError` that says why.
//!
//! The files in `tests/fixtures/catalogs` were written by `AstroPy` 8.0.2; its `README.md` says
//! what each holds.

use super::{Scratch, baryon_build, package};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// The directory of catalogs `AstroPy` wrote.
fn fixtures() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/catalogs"
    ))
}

/// Builds `program` as the package `name` with the catalogs beside it, runs it there, and
/// returns what it printed and the package's directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let program = program.strip_prefix('\n').unwrap_or(program);
    let directory = package(name, &[("main.byn", program)])?;
    for entry in fs::read_dir(fixtures())? {
        let path = entry?.path();
        if let Some(file) = path.file_name().filter(|file| {
            let name = file.as_encoded_bytes();
            name.starts_with(b"bright.") || name.ends_with(b".fits")
        }) {
            fs::copy(&path, directory.join(file))?;
        }
    }
    fs::write(directory.join("bright.txt"), "HIP\n1\n")?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    Ok((run, directory))
}

/// The program of [`names_are_found_in_every_format`].
const PROGRAM: &str = r#"
from astrobaryon.coordinates import Catalog, Catalogs, CatalogEntry, NameResolveError


def show(entry: CatalogEntry):
    print(entry.catalog, entry.name, f"{entry.ra:.9f}", f"{entry.dec:.9f}")
    print("   ", entry.pm_ra_cosdec, entry.pm_dec, entry.parallax, entry.distance)
    print("   ", entry.radial_velocity, entry.epoch)


def one(name: str, catalog: Owned[Catalog]) -> Raises[None, OSError | ValueError]:
    catalogs = Catalogs()
    catalogs.add(catalog)
    try:
        show(catalogs.lookup(name))
    except NameResolveError as error:
        print(error.message)


def bad(catalog: Owned[Catalog]) -> Raises[None, OSError]:
    try:
        one("Vega", catalog)
    except ValueError as error:
        print("ValueError:", error.message)


def main() -> Raises[None, OSError | ValueError | NameResolveError]:
    one(
        "hip 32349",
        Catalog(
            "bright.csv",
            names=["HIP", "Name", "Bayer"],
            prefix="HIP",
            ra="RAdeg",
            dec="DEdeg",
            pm_ra_cosdec="pmRA",
            pm_dec="pmDE",
            parallax="Plx",
            epoch=1991.25,
        ),
    )
    one(
        "alf  car",
        Catalog(
            "bright.ecsv",
            names=["Name", "Bayer"],
            ra="RAdeg",
            dec="DEdeg",
            parallax="Plx",
        ),
    )
    one(
        "HIP069673",
        Catalog(
            "bright.parquet",
            names=["HIP"],
            prefix="HIP",
            ra="RAdeg",
            dec="DEdeg",
            distance="B-V",
        ),
    )
    one("vega", Catalog("bright.fits", names=["Name"], ra="RAdeg", dec="DEdeg", pm_dec="pmDE"))
    one(
        "CAPELLA",
        Catalog(
            "bright.tsv",
            names=["name"],
            ra="ra",
            dec="dec",
            ra_unit="hourangle",
            epoch_column="epoch",
        ),
    )
    one(
        "Alf Lyr",
        Catalog(
            "bright.dat",
            names=["HIP", "Names"],
            prefix="HIP",
            separator=",",
            ra="RA",
            dec="DE",
            ra_unit="hourangle",
            col_names=["HIP", "RA", "DE", "Names"],
            col_starts=[0, 7, 20, 33],
            col_ends=[5, 18, 31, 60],
        ),
    )
    one("M31", Catalog("bright.csv", names=["Name"], ra="RAdeg", dec="DEdeg"))
    catalogs = Catalogs()
    try:
        catalogs.lookup("Vega")
    except NameResolveError as error:
        print(error.message)
    catalogs.add(Catalog("bright.tsv", names=["name"], ra="ra", dec="dec", ra_unit="hourangle"))
    catalogs.add(Catalog("bright.fits", names=["Name", "Bayer"], ra="RAdeg", dec="DEdeg"))
    first = catalogs.lookup("vega")
    second = catalogs.lookup("alf lyr")
    print(first.catalog, second.catalog)
    bad(Catalog("bright.csv", names=["Nom"], ra="RAdeg", dec="DEdeg"))
    bad(Catalog("bright.txt", names=["Name"], ra="RAdeg", dec="DEdeg"))
    bad(Catalog("bright.csv", names=["Name"], ra="RAdeg", dec="DEdeg", ra_unit="arcsec"))
    bad(Catalog("bright.csv", names=["Name"], ra="Bayer", dec="DEdeg"))
    bad(Catalog("bright.fits", names=["Name"], ra="RAdeg", dec="DEdeg", format="votable"))
"#;

/// A name is found in a catalog of each format, CSV, ECSV, Parquet, FITS, TSV with sexagesimal
/// text and fixed-width text with several names a cell, whatever its case, spaces and leading
/// zeros; the position is the one `AstroPy`'s `Angle` reads, and the other columns, one named
/// `B-V` among them, come with it. A miss names the catalogs searched, catalogs are searched in
/// the order they were added, and a map that does not fit its file is a `ValueError`.
#[test]
fn names_are_found_in_every_format() {
    let (output, _) = run("catalogs", PROGRAM).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "bright.csv HIP 32349 101.287154167 -16.716116667\n    -546.01 -1223.07 379.21 None\n    \
        None 1991.25\nbright.ecsv Canopus 95.987958333 -52.695661111\n    None None 10.55 \
        None\n    None None\nbright.parquet HIP 69673 213.915300000 19.182408333\n    None None \
        None 1.239\n    None None\nbright.fits Vega 279.234733333 38.783688889\n    None 286.23 \
        None None\n    None None\nbright.tsv Capella 79.172329167 45.997991667\n    None None \
        None None\n    None 2000.0\nbright.dat HIP 91262 279.234733333 38.783688889\n    None \
        None None None\n    None None\nUnable to find coordinates for name 'M31' in bright.csv\n\
        Unable to find coordinates for name 'Vega' in no catalogs\nbright.tsv bright.fits\n\
        ValueError: bright.csv: the header has no column 'Nom'; it has HIP, Name, Bayer, \
        RAdeg, DEdeg, pmRA, pmDE, Plx, B-V\nValueError: bright.txt: the \
        format cannot be told from the file's name; give format=\nValueError: bright.csv: \
        ra_unit is 'arcsec', not deg, hourangle or rad\nValueError: bright.csv, row 4: 'alf Lyr' \
        is not an angle, as a right ascension must be\nValueError: bright.fits: the format \
        'votable' is not one of ascii.csv, ascii.tab, ascii.ecsv, ascii.fixed_width_no_header, \
        parquet, fits\n"
    );
}

/// A position's marks say what each part is, as `AstroPy`'s `Angle` reads them: `10h20m` is in
/// hours in a column of degrees, `10d20s` and `20m30s` skip a part and are errors, where they
/// were read as `10d20m` and `20d30m` (roadmap 1.9.1327, issue #1887).
#[test]
fn marks_name_the_parts_of_a_position() -> io::Result<()> {
    let (output, _) = run(
        "catalog-cells",
        include_str!("../fixtures/catalogs/cells.byn"),
    )?;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        include_str!("../fixtures/catalogs/cells.txt")
    );
    Ok(())
}

/// A program that reads the last column of a fixed-width file to the end of the line, given as
/// the largest whole number.
const OPEN_ENDED: &str = r#"
from astrobaryon.coordinates import Catalog, Catalogs, NameResolveError


def main() -> Raises[None, NameResolveError | OSError | ValueError]:
    with open("fixed.txt", "w") as file:
        file.write("Star1 10.00 -20.00\n")
    catalogs = Catalogs()
    catalogs.add(
        Catalog(
            "fixed.txt",
            names=["name"],
            ra="ra",
            dec="dec",
            col_names=["name", "ra", "dec"],
            col_starts=[0, 6, 12],
            col_ends=[4, 10, 9223372036854775807],
        ),
    )
    star = catalogs.lookup("Star1")
    print(star.name, star.ra, star.dec)
"#;

/// A column's end past every line is the line's end, however large, where adding 1 to the
/// largest whole number overflowed (roadmap 1.9.1328, issue #1888).
#[test]
fn a_column_may_end_past_every_line() -> io::Result<()> {
    let (output, _) = run("catalog-open-ended", OPEN_ENDED)?;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Star1 10.0 -20.0\n"
    );
    Ok(())
}

/// A program that names a table of a FITS file by its HDU, from the first and from the last, or
/// names none.
const HDUS: &str = r#"
from astrobaryon.coordinates import Catalog, Catalogs, NameResolveError


def star(path: str, name: str, hdu: int | None):
    catalogs = Catalogs()
    catalogs.add(Catalog(path, names=["Name"], ra="RAdeg", dec="DEdeg", hdu=hdu))
    try:
        found = catalogs.lookup(name)
        print(hdu, found.name, f"{found.ra:.3f}")
    except NameResolveError as error:
        print(hdu, error.message)
    except ValueError as error:
        print(hdu, error.message)
    except OSError as error:
        print(hdu, error.strerror)


def main():
    star("hdus.fits", "Sirius", None)
    star("hdus.fits", "Vega", None)
    star("hdus.fits", "Sirius", 2)
    star("hdus.fits", "Sirius", -2)
    star("hdus.fits", "Vega", 3)
    star("hdus.fits", "Vega", -1)
    star("hdus.fits", "Vega", -3)
    star("hdus.fits", "Vega", -5)
    star("image.fits", "Vega", None)
"#;

/// A negative `hdu` counts from the last HDU, as `fits.getdata`'s does, where every one stood for
/// none; with none, the first table is read as `Table.read` reads it, also after an image (roadmap
/// 1.9.1371, issue #1996).
#[test]
fn an_hdu_counts_from_either_end() -> io::Result<()> {
    let (output, _) = run("catalog-hdus", HDUS)?;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "None Sirius 101.287\nNone Unable to find coordinates for name 'Vega' in hdus.fits\n\
         2 Sirius 101.287\n-2 Sirius 101.287\n3 Vega 279.235\n-1 Vega 279.235\n\
         -3 hdus.fits: HDU 1 is an image, not a binary table\n\
         -5 hdus.fits: the file has no HDU -5\nNone image.fits: No table found\n"
    );
    Ok(())
}
