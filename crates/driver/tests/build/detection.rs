//! Photutils-Baryon's peak and star finding, `photutils.detection` (roadmap 4.7.8), against the
//! results Photutils 3.1.1 recorded in `tests/fixtures/detection/`. The peaks are pixels of the
//! image, found by comparisons alone, so every peak is Photutils' to the last bit on every
//! platform; only the order of equal peaks under `n_peaks` may differ, since Photutils takes
//! `NumPy`'s default sort. The star finders' measures go through `exp`, `log10`, `atan2` and the
//! rest, which Baryon rounds correctly, so they are Photutils' to the last bit too.

use super::examples::prints;
use super::library_warnings::prints_and_warns;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to the value or absolute below 1, a star finder's measure may stray from
/// Photutils': 0, every bit, on every platform, since Baryon's maths functions are correctly
/// rounded (roadmap 3.31.3).
const TOLERANCE: &str = "0";

/// `find_peaks` gives Photutils' tables in 200 cases: stars on a noisy sky, some rounded or
/// saturated into plateaus, with NaN pixels, masks, footprints, borders, threshold images,
/// `n_peaks`, every kind of `min_separation`, and the arguments Photutils refuses.
#[test]
fn find_peaks_matches_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/detection/peaks.byn");
    let directory = package("photutils-peaks", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/detection");
    fs::copy(fixtures.join("peaks.txt"), directory.join("peaks.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// `find_peaks` with a `centroid_func` gives Photutils' peaks and centroids in 60 cases: the bits
/// of `centroid_com`, and the three fitted centroids within 1e-12 on Linux and 1e-9, the bound
/// of the Gaussian centroids' own test, elsewhere. It takes a centroid of the program's own and
/// refuses an error image of another shape with Photutils' message.
#[test]
fn centroided_peaks_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/detection/centroids.byn");
    let directory = package("photutils-peak-centroids", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/detection");
    fs::copy(
        fixtures.join("centroids.txt"),
        directory.join("centroids.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), "0")?;
    let fitted = if cfg!(target_os = "linux") {
        "1e-12"
    } else {
        "1e-9"
    };
    fs::write(directory.join("fitted.txt"), fitted)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "error and data must have the same shape\n   \
         id  x_peak  y_peak  peak_value  x_centroid  y_centroid\n\
         0   1      20       1         7.0         NaN         NaN\n\
         1   2       5       8         9.0         5.0         8.0\n\
         done\n"
    );
    Ok(())
}

/// The page's program with a centroid beside each peak prints what the page shows, which is what
/// Photutils prints for the same image.
#[test]
fn the_reference_s_centroided_peaks_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-detection.md");
    let section = page
        .split("### A centroid beside each peak\n")
        .nth(1)
        .unwrap_or_default();
    let block = |kind: &str| -> &str {
        let rest = section.split(kind).nth(1).unwrap_or_default();
        &rest[..rest.find("```").unwrap_or_default()]
    };
    prints(
        "photutils-peak-centroids-page",
        block("```python\n"),
        block("```text\n"),
    )
}

/// `find_peaks` with a `wcs` gives Photutils' peaks, positions and centroids in every form of the
/// call, in four systems, and refuses one without celestial axes.
#[test]
fn peaks_with_positions_match_photutils() -> io::Result<()> {
    prints_and_warns(
        "photutils-peak-positions",
        include_str!("../fixtures/detection/sky.byn"),
        include_str!("../fixtures/detection/sky.txt"),
        "NoDetectionsWarning: No local peaks were found.\n",
    )
}

/// The page's program with a position beside each peak prints what the page shows, which is what
/// Photutils prints for the same image.
#[test]
fn the_reference_s_peak_positions_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-detection.md");
    let section = page
        .split("### A position beside each peak\n")
        .nth(1)
        .unwrap_or_default();
    let block = |kind: &str| -> &str {
        let rest = section.split(kind).nth(1).unwrap_or_default();
        &rest[..rest.find("```").unwrap_or_default()]
    };
    prints(
        "photutils-peak-positions-page",
        block("```python\n"),
        block("```text\n"),
    )
}

/// The `photutils.detection` page's example, read from the page itself, prints the table the
/// page shows: the four stars of Photutils' example image.
#[test]
fn the_reference_s_find_peaks_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-detection.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let printed = page.split("```text\n").nth(1).unwrap_or_default();
    let printed = &printed[..printed.find("```").unwrap_or_default()];
    prints("photutils-find-peaks-page", program, printed)?;
    Ok(())
}

/// `DAOStarFinder` and `IRAFStarFinder` give Photutils' tables in 200 cases: stars of random
/// widths and shapes on a noisy sky, random kernels, thresholds and threshold images, borders,
/// separations, filters, given positions and masks, and the arguments Photutils refuses.
#[test]
fn star_finders_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/detection/finders.byn");
    let directory = package("photutils-finders", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/detection");
    fs::copy(fixtures.join("finders.txt"), directory.join("finders.txt"))?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// `StarFinder` finds what Photutils 3.1.1 finds on 100 recorded images, to the bit: its rows, its
/// empty results and its errors.
#[test]
fn star_finder_matches_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/detection/starfinder.byn");
    let directory = package("photutils-starfinder", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/detection");
    fs::copy(
        fixtures.join("starfinder.txt"),
        directory.join("starfinder.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// The page's star finder example, its second program, prints what the page says it prints.
#[test]
fn the_reference_s_star_finder_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-detection.md");
    let block = page.split("```python\n").nth(2).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let printed = page.split("```text\n").nth(2).unwrap_or_default();
    let printed = &printed[..printed.find("```").unwrap_or_default()];
    prints("photutils-star-finder-page", program, printed)?;
    Ok(())
}

/// The page's `StarFinder` example, its third program, prints what the page says it prints.
#[test]
fn the_reference_s_star_finder_kernel_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-detection.md");
    let block = page.split("```python\n").nth(3).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let printed = page.split("```text\n").nth(3).unwrap_or_default();
    let printed = &printed[..printed.find("```").unwrap_or_default()];
    prints("photutils-star-finder-kernel-page", program, printed)?;
    Ok(())
}
