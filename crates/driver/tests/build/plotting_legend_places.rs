//! Where `byplot`'s legends stand with `bbox_to_anchor` and `borderaxespad`, and names given as an
//! array of text (roadmap 3.15.55, decision 0046), built and run.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns what it printed.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn printed(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// A program that draws a plot with each of five legends, and prints where the
/// level edges of its box start and end, in pixels.
const LEGENDS: &str = r#"import byplot as plt
from images import Image

EDGE: Final = 214  # the gray of a legend's edge over white


def drawn() -> plt.Axes:
    x = Array([0.0, 1.0, 2.0])
    ax = plt.axes()
    for k in range(3):
        ax.plot(x, f64(k) * x, label=f"line {k}")
    return ax


def is_edge(picture: Image, x: int, y: int) -> Raises[bool, ValueError]:
    for k in range(20):
        color = picture.getpixel((x + k, y))
        if color[0] != EDGE or color[1] != EDGE or color[2] != EDGE:
            return False
    return True


def look(ax: plt.Axes) -> Raises[None, OSError | ValueError]:
    ax.savefig("a.png")
    picture = Image.open("a.png")
    left, top, right, bottom = (640, 480, 0, 0)
    for y in range(480):
        for x in range(620):
            if is_edge(picture, x, y):
                left = min(left, x)
                top = min(top, y)
                right = max(right, x + 19)
                bottom = max(bottom, y)
    print(left, top, right, bottom)


def main() -> Raises[None, OSError | ValueError]:
    ax = drawn()
    ax.legend(loc="upper left", bbox_to_anchor=(1, 1))
    look(ax)
    ax = drawn()
    ax.legend(loc="lower center", bbox_to_anchor=(0.5, 1.0), ncols=3)
    look(ax)
    ax = drawn()
    ax.legend(["line 0", "line 1", "line 2"], bbox_to_anchor=(0.5, 0.5))
    ax.legend(bbox_to_anchor=(0.5, 0.5))
    look(ax)
    ax = drawn()
    ax.legend(loc="center left", bbox_to_anchor=(1.0, 0.5), borderaxespad=0.0, fontsize=7.0)
    look(ax)
    ax = drawn()
    ax.legend(loc="upper right", borderaxespad=3.0)
    look(ax)
"#;

/// The same of matplotlib 3.11.2.
const BOXES: [[i32; 4]; 5] = [
    [585, 65, 638, 133],
    [180, 25, 476, 51],
    [234, 167, 319, 235],
    [578, 218, 636, 267],
    [447, 99, 532, 167],
];

/// A legend stands where matplotlib puts it, to three pixels: its letters are a little wider there.
#[test]
fn a_legend_stands_at_its_anchor() {
    let text = printed("plotting-legend-places", LEGENDS).unwrap();
    assert_eq!(text.lines().count(), BOXES.len(), "{text}");
    for (line, expected) in text.lines().zip(BOXES) {
        let found: Vec<i32> = line
            .split(' ')
            .filter_map(|word| word.parse().ok())
            .collect();
        assert_eq!(found.len(), expected.len(), "{line}");
        let close = found.iter().zip(expected).all(|(a, b)| (a - b).abs() <= 3);
        assert!(close, "{line} where matplotlib has {expected:?}");
    }
}

/// An array of text names boxes, ticks and places as a list of the same names does.
#[test]
fn an_array_of_text_names_what_a_list_does() {
    let program = r#"import byplot as plt


def same(a: plt.Axes, b: plt.Axes) -> Raises[bool, OSError | ValueError]:
    a.savefig("a.svg")
    b.savefig("b.svg")
    with open("a.svg") as first:
        with open("b.svg") as second:
            return first.read() == second.read()


def main() -> Raises[None, OSError | ValueError]:
    names = ["io", "europa", "ganymede"]
    column = Array(names)
    at = Array([1.0, 2.0, 3.0])
    table = Array([[1.0, 2.0, 3.0], [2.0, 4.0, 5.0], [7.0, 5.0, 6.0]])
    a = plt.axes()
    b = plt.axes()
    a.boxplot([at.copy(), 2.0 * at, 3.0 * at], tick_labels=names)
    b.boxplot([at.copy(), 2.0 * at, 3.0 * at], tick_labels=column)
    a.boxplot(table, positions=[5.0, 6.0, 7.0], tick_labels=names)
    b.boxplot(table, positions=[5.0, 6.0, 7.0], tick_labels=column)
    print(same(a, b))
    a = plt.axes()
    b = plt.axes()
    a.plot(names, at)
    b.plot(column, at)
    a.scatter(names, at)
    b.scatter(column, at)
    print(same(a, b))
    a.set_xticks(at, names)
    b.set_xticks(at, column)
    a.set_yticks([1.0, 2.0, 3.0], names, rotation=30.0)
    b.set_yticks([1.0, 2.0, 3.0], column, rotation=30.0)
    print(same(a, b))
    a.set_xticks([1, 2, 3], names)
    b.set_xticks([1, 2, 3], column)
    a.set_yticks(Array.arange(3), names)
    b.set_yticks(Array.arange(3), column)
    print(same(a, b))
"#;
    let text = printed("plotting-legend-names", program).unwrap();
    assert_eq!(text, "True\nTrue\nTrue\nTrue\n");
}
