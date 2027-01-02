//! Grids with cells of several sizes (roadmap 3.15.104, decision 0046), built and run: every axes
//! stands where matplotlib 3.11.2 puts it.

use super::plotting_constrained::assert_boxes;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// The boxes of the axes of each picture of `gridspec.byn`: left, top, width and height in points,
/// as matplotlib's `Axes.get_position` gives them.
const BOXES: [(&str, &[[f64; 4]]); 4] = [
    (
        "ratios",
        &[
            [57.6, 41.5, 108.2, 170.3],
            [57.6, 265.0, 108.2, 42.6],
            [198.3, 41.5, 216.4, 170.3],
            [198.3, 265.0, 216.4, 42.6],
        ],
    ),
    (
        "halves",
        &[
            [23.0, 41.5, 198.1, 172.2],
            [23.0, 229.3, 131.0, 78.3],
            [157.3, 229.3, 63.9, 78.3],
            [253.4, 41.5, 128.2, 266.1],
            [393.3, 41.5, 58.3, 176.0],
            [393.3, 221.7, 58.3, 85.8],
        ],
    ),
    (
        "constrained",
        &[
            [25.8, 6.8, 424.0, 66.3],
            [25.8, 99.9, 270.4, 66.3],
            [25.8, 193.0, 116.8, 132.6],
            [179.4, 193.0, 116.8, 132.6],
            [333.0, 99.9, 116.8, 225.7],
        ],
    ),
    (
        "tight",
        &[
            [47.6, 14.6, 394.4, 135.8],
            [47.6, 182.0, 113.0, 135.8],
            [216.2, 182.0, 225.9, 135.8],
        ],
    ),
];

/// Ratios with a gap of the figure, two grids with edges of their own, and a grid that makes room
/// for its labels either way.
#[test]
fn blocks_of_a_grid_stand_as_in_matplotlib() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/gridspec.byn");
    let directory = package("plot-gridspec", &[("main.byn", program)])?;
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

/// What matplotlib raises `IndexError` or `ValueError` for panics with what is wrong.
#[test]
fn a_block_that_the_grid_has_not_panics() -> io::Result<()> {
    let cases = [
        (
            "plt.GridSpec(2, 2)[2, 0]",
            "index 2 is out of bounds for axis 0 with size 2",
        ),
        (
            "plt.GridSpec(2, 2)[-5]",
            "index -5 is out of bounds for GridSpec with size 4",
        ),
        (
            "plt.GridSpec(2, 2)[1:1, 0]",
            "GridSpec slice would result in no space allocated for subplot",
        ),
        (
            "plt.GridSpec(2, 2, width_ratios=[1])[0]",
            "width_ratios needs one ratio for each of the 2 columns, not 1",
        ),
        (
            "plt.GridSpec(1, 1, left=0.95)[0]",
            "left cannot be >= right",
        ),
    ];
    for (k, (block, message)) in cases.iter().enumerate() {
        let program = format!(
            "import byplot as plt\n\n\ndef main() -> Raises[None, OSError | ValueError]:\n    \
             fig = plt.figure()\n    fig.add_subplot({block})\n    fig.savefig(\"a.svg\")\n"
        );
        let directory = package(&format!("plot-gridspec-{k}"), &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{block}: {}", stderr(&output));
        let ran = Command::new(&executable).current_dir(&directory).output()?;
        assert!(
            panic_report(&ran).contains(message),
            "{block}: {}",
            stderr(&ran)
        );
    }
    Ok(())
}
