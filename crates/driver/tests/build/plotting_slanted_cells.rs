//! `pcolormesh` over cells that are not rectangles (roadmap 3.15.53, decision 0046), built and run.
//! The colors are those of the same plots drawn by matplotlib 3.11.2.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// A program that draws four such meshes: corners in polar coordinates, middles in them, a sheared
/// grid seen in part with a cell without a value, and one on a logarithmic axis. `look` prints the
/// colors of ten pixels of each.
const PROGRAM: &str = r#"import byplot as plt
from images import Image
from math import cos, nan, pi, sin


def look(ax: plt.Axes) -> Raises[None, OSError | ValueError]:
    ax.savefig("a.svg")
    ax.savefig("a.pdf")
    ax.savefig("a.png")
    picture = Image.open("a.png")
    first = [(200, 120), (250, 300), (300, 200), (330, 260), (390, 110)]
    second = [(420, 330), (480, 180), (540, 400), (100, 70), (320, 400)]
    for place in first + second:
        color = picture.getpixel(place)
        print(color[0], color[1], color[2], end="; ")
    print()


def main() -> Raises[None, OSError | ValueError]:
    radius, angle = Array.meshgrid(Array.linspace(0.2, 1.0, 5), Array.linspace(0.0, 2.0 * pi, 9))
    x = radius * cos(angle)
    y = radius * sin(angle)
    ring = (radius * cos(angle))[0:8, 0:4].copy()
    ax = plt.axes()
    ax.pcolormesh(x, y, ring)
    look(ax)
    ax = plt.axes()
    ax.pcolormesh(x, y, radius * sin(angle), cmap="plasma", vmin=-0.5)
    look(ax)
    across, up = Array.meshgrid(Array.linspace(0.0, 4.0, 5), Array.linspace(0.0, 3.0, 4))
    values = across * up
    values[1, 2] = nan
    ax = plt.axes()
    ax.pcolormesh(across + 0.5 * up, up - 0.3 * across, values, alpha=0.5)
    ax.set_xlim(0.0, 3.0)
    ax.set_ylim(2.0, 0.0)
    look(ax)
    ax = plt.axes()
    ax.pcolormesh(1.0 + across + 0.3 * up, 10.0 ** (0.3 * up + 0.1 * across), across + up)
    ax.set_yscale("log")
    look(ax)
"#;

/// What matplotlib draws at the ten places, red, green and blue.
const COLORS: [&str; 4] = [
    "33 145 140; 50 101 142; 33 145 140; 255 255 255; 157 217 59; 33 144 141; 173 220 48; \
     255 255 255; 255 255 255; 70 51 127; ",
    "243 135 74; 85 2 164; 195 61 128; 122 2 168; 252 169 52; 13 8 135; 156 23 158; \
     255 255 255; 255 255 255; 13 8 135; ",
    "161 127 169; 161 127 169; 163 142 183; 163 142 183; 255 255 255; 161 155 192; \
     255 255 255; 151 179 198; 161 127 169; 161 127 169; ",
    "255 255 255; 70 50 126; 31 161 135; 39 127 142; 74 193 109; 31 161 135; 74 193 109; \
     255 255 255; 255 255 255; 255 255 255; ",
];

/// Every cell lies where matplotlib puts it, in the same color to within one step of 255.
#[test]
fn slanted_cells_lie_where_matplotlib_puts_them() {
    let directory = package("plotting-slanted-cells", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(&directory)
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed.lines().count(), COLORS.len(), "{printed}");
    for (line, expected) in printed.lines().zip(COLORS) {
        let found = numbers(line);
        let wanted = numbers(expected);
        assert_eq!(found.len(), wanted.len(), "{line}");
        let close = found.iter().zip(&wanted).all(|(a, b)| (a - b).abs() <= 1);
        assert!(close, "{line}\n{expected}");
    }
}

/// The whole numbers in `line`.
fn numbers(line: &str) -> Vec<i32> {
    line.split([' ', ';'])
        .filter_map(|word| word.parse().ok())
        .collect()
}
