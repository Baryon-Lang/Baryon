//! The five programs of `docs/reference/astropy-data-programs.md`, written as `AstroPy`'s users
//! write them: each Baryon version builds, runs without a warning and prints the text the page
//! gives, which `AstroPy` 8.0.3 printed. `tests/fixtures/astropy_data_programs/run_astropy.py`
//! runs the page's `AstroPy` programs again and compares.

use super::time_columns::fixture;
use super::{baryon_build, package, program_command, stderr};
use std::{fs, io};

/// The page.
const PAGE: &str = include_str!("../../../../docs/reference/astropy-data-programs.md");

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
    let files = fixture("astropy_data_programs");
    fs::create_dir_all(directory.join("raw"))?;
    for number in 0..4 {
        let image = format!("raw/img{number:02}.fits");
        fs::copy(files.join(&image), directory.join(&image))?;
    }
    for file in ["spec.fits", "lc.fits"] {
        fs::copy(files.join(file), directory.join(file))?;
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

/// Exposures combined without their cosmic rays.
#[test]
fn the_stack_prints_what_astropy_does() -> io::Result<()> {
    runs("Stacking images", "astropy-program-stack")
}

/// The headers of a folder of files edited.
#[test]
fn the_headers_print_what_astropy_does() -> io::Result<()> {
    runs("Editing headers in a folder", "astropy-program-headers")
}

/// A compound model fitted to a spectrum.
#[test]
fn the_spectral_line_prints_what_astropy_does() -> io::Result<()> {
    runs("Fitting a spectral line", "astropy-program-line")
}

/// A cutout with its world coordinates written and read back.
#[test]
fn the_cutout_prints_what_astropy_does() -> io::Result<()> {
    runs("A cutout saved to a file", "astropy-program-cutout")
}

/// A period found, folded on and saved.
#[test]
fn the_periodogram_prints_what_astropy_does() -> io::Result<()> {
    runs("A periodogram", "astropy-program-periodogram")
}
