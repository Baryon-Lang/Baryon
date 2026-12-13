//! The `OpenNGC` extract in the repository's `data/openngc` folder (decision 0085, roadmap
//! 4.2.4.4), looked up as the last catalog searched: Messier, NGC and IC numbers and common
//! names find their objects at `OpenNGC`'s positions, a catalog the program adds after the
//! extract is still searched before it, and a miss lists the catalogs in the order searched.
//!
//! Reading the real extract also keeps its column map from drifting away from the file that
//! `data/openngc/generate.py` writes, and every tenth row's position is `AstroPy`'s to the last
//! bit.

use super::{baryon_build, package};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The program of [`openngc_is_searched_last`].
const PROGRAM: &str = r#"
from astrobaryon.coordinates import Catalog, Catalogs, NameResolveError


def main() -> Raises[None, OSError | ValueError]:
    catalogs = Catalogs()
    catalogs.add_openngc("openngc.tsv")
    catalogs.add(Catalog("mine.csv", names=["name"], ra="ra", dec="dec"))
    names = ["M31", "m 031", "NGC 224", "andromeda galaxy", "IC 11", "NGC 281", "M45",
             "Pleiades", "M102", "Stephan's Quintet", "M 1"]
    for name in names:
        try:
            entry = catalogs.lookup(name)
            print(name, "|", entry.catalog, entry.name, f"{entry.ra:.6f}", f"{entry.dec:.6f}")
        except NameResolveError as error:
            print(error.message)
    try:
        catalogs.lookup("Xyzzy")
    except NameResolveError as error:
        print(error.message)
"#;

/// What [`PROGRAM`] prints: `OpenNGC`'s sexagesimal positions in degrees, the program's own
/// catalog winning on M 1, and the miss naming both files in the order searched.
const EXPECTED: &str = "\
M31 | openngc.tsv NGC0224 10.684792 41.269056
m 031 | openngc.tsv NGC0224 10.684792 41.269056
NGC 224 | openngc.tsv NGC0224 10.684792 41.269056
andromeda galaxy | openngc.tsv NGC0224 10.684792 41.269056
IC 11 | openngc.tsv NGC0281 13.247292 56.621889
NGC 281 | openngc.tsv NGC0281 13.247292 56.621889
M45 | openngc.tsv Mel022 56.869167 24.105278
Pleiades | openngc.tsv Mel022 56.869167 24.105278
M102 | openngc.tsv NGC5457 210.802250 54.348944
Stephan's Quintet | openngc.tsv HCG092 338.995833 33.958333
M 1 | mine.csv M 1 1.000000 2.000000
Unable to find coordinates for name 'Xyzzy' in mine.csv, openngc.tsv
";

/// The extract `data/openngc/generate.py` writes.
fn extract() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/openngc/openngc.tsv"
    ))
}

#[test]
fn openngc_is_searched_last() -> io::Result<()> {
    let program = PROGRAM.strip_prefix('\n').unwrap_or(PROGRAM);
    let directory = package("openngc", &[("main.byn", program)])?;
    fs::copy(extract(), directory.join("openngc.tsv"))?;
    fs::write(directory.join("mine.csv"), "name,ra,dec\nM 1,1.0,2.0\n")?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    assert!(run.status.success(), "{run:?}");
    assert_eq!(String::from_utf8_lossy(&run.stdout), EXPECTED);
    Ok(())
}

/// The positions `AstroPy` 8.0.2's `Angle` reads from every tenth row of the extract, as
/// `name<TAB>ra<TAB>dec`, written by `tests/fixtures/openngc/generate.py`.
const ASTROPY_POSITIONS: &str = include_str!("../fixtures/openngc/positions.txt");

/// Every name in [`ASTROPY_POSITIONS`] finds its own row, at the position `AstroPy` reads from
/// the same sexagesimal text, bit for bit.
#[test]
fn openngc_positions_are_astropys() -> io::Result<()> {
    let names: Vec<String> = ASTROPY_POSITIONS
        .lines()
        .filter_map(|line| line.split('\t').next())
        .map(|name| format!("{name:?}"))
        .collect();
    let program = format!(
        "from astrobaryon.coordinates import Catalogs, NameResolveError\n\n\n\
         def main() -> Raises[None, NameResolveError | OSError | ValueError]:\n    \
         catalogs = Catalogs()\n    \
         catalogs.add_openngc(\"openngc.tsv\")\n    \
         names = [{}]\n    \
         for name in names:\n        \
         entry = catalogs.lookup(name)\n        \
         print(f\"{{entry.name}}\\t{{entry.ra}}\\t{{entry.dec}}\")\n",
        names.join(", ")
    );
    let directory = package("openngc-positions", &[("main.byn", program.as_str())])?;
    fs::copy(extract(), directory.join("openngc.tsv"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    assert!(run.status.success(), "{run:?}");
    assert_eq!(String::from_utf8_lossy(&run.stdout), ASTROPY_POSITIONS);
    Ok(())
}
