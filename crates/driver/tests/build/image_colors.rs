//! The image library's colour conversions (roadmap 4.8.2.1), built and run. A program cannot import
//! their file, so the test puts a copy of it in its own package, beside the program.
//!
//! The reference values are in `tests/fixtures/image_colors`; its `README.md` says how they were
//! made.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;

/// Every conversion gives the reference value to 1e-14, or 1e-13 for Lab and the difference worked
/// out from it, and its inverse gives back the colour it started from, colours outside the sRGB
/// range included.
#[test]
fn conversions_match_the_standards_and_come_back() -> io::Result<()> {
    let directory = package(
        "image-colors",
        &[
            (
                "main.byn",
                include_str!("../fixtures/image_colors/check.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
        ],
    )?;
    fs::write(
        directory.join("colors.txt"),
        include_str!("../fixtures/image_colors/colors.txt"),
    )?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "linear: 110\nencoded: 110\nxyz: 110\nrgb: 110\nd50: 110\nd65: 110\nlab65: 110\n\
         lab50: 110\nlch: 110\nhsv: 90\nhsl: 90\ncmyk: 90\ndifference: 87\n"
    );
    Ok(())
}
