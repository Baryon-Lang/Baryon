//! `drizzle` of `images.stacking` (roadmap 4.9.12), built and run: small frames against `STScI`'s
//! `drizzle` package, what must hold for any frames, the errors, and the reference page's programs.
//! The program and what recorded its numbers are in `tests/fixtures/image_stacking`.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// What `drizzle.byn` prints.
const DRIZZLED: &str = "\
(32, 40): as STScI
(32, 40): as STScI
(8, 10): as STScI
(24, 30): as STScI
files: True
f32: True
every pixel falls whole: 320.000000000 of 320
a flat frame stays flat: True
a frame elsewhere: 0.0 True
no frames: there are no frames to stack
no transform: each frame needs a transform: 0 for 1 frames
scale: scale must be from 0.1 to 10
pixfrac: pixfrac must be > 0 and at most 1
shape: height and width must be > 0
color: color must be \"R\", \"G\" or \"B\"
mosaic: mosaic must be four letters, such as \"RGGB\"
no such color: mosaic must be four letters, such as \"RGGB\"
";

/// Builds the package `name` of one file, `main.byn` holding `text`, runs it beside `drizzle.npy`
/// and gives what it prints.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn printed(name: &str, text: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", text)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/image_stacking");
    fs::copy(fixtures.join("drizzle.npy"), directory.join("drizzle.npy"))?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The pictures and weights are those of `STScI`'s package, no light is lost, and each misuse
/// raises its error.
#[test]
fn drizzled_frames_are_those_of_stsci() -> io::Result<()> {
    let found = printed(
        "image-drizzle",
        include_str!("../fixtures/image_stacking/drizzle.byn"),
    )?;
    assert_eq!(found, DRIZZLED);
    Ok(())
}

/// Each program of the reference page prints what the page says.
#[test]
fn the_drizzle_page_s_programs_print_what_it_says() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/images-drizzle.md");
    let mut programs = 0;
    for part in page.split("```python\n").skip(1) {
        let (program, rest) = part.split_once("```").unwrap_or((part, ""));
        let shown = rest
            .split_once("```text\n")
            .and_then(|(_, after)| after.split_once("```"))
            .map_or("", |(shown, _)| shown);
        let found = printed(&format!("image-drizzle-page-{programs}"), program)?;
        assert_eq!(found, shown, "program {programs}");
        programs += 1;
    }
    assert_eq!(programs, 3);
    Ok(())
}
