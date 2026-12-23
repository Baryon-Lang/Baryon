//! `images.stacking` (roadmap 4.9.10.2 to 4.9.10.6), built and run: stacks of small frames against
//! `AstroPy`'s sigma clipping and `ccdproc`'s means and medians, the other rules for what to throw
//! out, frames read from files a few rows at a time, the errors, and the reference page's programs.
//! The programs and what recorded them are in `tests/fixtures/image_stacking`.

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
a clip that grows: a stack takes no grow: the frames before and after are not near
(0, 3) (0, 3)
nan 0 6.0 1
";

/// Files of every kind of number and of every codec read as `AstroPy` and `NumPy` read them, a
/// stack of files has the bits of the stack of their arrays however little memory it may take,
/// and a file that is no frame raises its error.
#[test]
fn files_stack_as_their_arrays_do() -> io::Result<()> {
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/image_stacking/files"
    );
    let program = include_str!("../fixtures/image_stacking/files.byn").replace("FOLDER", folder);
    let found = printed("image-stacking-files", &program)?;
    let values = include_str!("../fixtures/image_stacking/files.txt");
    assert_eq!(found, format!("{values}{FILES}"));
    Ok(())
}

/// What `files.byn` prints after the values.
const FILES: &str = "\
1 True True True
2200 True True True
1048576 True True True
columns.npy: an array stored by columns cannot be read in rows
one_axis.npy: a frame has 2 axes, and this array has not
complex.npy: a frame holds whole numbers or floats, and this file <c16
cube.fits: a frame has 2 axes, and this image has 3
hcompress.fits: HCOMPRESS_1 tiles are not read yet (roadmap 4.2.5.4)
cut_f64.fits: the file is cut short inside its pixels
cut_big_f8.npy: the file is cut short inside its pixels
damaged_rice.fits: a RICE_1 tile has unused bytes at its end
none.fits: No such file or directory
../files.txt: the file is cut short inside a header
memory must be > 0
";

/// Winsorized, linear-fit and drift clipping keep as many values as the same methods in
/// `NumPy`, with their mean; then the worked example of the first one's source and the edge cases.
#[test]
fn the_other_rules_keep_what_their_sources_say() -> io::Result<()> {
    let found = printed(
        "image-stacking-rules",
        include_str!("../fixtures/image_stacking/rules.byn"),
    )?;
    let expected = include_str!("../fixtures/image_stacking/rules.txt");
    let mut lines = found.lines();
    let number = |text: Option<&str>| text.and_then(|text| text.parse().ok()).unwrap_or(f64::NAN);
    for (at, wanted) in expected.lines().enumerate() {
        let line = lines.next().unwrap_or_default();
        if wanted == "tie" {
            continue;
        }
        let mut ours = line.split(' ');
        let mut theirs = wanted.split(' ');
        assert_eq!(ours.next(), theirs.next(), "line {at}");
        let (ours, theirs) = (number(ours.next()), number(theirs.next()));
        let same = (ours - theirs).abs() < 1e-9 || (ours.is_nan() && theirs.is_nan());
        assert!(same, "line {at}: {ours} and {theirs}");
    }
    let rest: Vec<&str> = lines.collect();
    assert_eq!(rest.join("\n") + "\n", RULES);
    Ok(())
}

/// What `rules.byn` prints after its stacks.
const RULES: &str = "\
the worked example of the Brief: 9.9 is 3.95 spreads of 1.15 above 5.36
6 5.1
7 5.785714285714286
one side
6 5.1
6 6.05
8 5.0
9 2.2222222222222223
9 7.777777777777778
more than half of one number
10 7.0
10 7.0
12 7.0
5 7.0
5 7.0
5 7.0
ValueError(message='sigma must be > 0')
ValueError(message='sigma must be > 0')
ValueError(message='sigma must be > 0')
ValueError(message='sigma must be > 0')
ValueError(message='sigma_lower must be > 0')
ValueError(message='sigma_lower must be > 0')
ValueError(message='sigma_upper must be > 0')
ValueError(message='sigma_upper must be > 0')
ValueError(message='sigma_upper must be > 0')
a sky that goes up and down from frame to frame
9 5.022222222222222
";

/// `match_levels` finds the scales, offsets, weights and noise that the same methods in `NumPy`
/// find, from arrays and from files, and each misuse raises its error.
#[test]
fn levels_are_those_of_the_published_methods() -> io::Result<()> {
    let found = printed(
        "image-stacking-levels",
        include_str!("../fixtures/image_stacking/levels.byn"),
    )?;
    let expected = include_str!("../fixtures/image_stacking/levels.txt");
    let mut lines = found.lines();
    for (at, wanted) in expected.lines().enumerate() {
        let line = lines.next().unwrap_or_default();
        assert_eq!(line.split(' ').count(), 4, "line {at}: {line}");
        for (ours, theirs) in line.split(' ').zip(wanted.split(' ')) {
            let ours: f64 = ours.parse().unwrap_or(f64::NAN);
            let theirs: f64 = theirs.parse().unwrap_or(f64::NAN);
            let near = (ours - theirs).abs() <= 1e-11 * theirs.abs().max(1.0);
            assert!(near, "line {at}: {ours} and {theirs}");
        }
    }
    let rest: Vec<&str> = lines.collect();
    assert_eq!(rest.join("\n") + "\n", LEVELS);
    Ok(())
}

/// What `levels.byn` prints after its numbers.
const LEVELS: &str = "\
files: True
f32: True
sky 99.9
no frames: there are no frames to match
a reference that is none: reference must be the number of a frame, 0 to 4
no radius: radius must be finite and >= 1
no star: stars must be n by 2, with a star or more
three numbers a star: stars must be n by 2, with a star or more
a star nowhere: stars must be finite
a star at the edge: no star can be measured in frame 0, the reference
two shapes: frame 1 is 30 by 31 pixels, and frame 0 is 30 by 30
no noise: the noise of frame 0 cannot be measured: it has none, or no 24 by 8 pixels all finite
too small: the noise of frame 0 cannot be measured: it has none, or no 24 by 8 pixels all finite
nothing there: frame 1 has no pixel where frame 0 has one
files of two shapes: frame 1 is 3 by 4 pixels, and frame 0 is 70 by 90
";

/// Each program of the reference page prints what the page says.
#[test]
fn the_stacking_page_s_programs_print_what_it_says() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/image-stacking.md");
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
    assert_eq!(programs, 4);
    Ok(())
}
