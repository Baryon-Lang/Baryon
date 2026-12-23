//! The warnings Photutils-Baryon and `AstroBaryon` give (roadmap 1.7.26), against those Photutils
//! 3.1.1 and `AstroPy` 8.0.3 give for the same calls: every category and every word, in order.
//! `warning_cases.py` says how the programs and their texts are recorded.

use super::examples::prints;
use super::{baryon_build, package, program_command, stderr};
use std::io;

/// As [`prints`], for a program that also gives `warnings`, the category and text of each, a line
/// each, without the place in the library that `baryon` writes before it.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
pub(super) fn prints_and_warns(
    name: &str,
    text: &str,
    expected: &str,
    warnings: &str,
) -> io::Result<()> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    let mut warned = String::new();
    for line in stderr(&ran).lines() {
        let place = line.starts_with("<std>/");
        let told = line.split_once(": ").filter(|_| place);
        warned.push_str(told.map_or(line, |(_, told)| told));
        warned.push('\n');
    }
    assert_eq!(warned, warnings);
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    assert_eq!(ran.status.code(), Some(0));
    Ok(())
}

/// One test for each recorded area: its name, and its program and text in `tests/fixtures`.
macro_rules! areas {
    ($($(#[$documentation:meta])* $name:ident: $path:literal,)*) => {$(
        $(#[$documentation])*
        #[test]
        fn $name() -> io::Result<()> {
            prints(
                stringify!($name),
                include_str!(concat!("../fixtures/", $path, ".byn")),
                include_str!(concat!("../fixtures/", $path, ".txt")),
            )
        }
    )*};
}

areas! {
    /// Thresholds, detection, deblending, label images and two-dimensional backgrounds.
    segmentation_warns_as_photutils: "photutils/warnings_segmentation",
    /// The star finders, and peaks.
    detection_warns_as_photutils: "photutils/warnings_detection",
    /// The centroids, alone and at many sources.
    centroids_warn_as_photutils: "photutils/warnings_centroids",
    /// Curves of growth, radial profiles, isophotes and the matching windows.
    profiles_warn_as_photutils: "photutils/warnings_profiles",
    /// PSF photometry in one pass and many, and the fits of a Gaussian.
    psf_photometry_warns_as_photutils: "photutils/warnings_psf",
    /// Stars cut out for an effective PSF, and its builder.
    epsf_warns_as_photutils: "photutils/warnings_epsf",
    /// Depths, pixel areas, figures, and clipped estimators.
    utilities_warn_as_photutils: "photutils/warnings_utils",
    /// Clipping, blocks, convolution, cosmology, black bodies, time and Earth orientation.
    astrobaryon_warns_as_astropy: "astrobaryon/warnings_astrobaryon",
    /// The cards of FITS headers: made, inserted, checked and written.
    fits_headers_warn_as_astropy: "fits_headers/warnings_fits",
}
