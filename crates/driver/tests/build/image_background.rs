//! `fit_background`, `Midtones` and `auto_midtones` of `images.stacking` (roadmap 4.9.31 to
//! 4.9.33), built and run: surfaces against `AstroPy`'s fitting with outlier removal and `SciPy`'s
//! `RBFInterpolator`, stretches against `NumPy`, the errors and tiny frames, and the reference
//! page's programs. The program and what recorded its output are in
//! `tests/fixtures/image_background`.

use super::{baryon_build, package, program_command, stderr};
use std::io;

/// Builds the package `name` of one file, `main.byn` holding `text`, runs it and gives what it
/// prints.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn printed(name: &str, text: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The surfaces, the samples thrown out and the stretches are those of `AstroPy`, `SciPy` and
/// `NumPy`. Numbers may differ by one part in 10^8, since a fit adds in another order there.
#[test]
fn surfaces_and_stretches_are_the_references() -> io::Result<()> {
    let found = printed(
        "image-background-surfaces",
        include_str!("../fixtures/image_background/main.byn"),
    )?;
    let expected = include_str!("../fixtures/image_background/expected.txt");
    assert_eq!(found.lines().count(), expected.lines().count());
    for (line, wanted) in found.lines().zip(expected.lines()) {
        assert_eq!(line.split(' ').count(), wanted.split(' ').count(), "{line}");
        for (word, other) in line.split(' ').zip(wanted.split(' ')) {
            let close = match (word.parse::<f64>(), other.parse::<f64>()) {
                (Ok(one), Ok(two)) => (one - two).abs() <= 1e-8 * two.abs().max(1.0),
                _ => word == other,
            };
            assert!(close, "{line}\n{wanted}");
        }
    }
    Ok(())
}

/// Each misuse raises its error, and frames of a few pixels or one value have a surface.
#[test]
fn misuse_raises_its_errors_and_tiny_frames_work() -> io::Result<()> {
    let found = printed(
        "image-background-edges",
        include_str!("../fixtures/image_background/edges.byn"),
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/image_background/edges.txt")
    );
    Ok(())
}

/// Each program of the reference page prints what the page says.
#[test]
fn the_background_page_s_programs_print_what_it_says() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/image-background.md");
    let mut programs = 0;
    for part in page.split("```python\n").skip(1) {
        let (program, rest) = part.split_once("```").unwrap_or((part, ""));
        let expected = rest
            .split_once("```text\n")
            .and_then(|(_, after)| after.split_once("```"))
            .map_or("", |(text, _)| text);
        programs += 1;
        let name = format!("image-background-page-{programs}");
        assert_eq!(printed(&name, program)?, expected);
    }
    assert_eq!(programs, 5);
    Ok(())
}
