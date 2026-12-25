//! Cosmologies written to files and read back, `cosmo.write` and `Cosmology.read` (roadmap 4.2.8.3
//! and 4.2.8.6), against what `AstroPy` 8.0.3 writes and reads, the reference page's example, and
//! what is said of a file that is no cosmology.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// Builds `program` with the file `AstroPy` wrote, `planck`, beside it, and checks what it prints.
fn matches_astropy(
    name: &str,
    program: &str,
    planck: (&str, &str),
    wanted: &str,
) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    fs::write(directory.join(planck.0), planck.1)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), wanted);
    Ok(())
}

/// Models of all ten classes, with and without neutrinos and names, are written as `AstroPy` writes
/// them, byte for byte, and read back equal; and `AstroPy`'s own file of `Planck18` is read.
#[test]
fn files_match_astropy() -> io::Result<()> {
    matches_astropy(
        "cosmology-files",
        include_str!("../fixtures/cosmology/files.byn"),
        (
            "planck18.ecsv",
            include_str!("../fixtures/cosmology/planck18.ecsv"),
        ),
        include_str!("../fixtures/cosmology/files.txt"),
    )
}

/// The same for the machine-readable tables of the AAS journals (roadmap 4.2.8.6), for the models
/// that `AstroPy` can write in them.
#[test]
fn machine_readable_tables_match_astropy() -> io::Result<()> {
    matches_astropy(
        "cosmology-mrt",
        include_str!("../fixtures/cosmology/mrt.byn"),
        (
            "planck18.mrt",
            include_str!("../fixtures/cosmology/planck18.mrt"),
        ),
        include_str!("../fixtures/cosmology/mrt.txt"),
    )
}

/// A model without a name and without neutrinos, which `AstroPy` cannot write, reads back equal; and
/// a table that is no cosmology says what is wrong with it.
#[test]
fn machine_readable_tables_that_hold_no_cosmology_say_why() -> io::Result<()> {
    prints(
        "cosmology-mrt-refused",
        include_str!("../fixtures/cosmology/mrt_refused.byn"),
        include_str!("../fixtures/cosmology/mrt_refused.txt"),
    )
}

/// The reference page's example, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_file_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-cosmology.md");
    let section = (page.split("## Cosmologies in files\n").nth(1)).unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("cosmology-files-page", program, shown)
}

/// Changes one text of a written file at a time and reads it.
const REFUSED: &str = "\
from astrobaryon import units as u
from astrobaryon.cosmology import Cosmology, w0waCDM


def main() -> Raises[None, OSError | ValueError]:
    cosmo = w0waCDM(70.0, 0.3, 0.7, Tcmb0=2.7 * u.K)
    cosmo.write(\"given.txt\", format=\"ascii.ecsv\", overwrite=True)
    print(Cosmology.read(\"given.txt\", format=\"ascii.ecsv\"))
    for name, format in [(\"given.txt\", \"\"), (\"given.ecsv\", \"ascii.html\")]:
        try:
            cosmo.write(name, format)
        except ValueError as e:
            print(e)
    try:
        cosmo.write(\"given.txt\", \"ascii.ecsv\")
    except OSError as e:
        print(e)
    with open(\"given.txt\") as file:
        text = file.read()
    said(text, \"cosmology: w0waCDM\", \"cosmology: openCDM\")
    said(text, \"cosmology: w0waCDM\", \"cosmology: wCDM\")
    said(text, \"cosmology: w0waCDM\", \"author: me\")
    said(text, \"unit: km / (Mpc s), datatype\", \"unit: m / s, datatype\")
    said(text, \"null 70.0 0.3\", \"null 70.0 -0.3\")
    said(text, \"null 70.0 0.3\", \"null many 0.3\")
    said(text, \"[0.0,0.0,0.0]\", \"[0.0,0.0]\")
    said(text, \"[0.0,0.0,0.0]\", \"[0.0,,0.0]\")
    said(text, \"H0\", \"H1\")
    said(text, \"[0.0,0.0,0.0] 0.0 -1.0 0.0\\n\", \"\")
    said(text, \"\\nnull 70.0 0.3 0.7 2.7 3.04 [0.0,0.0,0.0] 0.0 -1.0 0.0\", \"\")
    said(text + \"null 70.0 0.3 0.7 2.7 3.04 [0.0,0.0,0.0] 0.0 -1.0 0.0\\n\", \"\", \"\")
    said(\"H0,Om0\\n70,0.3\\n\", \"\", \"\")


def said(text: str, old: str, new: str) -> Raises[None, OSError]:
    with open(\"changed.ecsv\", \"w\") as file:
        file.write(text if old == \"\" else text.replace(old, new))
    try:
        print(Cosmology.read(\"changed.ecsv\"))
    except ValueError as e:
        print(e)
";

/// A file that is no cosmology says what is wrong with it.
#[test]
fn files_that_hold_no_cosmology_say_why() -> io::Result<()> {
    prints(
        "cosmology-files-refused",
        REFUSED,
        include_str!("../fixtures/cosmology/files_refused.txt"),
    )
}
