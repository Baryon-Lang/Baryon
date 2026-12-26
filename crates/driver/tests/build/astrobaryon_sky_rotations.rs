//! `AstroBaryon`'s rotations on the sky, `SIP` and `InverseSIP`, `is_separable`,
//! `separability_matrix` and `projcodes` (roadmap 4.2.7.13), against what `AstroPy` 8.0.3 prints
//! for the same program, recorded in `tests/fixtures/astrobaryon_sky_rotations/` by its
//! `record.py`, and what a wrong use is told.

use super::time_columns::run;
use super::{baryon_build, package, program_command, stderr};
use std::io;

/// Directions, points of space and pixels turned and bent, there and back, give `AstroPy`'s values
/// to eleven decimals and print its text, and the separability of twelve models is its own. The
/// program runs under Valgrind on Linux.
#[test]
fn rotations_and_sip_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_sky_rotations/rotations.byn");
    let (shown, _) = run("astrobaryon-sky-rotations", program, &[], &[])?;
    assert_eq!(
        shown,
        include_str!("../fixtures/astrobaryon_sky_rotations/rotations.txt")
    );
    Ok(())
}

/// An axis that is none, another number of angles than of axes, a coefficient that the order does
/// not have and a missing inverse are found when the program runs, with `AstroPy`'s messages.
#[test]
fn wrong_rotations_and_coefficients_stop_the_program() -> io::Result<()> {
    let cases = [
        (
            "EulerAngleRotation(1.0, 2.0, 3.0, \"xy\")",
            "Expected axes_order to be a character sequence of length 3, got xy",
        ),
        (
            "EulerAngleRotation(1.0, 2.0, 3.0, \"xyw\")",
            "Unrecognized axis label {'w'}; should be one of ['x', 'y', 'z']",
        ),
        (
            "SphericalRotationSequence([1.0, 2.0], \"x\")",
            "The number of angles 2 should match the number of axes 1.",
        ),
        (
            "SIP([1.0, 2.0], 2, 2, {\"A_3_0\": 1.0})",
            "_SIP1D.__init__() got an unrecognized parameter 'A_3_0'",
        ),
        (
            "SIP([1.0, 2.0], 2, 2, {\"A_1_0\": 1.0})",
            "_SIP1D.__init__() got an unrecognized parameter 'A_1_0'",
        ),
        (
            "InverseSIP(2, 2, {\"AP_3_0\": 1.0})",
            "Polynomial2D.__init__() got an unrecognized parameter 'c3_0'",
        ),
        (
            "SIP([1.0], 2, 2)",
            "crpix is two numbers, a column and a row",
        ),
        (
            "SIP([1.0, 2.0], 2, 2, ap_order=2).inverse",
            "RuntimeError: SIP inverse coefficients are not available.",
        ),
        (
            "InverseSIP(2, 2).inverse",
            "RuntimeError: No analytical or user-supplied inverse transform has been implemented",
        ),
    ];
    for (k, (call, message)) in cases.iter().enumerate() {
        let program = format!(
            "from astrobaryon.modeling.models import (\n    SIP, EulerAngleRotation, InverseSIP, \
             SphericalRotationSequence,\n)\n\n\ndef main() -> Raises[None, RuntimeError]:\n    \
             t = {call}\n"
        );
        let directory = package(
            &format!("astrobaryon-sky-rotations-stopped-{k}"),
            &[("main.byn", &program)],
        )?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{call}: {}", stderr(&output));
        let ran = program_command(&executable).output()?;
        assert!(!ran.status.success(), "{call} went on");
        let report = stderr(&ran);
        assert!(report.contains(message), "{call}: {report}");
    }
    Ok(())
}
