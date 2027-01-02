//! `stats.histogram` with bins that a rule chooses, such as `"auto"` (roadmap 3.16.6), against
//! `NumPy` 2.5.5, which wrote the expected output with
//! `tests/fixtures/histogram_rules/numpy_lines.py`, and the plots that take such a name or the
//! whole numbers of a camera (roadmap 3.15.107).

use super::examples::prints;
use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;

/// Each of the eight rules gives 23 sets of data as many bins as in `NumPy`, and `"auto"` the same
/// edges; with a `range`, and for an empty array too.
#[test]
fn rules_choose_numpy_s_bins() -> io::Result<()> {
    prints(
        "histogram-rules",
        include_str!("../fixtures/histogram_rules/main.byn"),
        include_str!("../fixtures/histogram_rules/expected.txt"),
    )
}

/// `hist` draws the bins of a rule, which are at least 1 wide for whole numbers and leave NaN out,
/// and `imshow` draws an image of any kind of number as that of the same numbers in `f64`. The
/// numbers of bins are matplotlib 3.11.2's.
#[test]
fn plots_take_rules_and_a_camera_s_numbers() -> io::Result<()> {
    let program = r#"
from math import nan

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    at = Array.arange(0, 400).astype(f64) ** 2 / 1000.0
    ax = plt.axes()
    counts, edges = ax.hist(at, bins="auto")
    print(len(counts), counts.sum(), edges[1])
    at[7] = nan
    print(len(ax.hist(at, bins="auto")[0]), len(ax.hist(at, "fd", range=(0.0, 50.0))[0]))
    print(len(ax.hist(Array.arange(0, 400) % 5, bins="auto")[0]))
    frame = (Array.arange(0, 48) * 37 % 101).reshape(6, 8)
    bytes = plt.axes()
    bytes.imshow(frame.astype(u8), cmap="gray", vmin=10.0)
    bytes.savefig("u8.svg")
    shorts = plt.axes()
    shorts.imshow(frame.astype(i16), cmap="gray", vmin=10.0)
    shorts.savefig("i16.svg")
    camera = plt.axes()
    camera.imshow(frame.astype(u16), cmap="gray", vmin=10.0)
    camera.savefig("u16.svg")
    wholes = plt.axes()
    wholes.imshow(frame.astype(i32), cmap="gray", vmin=10.0)
    wholes.savefig("i32.svg")
    floats = plt.axes()
    floats.imshow(frame.astype(f32), cmap="gray", vmin=10.0)
    floats.savefig("f32.svg")
    usual = plt.axes()
    usual.imshow(frame.astype(f64), cmap="gray", vmin=10.0)
    usual.savefig("f64.svg")
"#;
    let directory = package("histogram-rules-plots", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .current_dir(&directory)
        .output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "10 400.0 15.9201\n10 7\n4\n"
    );
    let usual = fs::read_to_string(directory.join("f64.svg"))?;
    assert!(usual.contains("<image"));
    for name in ["u8", "i16", "u16", "i32", "f32"] {
        let drawn = fs::read_to_string(directory.join(format!("{name}.svg")))?;
        assert_eq!(drawn, usual, "{name}");
    }
    Ok(())
}
