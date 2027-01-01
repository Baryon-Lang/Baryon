//! Labels of several lines on axes, ticks, colorbars and legends (roadmap 3.15.75, decision 0046),
//! built and run: each line lies where matplotlib 3.11.2 puts it.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// Every place a label can have, each with more than one line.
const PROGRAM: &str = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot([0.0, 1.0, 2.0], [1.0, 3.0, 2.0], label="one\nof two")
    ax.plot([0.0, 1.0, 2.0], [2.0, 2.0, 1.0], label="other")
    ax.set_xlabel("time\n(days)\nlast")
    ax.set_ylabel("height\n(km)")
    ax.set_xticks([0.0, 1.0, 2.0], ["a\nb", "long\nname", "c"])
    ax.set_yticks([1.0, 2.0, 3.0], ["low\nest", "mid\ndle", "high"])
    right = plt.axes()
    right.set_ylabel("right\nside")
    ax.twinx(right)
    top = plt.axes()
    top.set_xlabel("above\nall")
    ax.twiny(top)
    ax.set_title("title")
    ax.legend(loc="lower right", title="head\nline")
    ax.savefig("labels.svg")
    bar = plt.axes()
    bar.imshow(Array([[1.0, 2.0], [3.0, 4.0]]))
    bar.colorbar(label="counts\n(1/s)", orientation="horizontal")
    bar.savefig("bar.svg")
"#;

/// Each line of a label and how far across it lies for one that reads upwards, or else how far
/// down, in points, as matplotlib's SVG file of the same plot has it with
/// `svg.fonttype = "none"`.
const PLACES: [(&str, f64); 22] = [
    ("one", 268.177),
    ("of two", 280.180),
    ("time", 351.188),
    ("(days)", 363.191),
    ("last", 375.194),
    ("a", 323.183),
    ("b", 335.185),
    ("long", 323.183),
    ("name", 335.185),
    ("low", 293.787),
    ("est", 305.789),
    ("mid", 172.826),
    ("dle", 184.829),
    ("above", 8.469),
    ("all", 20.472),
    ("title", -6.130),
    ("head", 239.172),
    ("line", 251.175),
    ("counts", 315.122),
    ("(1/s)", 327.124),
    ("right", 450.223),
    ("side", 462.225),
];

/// How far across the page `line` starts when it is turned, or else how far down it lies.
fn place(element: &str) -> f64 {
    let turned = element.contains("rotate(");
    let name = if turned { "translate(" } else { " y=\"" };
    let rest = element.split_once(name).map_or("", |(_, rest)| rest);
    let end = rest.find([' ', '"']).unwrap_or(rest.len());
    rest[..end].parse().unwrap_or(f64::NAN)
}

/// Axis labels, names at ticks, a colorbar's label, and the labels and title of a legend start a
/// new line at each `\n`, where 1.0.0 drew all on one line with a box between.
#[test]
fn labels_of_several_lines_lie_as_in_matplotlib() -> io::Result<()> {
    let directory = package("plot-label-lines", &[("main.byn", PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let mut drawn = fs::read_to_string(directory.join("labels.svg"))?;
    drawn.push_str(&fs::read_to_string(directory.join("bar.svg"))?);
    for (line, there) in PLACES {
        let end = format!(">{line}</text>");
        let element = drawn.lines().find(|element| element.ends_with(&end));
        let here = place(element.unwrap_or(""));
        assert!((here - there).abs() < 0.02, "{line}: {here} {there}");
    }
    Ok(())
}
