//! `AstroBaryon`'s image stretches, intervals and normalizations, `astrobaryon.visualization`
//! (roadmap 4.2.10.1), against the results `AstroPy` 8.0.3 recorded in
//! `tests/fixtures/visualization/`, and `AstroPy`'s errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The bounds `stretches.byn` reads, both relative: every value to the last bit on Linux, where
/// the C library's logarithms and powers are glibc's, as `NumPy`'s were when recording, and
/// within 1e-14 elsewhere; zscale's limits within 1e-14 everywhere, as `NumPy` fits their line
/// through LAPACK and `AstroBaryon` by centred sums.
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0 1e-14"
    } else {
        "1e-14 1e-14"
    }
}

/// Every stretch and its inverse, chains of stretches, every interval, zscale with every
/// parameter, `ImageNormalize` and `simple_norm` give `AstroPy`'s values in 760 recorded cases,
/// within [`tolerance`], NaN where `AstroPy` gives NaN.
#[test]
fn stretches_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/visualization/stretches.byn");
    let directory = package("astrobaryon-stretches", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/visualization");
    fs::copy(
        fixtures.join("stretches.txt"),
        directory.join("stretches.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A stretch parameter out of range, an image with no finite value, a percentile outside 0 to
/// 100, limits the wrong way round, an unknown stretch name and an inverse before any limits
/// raise `AstroPy`'s `ValueError` messages, or `NumPy`'s where `AstroPy` lets them through.
#[test]
fn bad_stretches_and_intervals_raise_their_errors() -> io::Result<()> {
    prints(
        "astrobaryon-stretch-errors",
        include_str!("../fixtures/visualization/errors.byn"),
        "a must be > 0\n\
         a must be > 0, but cannot be set to 1\n\
         a must be > 0, but cannot be set to 1\n\
         a must be > 0\n\
         a must be > 0\n\
         a must be > 0\n\
         a must be > 0\n\
         zero-size array to reduction operation minimum which has no identity\n\
         zero-size array to reduction operation minimum which has no identity\n\
         zero-size array to reduction operation minimum which has no identity\n\
         zero-size array to reduction operation maximum which has no identity\n\
         index -1 is out of bounds for axis 0 with size 0\n\
         Percentiles must be in the range [0, 100]\n\
         index 0 is out of bounds for axis 0 with size 0\n\
         vmin must be less than or equal to vmax\n\
         Unknown stretch: cube.\n\
         vmin and vmax are not set: give data or call the norm first\n",
    )
}

/// The reference page's example runs in its own directory, prints the output the page shows
/// and draws its image.
#[test]
fn the_visualization_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-visualization.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    let directory = package("astrobaryon-visualization-page", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), shown);
    assert!(fs::read_to_string(directory.join("star.svg"))?.contains("<image"));
    Ok(())
}

/// The inverse of a stretch that sends every value to one.
const FLAT: &str = "\
from astrobaryon.visualization import LinearStretch


def main() -> None:
    undone = LinearStretch(0.0, 0.5).inverse
    print(undone(Array([0.0, 1.0])))
";

/// Nothing undoes a linear stretch of slope 0, so asking for its inverse stops the program with
/// Python's message, where it gave NaN (roadmap 1.9.2002, issue #1859).
#[test]
fn a_flat_stretch_has_no_inverse() -> io::Result<()> {
    let directory = package("astrobaryon-flat-stretch", &[("main.byn", FLAT)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert_eq!(ran.status.code(), Some(101));
    assert!(
        stderr(&ran).contains("float division by zero"),
        "{}",
        stderr(&ran)
    );
    Ok(())
}
