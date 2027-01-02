//! Figures that make room for their labels (roadmap 3.15.97, decision 0046), built and run: with
//! `layout="constrained"` every axes and colorbar stands where matplotlib 3.11.2 puts it.

use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The boxes of the axes and the colorbars of each picture of `constrained.byn`, in the order of
/// their left sides: left, top, width and height in points, as matplotlib's `Axes.get_position`
/// gives them once `savefig` has moved them.
const BOXES: [(&str, &[[f64; 4]]); 5] = [
    (
        "shared",
        &[
            [43.4, 21.2, 242.2, 145.0],
            [43.4, 175.7, 242.2, 290.0],
            [295.1, 21.2, 242.2, 145.0],
            [295.1, 175.7, 242.2, 290.0],
            [546.8, 21.2, 242.2, 145.0],
            [546.8, 175.7, 242.2, 290.0],
        ],
    ),
    (
        "mosaic",
        &[
            [51.0, 18.4, 252.7, 80.0],
            [51.0, 132.0, 98.7, 193.6],
            [205.1, 132.0, 252.7, 80.0],
            [205.1, 245.6, 252.7, 80.0],
            [359.1, 18.4, 98.7, 80.0],
        ],
    ),
    (
        "bars",
        &[
            [16.5, 4.6, 149.1, 124.3],
            [16.5, 155.8, 149.1, 124.3],
            [16.5, 304.3, 149.1, 7.5],
            [173.1, 3.0, 6.4, 127.5],
            [250.8, 4.6, 149.1, 124.3],
            [250.8, 154.1, 149.1, 124.3],
            [407.4, 3.0, 6.4, 127.5],
            [407.4, 152.5, 6.4, 127.5],
        ],
    ),
    (
        "one-bar",
        &[
            [16.5, 18.1, 177.8, 134.7],
            [16.5, 190.9, 177.8, 134.7],
            [213.8, 18.1, 177.8, 134.7],
            [213.8, 190.9, 177.8, 134.7],
            [410.4, 79.6, 9.2, 184.5],
        ],
    ),
    (
        "two-grids",
        &[
            [34.5, 164.3, 423.3, 161.3],
            [38.1, 18.1, 182.8, 153.7],
            [275.0, 18.1, 182.8, 153.7],
        ],
    ),
];

/// The value of the attribute `name` of the SVG element `line`, or NaN without one.
fn attribute(line: &str, name: &str) -> f64 {
    line.split_once(&format!(" {name}=\""))
        .and_then(|(_, rest)| rest.split('"').next())
        .and_then(|value| value.parse().ok())
        .unwrap_or(f64::NAN)
}

/// Checks that the axes and colorbars of the picture `name`.svg in `directory` stand in `boxes`,
/// each within 1.3 points, and that there are no others.
pub(super) fn assert_boxes(directory: &Path, name: &str, boxes: &[[f64; 4]]) -> io::Result<()> {
    let svg = fs::read_to_string(directory.join(format!("{name}.svg")))?;
    let mut left: Vec<[f64; 4]> = svg
        .lines()
        .filter(|line| line.starts_with("<rect") && line.contains("fill=\"none\""))
        .map(|line| ["x", "y", "width", "height"].map(|side| attribute(line, side)))
        .collect();
    for expected in boxes {
        let near = left.iter().position(|found| {
            found
                .iter()
                .zip(expected)
                .all(|(here, there)| (here - there).abs() < 1.3)
        });
        assert!(near.is_some(), "{name}: {expected:?} is not in {left:?}");
        left.remove(near.unwrap_or_default());
    }
    assert_eq!(left, Vec::<[f64; 4]>::new(), "{name}");
    Ok(())
}

/// Shared axes with titles of the figure, a mosaic, colorbars of every axes and of all of them, and
/// two grids: each box is within 1.3 points of matplotlib's, which measures letters in pixels.
#[test]
fn axes_make_room_as_matplotlib_does() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/constrained.byn");
    let directory = package("plot-constrained", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(stderr(&ran), "");
    for (name, boxes) in BOXES {
        assert_boxes(&directory, name, boxes)?;
    }
    Ok(())
}

/// A figure with a layout warns where matplotlib does: no room, and calls that it does not heed.
#[test]
fn layouts_warn_as_matplotlib_does() -> io::Result<()> {
    let program = "import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    small = plt.subplots(2, 2, (0.5, 0.5), layout=\"constrained\")
    small.savefig(\"small.svg\")
    fig = plt.figure(layout=\"constrained\")
    fig.add_subplot()
    fig.subplots_adjust(left=0.5)
    fig.tight_layout()
    fig.subplots_adjust(left=0.4)
    fig.savefig(\"adjusted.svg\")
    tight = plt.subplots(layout=\"tight\")
    tight.savefig(\"tight.svg\")
    tight.set_layout_engine(\"none\")
    tight.savefig(\"loose.svg\")
";
    let directory = package("plot-constrained-warnings", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    let report = stderr(&ran);
    assert!(ran.status.success(), "{report}");
    let warnings: Vec<&str> = report
        .lines()
        .filter_map(|line| line.split_once("UserWarning: "))
        .map(|(_, warning)| warning)
        .collect();
    let collapsed = "constrained_layout not applied because axes sizes collapsed to zero.  Try \
                     making figure larger or Axes decorations smaller.";
    assert_eq!(
        warnings,
        [
            collapsed,
            "This figure was using a layout engine that is incompatible with subplots_adjust \
             and/or tight_layout; not calling subplots_adjust.",
            "The figure layout has changed to tight",
        ]
    );
    let frame = |name: &str| -> io::Result<f64> {
        let svg = fs::read_to_string(directory.join(name))?;
        let line = svg.lines().find(|line| line.contains("fill=\"none\""));
        Ok(line.map_or(f64::NAN, |line| attribute(line, "x")))
    };
    assert!((frame("adjusted.svg")? - 0.4 * 460.8).abs() < 0.001);
    assert!(frame("tight.svg")? < 40.0);
    assert!((frame("loose.svg")? - 0.125 * 460.8).abs() < 0.001);
    Ok(())
}

/// Another word than the three panics, where matplotlib raises `ValueError`.
#[test]
fn an_unknown_layout_panics() -> io::Result<()> {
    let program = "import byplot as plt


def main():
    fig = plt.figure(layout=\"compressed\")
    print(len(fig.axes))
";
    let directory = package("plot-constrained-name", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert_eq!(ran.status.code(), Some(101));
    let report = panic_report(&ran);
    assert!(
        report.contains("use 'constrained', 'tight' or 'none'"),
        "{report}"
    );
    Ok(())
}
