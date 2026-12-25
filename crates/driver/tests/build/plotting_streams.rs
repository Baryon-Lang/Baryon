//! The lines a flow follows (roadmap 3.15.30, decision 0046), built and run: `streamplot` finds the
//! lines matplotlib 3.11's does.

use super::plotting_pdf::well_formed;
use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::{Command, Output};

/// Builds `program` as the package `name` and runs it there; returns what it printed and the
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

/// The points of each line that the first path of `file`, an SVG file, draws: across and down the
/// page, in points. Empty when it draws none.
fn lines(file: &str) -> Vec<Vec<(f64, f64)>> {
    let Some((_, rest)) = file.split_once("<path d=\"M") else {
        return Vec::new();
    };
    let path = rest.split('"').next().unwrap_or_default();
    path.split('M')
        .map(|line| {
            line.split('L')
                .filter_map(|point| {
                    let (x, y) = point.trim().split_once(' ')?;
                    Some((x.parse().ok()?, y.parse().ok()?))
                })
                .collect()
        })
        .collect()
}

/// Five flows have matplotlib's lines, in its order and each with its number of points: over the
/// whole plot, with a density for each direction, through given points, one way with lines that
/// cross, and around a hole of NaN. The first, middle and last point of each are within a
/// thousandth of a point on the page or so, the files' last digit.
#[test]
fn a_flow_has_the_lines_of_matplotlib() {
    let (ran, directory) = run(
        "plotting-streams",
        include_str!("../fixtures/plotting/streams.byn"),
    )
    .unwrap();
    assert_eq!(stderr(&ran), "");
    let stored = include_str!("../fixtures/plotting/matplotlib_streams.txt");
    for name in ["plain", "spread", "seeds", "forward", "hole"] {
        let file = fs::read_to_string(directory.join(format!("{name}.svg"))).unwrap();
        let drawn = lines(&file);
        let expected: Vec<Vec<f64>> = stored
            .lines()
            .filter_map(|line| line.strip_prefix(name))
            .map(|line| {
                line.split_whitespace()
                    .map(|number| number.parse().unwrap())
                    .collect()
            })
            .collect();
        assert_eq!(drawn.len(), expected.len(), "{name}");
        for (ours, theirs) in drawn.iter().zip(&expected) {
            assert_eq!(ours.len().to_string(), theirs[0].to_string(), "{name}");
            let ends = [ours[0], ours[ours.len() / 2], ours[ours.len() - 1]];
            for (end, theirs) in ends.iter().zip(theirs[1..].chunks(2)) {
                let apart = (end.0 - theirs[0]).abs().max((end.1 - theirs[1]).abs());
                assert!(apart < 0.0025, "{name}: {end:?} is not {theirs:?}");
            }
        }
    }
}

/// A grid of one or two dimensions, a density alone or as a pair, and a width that is the same
/// everywhere draw the same lines; still water draws none; a piece
/// with no color draws neither line nor arrow; and lines that vary in width are drawn
/// on a logarithmic axis in every format.
#[test]
fn each_form_draws_the_same_lines() {
    let (ran, directory) = run(
        "plotting-streams-forms",
        include_str!("../fixtures/plotting/streams_forms.byn"),
    )
    .unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "True\nTrue\nTrue\nTrue\nTrue\nTrue True\nTrue\n0\n0\nTrue\ndone\n"
    );
    let page = fs::read(directory.join("b.pdf")).unwrap();
    assert!(well_formed(&page).is_some(), "b.pdf is not a PDF file");
}

/// What matplotlib raises an error for panics with what is wrong.
#[test]
fn flows_that_do_not_fit_panic() {
    let cases = [
        (
            "shape",
            "ax.streamplot(x, x, u, u[:3, :])",
            "'u' and 'v' must match the shape of the (x, y) grid",
        ),
        (
            "falling",
            "ax.streamplot(-x, x, u, u)",
            "'x' must be strictly increasing",
        ),
        (
            "uneven",
            "ax.streamplot(x, x * x, u, u)",
            "'y' values must be equally spaced",
        ),
        (
            "color",
            "ax.streamplot(x, x, u, u, color=u[:3, :])",
            "If 'color' is given, it must match the shape of the (x, y) grid",
        ),
        (
            "width",
            "ax.streamplot(x, x, u, u, linewidth=u[:3, :])",
            "If 'linewidth' is given, it must match the shape of the (x, y) grid",
        ),
        (
            "outside",
            "ax.streamplot(x, x, u, u, start_points=Array([[9.0, 1.0]]))",
            "Starting point (9.0, 1.0) outside of data boundaries",
        ),
        (
            "direction",
            "ax.streamplot(x, x, u, u, integration_direction=\"up\")",
            "'up' is not a valid value for integration_direction; supported values are 'both', \
             'forward', 'backward'",
        ),
        (
            "arrows",
            "ax.streamplot(x, x, u, u, num_arrows=-1)",
            "The value of num_arrows must be >= 0, got -1",
        ),
        (
            "density",
            "ax.streamplot(x, x, u, u, density=0.01)",
            "density ((0.01, 0.01)) leaves no room for a line",
        ),
    ];
    for (name, call, message) in cases {
        let program = format!(
            "import byplot as plt\n\n\ndef main():\n    x = Array.linspace(0.0, 4.0, 5)\n    \
             u = Array.zeros((5, 5)) + 1.0\n    ax = plt.axes()\n    {call}\n"
        );
        let (ran, _directory) = run(&format!("plotting-streams-{name}"), &program).unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{name}: {report}");
    }
}
