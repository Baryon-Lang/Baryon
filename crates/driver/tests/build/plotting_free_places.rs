//! Axes of any size in a figure (roadmap 3.15.96, decision 0046), built and run: `figure`,
//! `add_subplot`, `add_axes` and `subplot_mosaic` put them where matplotlib 3.11.2 does.

use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// A picture, the size of its figure in inches, its axes and how far off they may be in points.
type Layout = (&'static str, [f64; 2], &'static [[f64; 4]], f64);

/// Where matplotlib's `Axes.get_position` has the axes of each picture of `free_places.byn`, its
/// left and lower sides, its width and its height as parts of the figure, whose size in inches
/// comes first. `tight_layout` places the axes by the sizes of letters, which differ a little, so
/// its pictures may be further off: the last number, in points.
const PLACES: [Layout; 6] = [
    (
        "two-grids",
        [7.0, 5.0],
        &[
            [0.0839, 0.0772, 0.8947, 0.3864],
            [0.0839, 0.5409, 0.3998, 0.3864],
            [0.5788, 0.5409, 0.3998, 0.3864],
        ],
        1.5,
    ),
    (
        "boxes",
        [6.4, 4.8],
        &[[0.1, 0.1, 0.8, 0.8], [0.55, 0.6, 0.3, 0.25]],
        0.05,
    ),
    (
        "mosaic",
        [8.0, 6.0],
        &[
            [0.125, 0.3251, 0.5585, 0.5549],
            [0.729, 0.7101, 0.171, 0.1699],
            [0.729, 0.3251, 0.171, 0.3397],
            [0.125, 0.11, 0.775, 0.1699],
        ],
        0.05,
    ),
    (
        "names",
        [6.4, 4.8],
        &[
            [0.1228, 0.7412, 0.8537, 0.2268],
            [0.1228, 0.1219, 0.3756, 0.5365],
            [0.601, 0.1219, 0.3756, 0.2268],
        ],
        1.5,
    ),
    (
        "over",
        [6.4, 4.8],
        &[
            [0.125, 0.53, 0.3523, 0.35],
            [0.5477, 0.53, 0.3523, 0.35],
            [0.125, 0.11, 0.3523, 0.35],
            [0.5477, 0.11, 0.3523, 0.35],
            [0.3, 0.3, 0.4, 0.4],
        ],
        0.05,
    ),
    (
        "spans",
        [6.4, 4.8],
        &[
            [0.0918, 0.4144, 0.5593, 0.4884],
            [0.7428, 0.1296, 0.2338, 0.4884],
            [0.0918, 0.1296, 0.8848, 0.2036],
        ],
        1.5,
    ),
];

/// The value of the attribute `name` of the SVG element `line`, or NaN without one.
fn attribute(line: &str, name: &str) -> f64 {
    line.split_once(&format!(" {name}=\""))
        .and_then(|(_, rest)| rest.split('"').next())
        .and_then(|value| value.parse().ok())
        .unwrap_or(f64::NAN)
}

/// Every layout has its axes where matplotlib has them, and those that lie over others hide them.
#[test]
fn axes_stand_where_matplotlib_puts_them() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/free_places.byn");
    let directory = package("plot-free-places", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(stderr(&ran), "");
    for (name, size, places, off) in PLACES {
        let svg = fs::read_to_string(directory.join(format!("{name}.svg")))?;
        let frames: Vec<&str> = svg
            .lines()
            .filter(|line| line.starts_with("<rect") && line.contains("fill=\"none\""))
            .collect();
        assert_eq!(frames.len(), places.len(), "{name}");
        let [width, height] = size.map(|inches| inches * 72.0);
        for (frame, place) in frames.iter().zip(places) {
            let [left, bottom, wide, tall] = *place;
            let expected = [
                ("x", left * width),
                ("y", (1.0 - bottom - tall) * height),
                ("width", wide * width),
                ("height", tall * height),
            ];
            for (side, value) in expected {
                let found = attribute(frame, side);
                assert!(
                    (found - value).abs() <= off,
                    "{name} {side}: {found} for {value}"
                );
            }
        }
    }
    let over = fs::read_to_string(directory.join("over.svg"))?;
    let grounds = over
        .lines()
        .filter(|line| line.starts_with("<rect") && line.contains("#ffffff"));
    assert_eq!(
        grounds.count(),
        2,
        "the page and the axes over the grid are white"
    );
    Ok(())
}

/// `tight_layout` says which axes it leaves alone, and that grids which do not divide each other
/// stay as they are, in matplotlib's words.
#[test]
fn tight_layout_warns_about_axes_it_cannot_move() -> io::Result<()> {
    let program = "import byplot as plt


def main():
    fig = plt.subplots()
    fig.add_axes((0.2, 0.2, 0.3, 0.3))
    fig.tight_layout()
    uneven = plt.figure()
    uneven.add_subplot(2, 1, 1)
    uneven.add_subplot(3, 1, 3)
    uneven.tight_layout()
";
    let directory = package("plot-free-places-tight", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    let report = stderr(&ran);
    assert!(ran.status.success(), "{report}");
    let warnings: Vec<&str> = report
        .lines()
        .filter_map(|line| line.split_once("UserWarning: "))
        .map(|(_, warning)| warning)
        .collect();
    assert_eq!(
        warnings,
        [
            "This figure includes Axes that are not compatible with tight_layout, so results \
             might be incorrect.",
            "tight_layout not applied: number of rows in subplot specifications must be multiples \
             of one another.",
        ]
    );
    Ok(())
}

/// What matplotlib raises `ValueError` for panics with what is wrong.
#[test]
fn places_that_make_no_sense_panic() -> io::Result<()> {
    let cases = [
        ("fig.add_subplot(12)", "three-digit number, not 12"),
        ("fig.add_subplot(2, 2, 5)", "5"),
        (
            "fig.add_axes([0.1, 0.1, 0.8])",
            "rect needs a left, a bottom, a width and a height",
        ),
        ("fig.add_axes((0.1, 0.1, 0.0, 0.8))", "0.0"),
        (
            "plt.subplot_mosaic(\"AB;A\")",
            "All of the rows must be the same length",
        ),
        ("plt.subplot_mosaic(\"AB;BA\")", "A"),
    ];
    for (k, (call, message)) in cases.iter().enumerate() {
        let statement = if call.starts_with("plt") {
            format!("fig = {call}\n    print(len(fig.axes))")
        } else {
            format!("fig = plt.figure()\n    {call}")
        };
        let program = format!("import byplot as plt\n\n\ndef main():\n    {statement}\n");
        let directory = package(&format!("plot-free-places-{k}"), &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output()?;
        assert_eq!(ran.status.code(), Some(101), "{call}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{call}: {report}");
    }
    Ok(())
}

/// The label of an axis whose ticks have no numbers starts past the ticks, 3.5 points further down
/// or to the left than without ticks, as in matplotlib (#4074).
#[test]
fn labels_stay_clear_of_bare_ticks() -> io::Result<()> {
    let program = "import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    for length, name in [(3.5, \"ticks\"), (0.0, \"none\")]:
        ax = plt.axes()
        ax.plot([0.0, 1.0], [0.0, 1.0])
        ax.tick_params(labelbottom=False, labelleft=False, length=length)
        ax.set_xlabel(\"time\")
        ax.set_ylabel(\"height\")
        ax.savefig(name + \".svg\")
";
    let directory = package("plot-bare-labels", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    for (name, below, beside) in [
        ("ticks", "322.682", "47.698"),
        ("none", "319.182", "51.198"),
    ] {
        let svg = fs::read_to_string(directory.join(format!("{name}.svg")))?;
        let holds = |start: &str, end: &str| {
            svg.lines()
                .any(|line| line.starts_with(start) && line.ends_with(end))
        };
        assert!(holds(
            &format!("<text x=\"236.160\" y=\"{below}\""),
            ">time</text>"
        ));
        assert!(holds(
            &format!("<text transform=\"translate({beside} "),
            ">height</text>"
        ));
    }
    Ok(())
}
