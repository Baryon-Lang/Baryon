//! Photutils-Baryon's peak and star finding, `photutils.detection` (roadmap 4.7.8), against
//! the results Photutils 3.1.1 recorded in `tests/fixtures/detection/`. The peaks are pixels
//! of the image, found by comparisons alone, so every value is Photutils' to the last bit on
//! every platform; only the order of equal peaks under `n_peaks` may differ, since Photutils
//! takes `NumPy`'s default sort.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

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
