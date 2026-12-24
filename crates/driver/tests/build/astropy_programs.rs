//! The five programs of `docs/reference/astropy-programs.md`, written as `AstroPy`'s users write
//! them: each Baryon version builds, runs without a warning and prints the text the page gives,
//! which `AstroPy` 8.0.3 printed. `tests/fixtures/astropy_programs/run_astropy.py` runs the page's
//! `AstroPy` programs again and compares.

use super::{baryon_build, package, program_command, stderr};
use std::io;

/// The page.
const PAGE: &str = include_str!("../../../../docs/reference/astropy-programs.md");

/// The text between `start` and the line that ends a block, in `section`.
fn block<'a>(section: &'a str, start: &str) -> &'a str {
    let after = section.split(start).nth(1).unwrap_or_default();
    after.split("```\n").next().unwrap_or_default()
}

/// Builds and runs the Baryon program under the heading `title` beside the page's files, and
/// compares what it prints.
fn runs(title: &str, name: &str) -> io::Result<()> {
    let section = PAGE.split(&format!("\n## {title}\n")).nth(1);
    let section = section.unwrap_or_default();
    let program = block(section, "With Baryon:\n\n```python\n");
    let directory = package(name, &[("main.byn", program)])?;
    let files = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/astropy_programs"
    );
    for file in ["gaia.csv", "mine.csv", "image.fits"] {
        std::fs::copy(format!("{files}/{file}"), directory.join(file))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .current_dir(&directory)
        .output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        block(section, "Both print:\n\n```text\n")
    );
    assert!(ran.status.success());
    Ok(())
}

/// Targets, the Sun and the Moon through a night.
#[test]
fn the_observing_plan_prints_what_astropy_does() -> io::Result<()> {
    runs("An observing plan", "astropy-program-plan")
}

/// Stars moved in time, precessed and seen from the Galaxy's centre.
#[test]
fn the_proper_motions_print_what_astropy_does() -> io::Result<()> {
    runs("Proper motions", "astropy-program-motions")
}

/// Sources matched to a catalog moved to their night.
#[test]
fn the_catalog_match_prints_what_astropy_does() -> io::Result<()> {
    runs("A catalog match", "astropy-program-match")
}

/// Barycentric times, folded, and a radial velocity's correction.
#[test]
fn the_light_curve_prints_what_astropy_does() -> io::Result<()> {
    runs("A light curve", "astropy-program-light-curve")
}

/// Cutouts written to files, with their places on the sky.
#[test]
fn the_cutouts_print_what_astropy_does() -> io::Result<()> {
    runs("Cutouts from an image", "astropy-program-cutouts")
}
