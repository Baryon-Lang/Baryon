//! `images.transforms` (roadmap 4.8.9.2 and 4.8.9.3), built and run: moves of small pictures
//! against a `NumPy` program written from the published formulas, drawn stars and noise, the errors,
//! and the reference page's programs. The programs and `record.py` are in
//! `tests/fixtures/image_transforms`.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;

/// Builds the package `name` of one file, `main.byn` holding `text`, runs it with `moves.txt`
/// and `points.txt` beside it, and gives what it prints.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn printed(name: &str, text: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", text)])?;
    let moves = include_str!("../fixtures/image_transforms/moves.txt");
    fs::write(directory.join("moves.txt"), moves)?;
    let points = include_str!("../fixtures/image_transforms/points.txt");
    fs::write(directory.join("points.txt"), points)?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// 200 moves give `NumPy`'s numbers, pictures with alpha move as `Image.resize` moves them, the
/// ways to add them up agree, a flat field stays flat, and each misuse raises its error.
#[test]
fn moves_follow_the_published_formulas() -> io::Result<()> {
    let found = printed(
        "image-transforms-moves",
        include_str!("../fixtures/image_transforms/moves.byn"),
    )?;
    assert_eq!(found, MOVES);
    Ok(())
}

/// What `moves.byn` prints when every check passes.
const MOVES: &str = "\
200 moves and 5740 numbers as NumPy
as Image.resize: True
moves that differ by the way they are added up: 0
there and back: True
from its matrix: True
shrunk to 1e-20: 7.000000
shrunk to 1e-100: 7.000000
no width: the transform has no inverse: it leaves a line or a point
not finite: every number of a transform must be finite
flattened: the transform has no inverse: it leaves a line or a point
misshapen: the matrix is 3 by 3 or 2 by 3, not 2 by 2
no size: height and width must be > 0
no shape: height and width must be > 0
nothing: cannot resample an empty picture
";

/// The transforms found between 45 pairs of lists of places are `SciPy`'s, and each misuse raises
/// its error.
#[test]
fn transforms_from_points_are_the_best_ones() -> io::Result<()> {
    let found = printed(
        "image-transforms-points",
        include_str!("../fixtures/image_transforms/points.byn"),
    )?;
    assert_eq!(found, POINTS);
    Ok(())
}

/// What `points.byn` prints when every check passes.
const POINTS: &str = "\
45 transforms as SciPy finds them
two lengths: old and new must both be n by 2
too few: this motion needs at least 4 pairs of places, not 3
one place: the old places are all the same
to one place: the new places are all the same
not finite: every place must be finite
on a line: the places do not settle the transform: are they on one line?
on a line: the places do not settle the transform: are they on one line?
swapped: no perspective shows all these places: are two of them swapped?
";

/// Stars are paired across a turn, a scale, a mirror, a part of the frame, missing and false stars
/// and few stars; frames that share no star are refused, and so is each misuse.
#[test]
fn stars_of_two_frames_are_paired_or_refused() -> io::Result<()> {
    let found = printed(
        "image-transforms-match",
        include_str!("../fixtures/image_transforms/match.byn"),
    )?;
    assert_eq!(found, MATCHES);
    Ok(())
}

/// What `match.byn` prints: how many matches of each kind are right, wrong and refused, what a
/// match says, and the errors.
const MATCHES: &str = "\
a turn: 20 right, 0 wrong, 0 refused
turned over and larger: 20 right, 0 wrong, 0 refused
mirrored and smaller: 20 right, 0 wrong, 0 refused
3 in 10 missing, 3 false: 20 right, 0 wrong, 0 refused
half overlap: 20 right, 0 wrong, 0 refused
a quarter overlap: 20 right, 0 wrong, 0 refused
errors of a pixel: 20 right, 0 wrong, 0 refused
3 stars: 13 right, 0 wrong, 7 refused
4 stars: 20 right, 0 wrong, 0 refused
5 stars: 20 right, 0 wrong, 0 refused
8 stars: 20 right, 0 wrong, 0 refused
12 stars: 20 right, 0 wrong, 0 refused
no overlap, 3 stars: 0 right, 0 wrong, 100 refused
no overlap, 5 stars: 0 right, 0 wrong, 100 refused
no overlap, 12 stars: 0 right, 0 wrong, 100 refused
no overlap, 20 stars: 0 right, 0 wrong, 100 refused
no overlap, 60 stars: 0 right, 0 wrong, 20 refused
77 pairs, 77 right, mirrored True
by chance: True
a turn: the frames do not match: no three stars lie as three of the other do
a turn: 80 pairs
a turn: 80 pairs
a turn: 80 pairs
a scale is no rigid motion
two stars: a match needs 3 stars in each frame, not 2 and 4
no stars: a match needs 3 stars in each frame, not 4 and 0
three columns: old and new must both be n by 2
no tolerance: tolerance must be finite and > 0
no end to the tolerance: tolerance must be finite and > 0
the two brightest: brightest must be at least 3
a hole: every place must be finite
on one line: the frames do not match: no three stars lie as three of the other do
one place: the frames do not match: no three stars lie as three of the other do
";

/// Drawn planets and ground are lined up across shifts, noise and holes; unrelated ground is
/// refused, and so is each misuse.
#[test]
fn frames_without_stars_are_lined_up_or_refused() -> io::Result<()> {
    let found = printed(
        "image-transforms-phase",
        include_str!("../fixtures/image_transforms/phase.byn"),
    )?;
    assert_eq!(found, SHIFTS);
    Ok(())
}

/// What `phase.byn` prints: how many shifts of each kind are right, wrong and refused, and the
/// errors.
const SHIFTS: &str = "\
a planet: 8 right, 0 wrong, 0 refused
a noisy planet: 8 right, 0 wrong, 0 refused
ground: 8 right, 0 wrong, 0 refused
noisy ground: 8 right, 0 wrong, 0 refused
unrelated ground: 0 of 20 matched
with holes: True
flat: the frames do not match: chance explains what they have in common
nothing finite: the frames do not match: chance explains what they have in common
too large: the frames do not match: chance explains what they have in common
other shapes: both frames must have the same shape
small: a frame must be at least 16 pixels on each side
no smoothing: smoothing must be from 0.5 to 20 pixels
not a number: smoothing must be from 0.5 to 20 pixels
";

/// What moving does to stars, their sums and noise is what the reference page's tables say.
#[test]
fn stars_and_noise_change_as_the_page_says() -> io::Result<()> {
    let found = printed(
        "image-transforms-stars",
        include_str!("../fixtures/image_transforms/stars.byn"),
    )?;
    assert_eq!(found, STARS);
    Ok(())
}

/// What `stars.byn` prints: for each star width and kernel the change of the sum in hundredths, of
/// the position in pixels, and of any pixel and the darkest one in hundredths of the peak; then
/// sums without and with `conserve_flux`; then the scatter left after a turn and half a pixel.
const STARS: &str = "\
stars 2.0 pixels wide
nearest | 16.825 | 0.1346 | 35.64 | 0.00
linear | 2.364 | 0.0112 | 21.71 | 0.00
mitchell | 0.057 | 0.0009 | 17.76 | -0.11
cubic | 0.095 | 0.0016 | 10.46 | -0.43
lanczos | 0.014 | 0.0007 | 3.87 | -0.83
lanczos, below | 0.660 | 0.0047 | 3.87 | 0.00
lanczos, both | 3.380 | 0.0131 | 20.42 | 0.00
stars 3.0 pixels wide
nearest | 5.610 | 0.0796 | 24.29 | 0.00
linear | 0.535 | 0.0047 | 10.97 | 0.00
mitchell | 0.022 | 0.0003 | 7.63 | -0.00
cubic | 0.036 | 0.0005 | 2.91 | -0.03
lanczos | 0.003 | 0.0000 | 0.75 | -0.01
lanczos, below | 0.005 | 0.0000 | 0.75 | 0.00
lanczos, both | 1.033 | 0.0033 | 10.23 | 0.00
stars 5.0 pixels wide
nearest | 2.114 | 0.0245 | 17.35 | 0.00
linear | 0.047 | 0.0005 | 4.67 | 0.00
mitchell | 0.000 | 0.0000 | 2.60 | -0.00
cubic | 0.000 | 0.0000 | 0.49 | -0.00
lanczos | 0.001 | 0.0000 | 0.39 | -0.00
lanczos, below | 0.001 | 0.0000 | 0.39 | 0.00
lanczos, both | 0.146 | 0.0005 | 3.92 | 0.00
sums
half the size | 0.250 | 1.000
twice the size | 4.000 | 1.000
a perspective | 4.824 | 1.000
noise
nearest | 1.00 | 1.00
linear | 0.67 | 0.50
mitchell | 0.68 | 0.57
cubic | 0.81 | 0.64
lanczos | 0.89 | 0.79
";

/// A large picture is turned and blurred a part at a time, so that one on disk is read in order
/// (roadmap 4.8.105). The seams between the parts do not show: a turn is the same when only its
/// right side is asked for, and a blur in color, of 17 million numbers, is that of the same picture
/// in grey, which is small enough to be done at once.
#[test]
fn the_parts_of_a_large_picture_have_no_seams() -> io::Result<()> {
    let expected = "True True\nTrue True\nTrue True\n";
    assert_eq!(printed("image-transforms-parts", PARTS)?, expected);
    Ok(())
}

/// The program of [`the_parts_of_a_large_picture_have_no_seams`].
const PARTS: &str = r#"
from images import Image
from images.filters import gaussian_blur, unsharp_mask
from images.transforms import Transform, resample


def pattern(width: int, height: int) -> Array[u8, 2]:
    grey: Array[u8, 2] = Array.zeros((height, width), dtype=u8)
    for i in prange(height):
        for j in range(width):
            grey[i, j] = u8((i * i // 99 + 3 * j + i * j // 1000) % 256)
    return grey


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    # A turn in strips of 1024 pixels: the same as of its right part alone.
    picture = Image.fromarray(pattern(1500, 300)).convert("RGBA")
    turn = Transform.rotation(25.0)
    whole = resample(picture, turn, (1500, 300)).to_array(u8)
    right = resample(picture, turn.then(Transform.shift(-700.0, 0.0)), (800, 300)).to_array(u8)
    print((whole[:, 700:1500, :] == right).all(), whole.max() > 200)

    # Blurs of 64 strips at a time, in color, and of all at once, in grey.
    grey = Image.fromarray(pattern(2400, 2400))
    color = grey.convert("RGB")
    for (one, three) in [
        (gaussian_blur(grey, 3.0), gaussian_blur(color, 3.0)),
        (unsharp_mask(grey), unsharp_mask(color)),
    ]:
        most = 0
        small, large = one.to_array(u8), three.to_array(u8)
        for i in range(2400):
            for j in range(2400):
                for k in range(3):
                    most = max(most, abs(int(large[i, j, k]) - int(small[i, j, 0])))
        print(most <= 1, small.min() < small.max())
"#;

/// Each program of the reference page prints what the page says.
#[test]
fn the_reference_programs_print_what_the_page_says() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/image-transforms.md");
    let mut programs = 0;
    for part in page.split("```python\n").skip(1) {
        let (program, rest) = part.split_once("```").unwrap_or((part, ""));
        let expected = rest
            .split_once("```text\n")
            .and_then(|(_, after)| after.split_once("```"))
            .map_or("", |(text, _)| text);
        programs += 1;
        let name = format!("image-transforms-page-{programs}");
        assert_eq!(printed(&name, program)?, expected);
    }
    assert_eq!(programs, 7);
    Ok(())
}
