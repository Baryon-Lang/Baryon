//! Photutils-Baryon's `photutils.datasets` (roadmap 4.7.2), built and run: the noiseless example
//! images against the values Photutils 3.1.1 recorded in `tests/fixtures/photutils/`, the noise
//! generators against their distributions, and Photutils' errors for bad input.
//!
//! `tests/fixtures/photutils/record.py` writes the recorded files. The last test checks the
//! transition guide's coverage list, `docs/reference/photutils-coverage.md`, against the 197
//! public names it recorded.

use super::{baryon_build, package, stderr};
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The directory of the recorded files.
fn fixtures() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/photutils")
}

/// Builds `program` as the package `name`, copies the recorded files `recorded` beside it, runs
/// it there and returns what it printed.
///
/// # Errors
///
/// When writing the package, copying a file, or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the program does not build or does not exit with status 0.
fn printed(name: &str, program: &str, recorded: &[&str]) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    for file in recorded {
        fs::copy(fixtures().join(file), directory.join(file))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The noiseless 4- and 100-Gaussian images agree with Photutils' row sums, column sums and
/// sampled pixels to 1e-14.
#[test]
fn gaussian_images_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/gaussians.byn");
    assert_eq!(
        printed("photutils-gaussians", program, &["gaussians.txt"])?,
        "done\n"
    );
    Ok(())
}

/// The noise generators repeat for a seed, draw from the distribution asked for, and raise
/// Photutils' messages.
#[test]
fn noise_has_its_distribution_and_photutils_errors() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/noise.byn");
    let output = printed("photutils-noise", program, &[])?;
    let failed: Vec<&str> = output
        .lines()
        .filter(|line| line.ends_with(": NO"))
        .collect();
    assert!(failed.is_empty(), "{output}");
    let messages: Vec<&str> = output
        .lines()
        .filter(|line| !line.ends_with(": yes"))
        .collect();
    assert_eq!(
        messages,
        [
            "'mean' must be input",
            "'stddev' must be input for Gaussian noise",
            "Invalid distribution: uniform. Use either 'gaussian' or 'poisson'.",
            "data must not contain any negative values",
        ]
    );
    assert_eq!(output.lines().count(), 33);
    Ok(())
}

/// The synthetic star field example prints its model's size, peak and flux, which are
/// Photutils', and the noise its seeds give.
#[test]
fn synthetic_star_field_builds_and_runs() -> io::Result<()> {
    let program = include_str!("../../../../docs/examples/synthetic_star_field.byn");
    assert_eq!(
        printed("example-synthetic-star-field", program, &[])?,
        "model: 300 by 500, peak 111.399\n\
         total flux above the background: 76315.909\n\
         with photon noise: mean 5.5103, model mean 5.5088\n\
         noise per pixel: 3.804\n"
    );
    Ok(())
}

/// The transition guide's coverage list names each of Photutils 3.1.1's 197 public names once,
/// under its subpackage, with a status the guide defines.
#[test]
fn every_photutils_name_is_in_the_coverage_list() -> io::Result<()> {
    let recorded = fs::read_to_string(fixtures().join("public_names.txt"))?;
    let expected: BTreeSet<String> = recorded.lines().map(str::to_owned).collect();
    assert_eq!(expected.len(), 197);
    let guide =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference/photutils-coverage.md");
    let text = fs::read_to_string(guide)?;
    let mut listed = BTreeSet::new();
    let mut subpackage = String::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            subpackage = heading.trim_matches('`').replace("photutils.", "");
            if subpackage == "photutils" {
                subpackage = "(top level)".to_owned();
            }
            continue;
        }
        let Some(row) = line.strip_prefix("| `") else {
            continue;
        };
        let (name, rest) = row.split_once("` |").unwrap_or((row, ""));
        let status = rest.split(" | ").next().unwrap_or("").trim();
        assert!(
            ["Mapped", "Not provided", "Not yet built"].contains(&status),
            "`{name}` has status `{status}`"
        );
        let entry = format!("{subpackage} {name}");
        assert!(listed.insert(entry.clone()), "{entry} is listed twice");
    }
    let missing: Vec<&String> = expected.difference(&listed).collect();
    let extra: Vec<&String> = listed.difference(&expected).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "missing {missing:?}, extra {extra:?}"
    );
    Ok(())
}
