//! Colorbars under the axes or of another length, and pages cut to what is drawn (roadmap 3.15.74,
//! decision 0046), built and run: everything lies where matplotlib 3.11.2 puts it.

use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::{Command, Output};

/// Builds `program` as the package `name`, runs it there, and returns what it printed with the
/// folder it ran in.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    Ok((ran, directory))
}

/// The number in `text` after the first `name`, up to the next character that is not part of one.
fn number_after(text: &str, name: &str) -> f64 {
    let rest = text.split_once(name).map_or("", |(_, rest)| rest);
    let end = rest
        .find(|letter: char| !letter.is_ascii_digit() && letter != '.' && letter != '-')
        .unwrap_or(rest.len());
    rest[..end].parse().unwrap_or(f64::NAN)
}

/// The numbers of a line of `text` in the reference file.
fn numbers(line: &str) -> Vec<f64> {
    line.split(' ')
        .map(|word| word.parse().unwrap_or(f64::NAN))
        .collect()
}

/// Fails unless every number of `ours` is within a tenth of a point of that of `theirs`.
fn assert_near(ours: &[f64], theirs: &[f64], what: &str) {
    assert_eq!(ours.len(), theirs.len(), "{what}");
    for (one, other) in ours.iter().zip(theirs) {
        assert!((one - other).abs() < 0.1, "{what}: {ours:?} {theirs:?}");
    }
}

/// Six axes and their colorbars, lying and standing, lie where matplotlib puts them, and pages cut
/// with `bbox_inches="tight"` have matplotlib's sizes, also where a title or a legend reaches past
/// the figure. Transparent paper keeps the color and the opacity of what is drawn on it.
#[test]
fn bars_and_pages_lie_as_in_matplotlib() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/places.byn");
    let (ran, directory) = run("plot-places", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let reference = include_str!("../fixtures/plotting/matplotlib_places.txt");
    let theirs: Vec<Vec<f64>> = reference.lines().map(numbers).collect();

    let picture = fs::read_to_string(directory.join("bars.svg"))?;
    let frames: Vec<&str> = picture
        .lines()
        .filter(|line| line.starts_with("<rect x=") && line.contains("stroke=\"#000000\""))
        .collect();
    assert_eq!(frames.len(), 12);
    for (frame, place) in frames.iter().zip(&theirs) {
        let names = [" x=\"", " y=\"", " width=\"", " height=\""];
        let ours = names.map(|name| number_after(frame, name));
        assert_near(&ours, place, frame);
    }

    for (name, size) in [("wide.svg", &theirs[12]), ("small.svg", &theirs[14])] {
        let text = fs::read_to_string(directory.join(name))?;
        let ours = [
            number_after(&text, " width=\""),
            number_after(&text, " height=\""),
        ];
        assert_near(&ours, size, name);
    }
    let page = fs::read(directory.join("wide.pdf"))?;
    let page = String::from_utf8_lossy(&page);
    let sides = page
        .split_once("/MediaBox [")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map_or(Vec::new(), |(sides, _)| numbers(sides));
    assert_near(
        &[sides[2] - sides[0], sides[3] - sides[1]],
        &theirs[13],
        "wide.pdf",
    );
    let pixels = fs::read(directory.join("small.png"))?;
    let side = |at: usize| f64::from(u16::from_be_bytes([pixels[at + 2], pixels[at + 3]]));
    assert_near(&[side(16), side(20)], &theirs[15], "small.png");

    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[255 255 255 255] [255 128 128 255]\n[255 255 255   0] [255   0   0 128]\nFalse\n"
    );
    Ok(())
}

/// A word that names no orientation and no page, and a colorbar that leaves the axes no room, stop
/// the program, where matplotlib raises `ValueError`.
#[test]
fn wrong_places_panic() -> io::Result<()> {
    let cases = [
        (
            "plot-places-word",
            "ax.colorbar(orientation=\"flat\")",
            "panic: assertion failed: 'flat' is not an orientation: use 'vertical' or 'horizontal'",
        ),
        (
            "plot-places-room",
            "ax.colorbar(fraction=0.6, pad=0.4)",
            "panic: assertion failed: a colorbar of fraction 0.6 and pad 0.4 leaves the axes no \
             room",
        ),
        (
            "plot-places-page",
            "ax.savefig(\"a.svg\", bbox_inches=\"loose\")",
            "panic: assertion failed: 'loose' is not a page: use 'tight' or leave it out",
        ),
    ];
    for (name, call, report) in cases {
        let program = format!(
            "import byplot as plt\n\n\ndef main() -> Raises[None, OSError | ValueError]:\n    \
             ax = plt.axes()\n    ax.imshow(Array.zeros((2, 2)))\n    {call}\n    \
             ax.savefig(\"b.svg\")\n"
        );
        let (ran, _) = run(name, &program)?;
        assert_eq!(ran.status.code(), Some(101), "{name}");
        assert!(
            panic_report(&ran).starts_with(report),
            "{}",
            panic_report(&ran)
        );
    }
    Ok(())
}
