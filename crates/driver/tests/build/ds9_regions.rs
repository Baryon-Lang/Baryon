//! `regions`, the region files of `SAOImage` DS9 read into apertures and written (roadmap 4.7.35),
//! against what `AstroPy`'s `regions` 0.13 and Photutils 3.1.1 make of the same file.
//! `tests/fixtures/ds9_regions/record.py` records it.

use super::library_warnings::prints_and_warns;
use super::{baryon_build, package, program_command, stderr};
use std::{fs, io};

/// The program that prints every aperture of `survey.reg`, or with an argument what it skips and
/// the apertures of the file it writes.
const PROGRAM: &str = include_str!("../fixtures/ds9_regions/regions.byn");

/// The region file, with every shape and frame, and the shapes that no aperture can hold.
const SURVEY: &str = include_str!("../fixtures/ds9_regions/survey.reg");

/// What `regions` and Photutils read in [`SURVEY`].
const RECORDED: &str = include_str!("../fixtures/ds9_regions/regions.txt");

/// Every shape an aperture can hold becomes the aperture that `regions` and Photutils make of it,
/// with its label, tags and settings. Every other one is in `skipped` with its reason, and the
/// file written of the regions reads back as the same ones.
#[test]
fn region_files_read_and_write_as_regions_does() -> io::Result<()> {
    let directory = package("ds9-regions", &[("main.byn", PROGRAM)])?;
    fs::write(directory.join("survey.reg"), SURVEY)?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let skipped = include_str!("../fixtures/ds9_regions/skipped.txt");
    for (arguments, expected) in [
        (&[][..], RECORDED.to_owned()),
        (&["written"][..], format!("{skipped}{RECORDED}")),
    ] {
        let ran = program_command(&program)
            .args(arguments)
            .current_dir(&directory)
            .output()?;
        assert_eq!(stderr(&ran), "");
        assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
        assert_eq!(ran.status.code(), Some(0));
    }
    Ok(())
}

/// A line that is not DS9's, and a region that DS9's format cannot hold, raise with the reason; a
/// file that exists is kept.
#[test]
fn region_files_refuse_what_the_format_does_not_hold() -> io::Result<()> {
    prints_and_warns(
        "ds9-regions-errors",
        include_str!("../fixtures/ds9_regions/errors.byn"),
        include_str!("../fixtures/ds9_regions/errors.txt"),
        "AstropyUserWarning: Cannot parse pixel region position coordinates, skipping: \
         circle(10,north,3)\n",
    )
}

/// The example of `docs/reference/regions.md` prints what the page says.
#[test]
fn the_region_file_page_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/regions.md");
    let block = |language: &str| {
        let start = format!("```{language}\n");
        let (_, rest) = page.split_once(&start).unwrap_or_default();
        rest.split_once("```").unwrap_or_default().0
    };
    prints_and_warns(
        "ds9-regions-page",
        block("python"),
        &format!("{}\n", block("text")),
        "AstropyUserWarning: a line has no area, skipping: line(10,10,40,40)\n",
    )
}
