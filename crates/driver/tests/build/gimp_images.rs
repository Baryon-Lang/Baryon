//! The image library against GIMP 3.2.2 (roadmap 4.8.26): a built program compares what it gives
//! with what GIMP gave for the same pictures, by the pass marks of
//! `docs/design/image-editing-roadmap.md`.
//!
//! GIMP's results, and the scripts that recorded them, are in `tests/fixtures/gimp`; its
//! `README.md` says where the two differ and why. A program cannot import the library's internal
//! files, so the test puts copies of those it needs beside the program.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// Every case is within its mark.
#[test]
fn results_are_within_the_marks_of_gimp() -> io::Result<()> {
    let directory = package(
        "gimp-images",
        &[
            ("main.byn", include_str!("../fixtures/gimp/marks.byn")),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
        ],
    )?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp");
    for entry in fs::read_dir(fixtures)? {
        let path = entry?.path();
        if let (Some(name), Some("npy" | "png")) = (
            path.file_name(),
            path.extension().and_then(|extension| extension.to_str()),
        ) {
            fs::copy(&path, directory.join(name))?;
        }
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    let expected = "\
linear light: within 1e-05
Lab: within 0.01
LCh: within 0.01
HSV: within 1e-05
HSL: within 1e-05
CMYK: within 1e-05
rgb8.png: RGB, equal
rgba8.png: RGBA, equal
grey8.png: L, equal
indexed.png: RGB, equal
rgb16.png: RGB;16, equal
rgba16.png: RGBA;16, equal
grey16.png: LA;16, equal
";
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}
