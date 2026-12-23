//! `images.stacking` (roadmap 4.9.10.2), built and run: stacks of small frames against `AstroPy`'s
//! sigma clipping and `ccdproc`'s means and medians, the errors, and the reference page's program.
//! The programs and `record.py` are in `tests/fixtures/image_stacking`.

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

/// Every pixel of 60 stacks has the bits of `AstroPy`'s clipping and `ccdproc`'s mean or median.
#[test]
fn stacks_are_astropys_and_ccdprocs() -> io::Result<()> {
    let found = printed(
        "image-stacking-stacks",
        include_str!("../fixtures/image_stacking/stacks.byn"),
    )?;
    let expected = include_str!("../fixtures/image_stacking/stacks.txt");
    for (line, wanted) in found.lines().zip(expected.lines()) {
        assert_eq!(line, wanted);
    }
    assert_eq!(found.lines().count(), expected.lines().count());
    Ok(())
}

/// Each misuse raises its error; frames of no rows stack to one of no rows; a frame of weight 0
/// is not counted.
#[test]
fn misuse_of_stack_raises_its_errors() -> io::Result<()> {
    let found = printed(
        "image-stacking-misuse",
        include_str!("../fixtures/image_stacking/misuse.byn"),
    )?;
    assert_eq!(found, MISUSE);
    Ok(())
}

/// What `misuse.byn` prints.
const MISUSE: &str = "\
no frames: there are no frames to stack
two shapes: frame 1 is 3 by 2 pixels, and frame 0 is 2 by 3
weights of the median: weights are for the mean, and the median has none
one weight: weights must have one number for each of the 2 frames
a weight below 0: weights must be >= 0, and one of them > 0
no weight: weights must be >= 0, and one of them > 0
a weight that is no number: weights must be finite
three scales: scales must have one number for each of the 2 frames
an infinite offset: offsets must be finite
(0, 3) (0, 3)
nan 0 6.0 1
";

/// Each program of the reference page prints what the page says.
#[test]
fn the_stacking_page_s_programs_print_what_it_says() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/images-stacking.md");
    let mut programs = 0;
    for part in page.split("```python\n").skip(1) {
        let (program, rest) = part.split_once("```").unwrap_or((part, ""));
        let expected = rest
            .split_once("```text\n")
            .and_then(|(_, after)| after.split_once("```"))
            .map_or("", |(text, _)| text);
        programs += 1;
        let name = format!("image-stacking-page-{programs}");
        assert_eq!(printed(&name, program)?, expected);
    }
    assert_eq!(programs, 1);
    Ok(())
}
