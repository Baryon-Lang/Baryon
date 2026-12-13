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
        if let Some(file) = path
            .file_name()
            .filter(|file| file.as_encoded_bytes().starts_with(b"bright."))
        {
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
        ValueError: bright.csv: the header has no column 'Nom'\nValueError: bright.txt: the \
        format cannot be told from the file's name; give format=\nValueError: bright.csv: \
        ra_unit is 'arcsec', not deg, hourangle or rad\nValueError: bright.csv, row 4: 'alf Lyr' \
        is not an angle, as a right ascension must be\nValueError: bright.fits: the format \
        'votable' is not one of ascii.csv, ascii.tab, ascii.ecsv, ascii.fixed_width_no_header, \
        parquet, fits\n"
    );
}
