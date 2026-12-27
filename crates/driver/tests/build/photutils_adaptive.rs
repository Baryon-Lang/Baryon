//! The fit behind the source catalog's adaptive moments (roadmap 4.7.80), against what Photutils
//! 3.2.0 recorded in `tests/fixtures/adaptive_moments/`.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Seventy fits agree with Photutils: neighbours left in, masked or mirrored, sources at the edge,
/// merged, faint and lost, and fits stopped by each limit. The shapes, fluxes and masked fractions
/// are the same to the last bit, the errors within 1e-10 of themselves.
///
/// No public name reaches the fit yet, so the package carries copies of the library's files, beside
/// a stand-in for the catalog's file that holds only the images.
#[test]
fn adaptive_moments_match_photutils() -> io::Result<()> {
    let directory = package(
        "photutils-adaptive-moments",
        &[
            (
                "main.byn",
                include_str!("../fixtures/adaptive_moments/fits.byn"),
            ),
            (
                "photutils_adapterr.byn",
                include_str!("../../library/photutils_adapterr.byn"),
            ),
            (
                "photutils_adaptive.byn",
                include_str!("../../library/photutils_adaptive.byn"),
            ),
            (
                "photutils_apsegment.byn",
                include_str!("../../library/photutils_apsegment.byn"),
            ),
            (
                "photutils_catmeasure.byn",
                include_str!("../fixtures/adaptive_moments/photutils_catmeasure.byn"),
            ),
            (
                "photutils_catpass.byn",
                include_str!("../../library/photutils_catpass.byn"),
            ),
            (
                "image.txt",
                include_str!("../fixtures/adaptive_moments/image.txt"),
            ),
            (
                "fits.txt",
                include_str!("../fixtures/adaptive_moments/fits.txt"),
            ),
        ],
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(directory.join("package"))
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "70 of 70\n[18, 26, 11, 7, 3, 0, 5, 0]\n5 7 True True\n"
    );
    Ok(())
}
