//! Polar axes, `byplot.PolarAxes` (roadmap 3.15.54, decision 0046), built and run. The colors are
//! those of the same plots drawn by matplotlib 3.11.2 on `plt.axes(projection="polar")`.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// A program that draws four polar plots: a curve with a circle and two bands; bars with edges and
/// markers, with the angles clockwise from the top; cells around a hole with names for the radii;
/// contours, an area and error bars over radii from below 0. `look` prints the colors of twelve
/// pixels of each.
const PROGRAM: &str = r#"import byplot as plt
from images import Image
from math import cos, pi


def look(ax: plt.PolarAxes, places: list[tuple[int, int]]) -> Raises[None, OSError | ValueError]:
    ax.savefig("a.svg")
    ax.savefig("a.pdf")
    ax.savefig("a.png")
    picture = Image.open("a.png")
    for place in places:
        color = picture.getpixel(place)
        print(color[0], color[1], color[2], end="; ")
    print()


def main() -> Raises[None, OSError | ValueError]:
    t = Array.linspace(0.0, 2.0 * pi, 181)
    w = Array.linspace(0.0, 1.75 * pi, 8)
    h = Array([1.0, 2.0, 3.0, 2.5, 1.5, 2.0, 0.5, 1.0])
    turns, radii = Array.meshgrid(Array.linspace(0.0, 2.0 * pi, 37), Array.linspace(0.5, 2.0, 7))
    field = radii * cos(2.0 * turns)
    ax = plt.PolarAxes()
    ax.plot(t, 1.0 + abs(cos(t)), linewidth=6.0)
    ax.axhline(0.5, color="k", linewidth=5.0)
    ax.axvspan(2.0, 2.5, color="c", alpha=0.3)
    ax.axhspan(1.7, 1.9, color="gold", alpha=0.5)
    first = [(79, 339), (171, 203), (166, 299), (290, 196), (317, 286), (215, 122)]
    second = [(143, 357), (231, 370), (370, 127), (276, 164), (341, 283), (240, 103)]
    look(ax, first + second)
    ax = plt.PolarAxes()
    ax.bar(w, h, width=0.5, color="tab:green", edgecolor="k", linewidth=4.0, bottom=0.0 * w + 1.0)
    ax.set_theta_zero_location("N", offset=10.0)
    ax.set_theta_direction(-1)
    ax.scatter(w, h, color="r", s=150.0, zorder=5)
    first = [(389, 355), (383, 158), (452, 185), (314, 201), (140, 176), (303, 292)]
    second = [(419, 201), (422, 304), (558, 287), (485, 179), (275, 287), (287, 222)]
    look(ax, first + second)
    ax = plt.PolarAxes()
    ax.pcolormesh(turns, radii, field, cmap="RdBu_r")
    ax.set_rorigin(-1.0)
    ax.set_rgrids([1.0, 2.0], ["one", "two"], angle=100.0)
    ax.grid(True, axis="x", color="k", linewidth=4.0)
    ax.grid(False, axis="y")
    first = [(237, 5), (211, 359), (152, 215), (165, 294), (248, 197), (279, 77)]
    second = [(444, 236), (349, 69), (362, 79), (391, 89), (174, 269), (424, 94)]
    look(ax, first + second)
    ax = plt.PolarAxes()
    ax.contourf(turns, radii, field)
    ax.fill_between(t, 0.0 * t + 1.0, 1.5 + 0.2 * t, color="gold")
    ax.errorbar(w, h, yerr=0.4, fmt="o", markersize=12.0, linewidth=5.0)
    ax.set_rmin(-0.5)
    first = [(375, 54), (331, 140), (328, 70), (380, 230), (355, 196), (354, 183)]
    second = [(382, 276), (431, 220), (338, 133), (426, 207), (363, 141), (63, 293)]
    look(ax, first + second)
"#;

/// What matplotlib draws at the twelve places of each plot, red, green and blue.
const COLORS: [&str; 4] = [
    "255 255 255; 255 234 127; 31 119 180; 178 235 235; 0 0 0; 216 224 117; 255 255 255; \
     255 234 127; 31 119 180; 178 235 235; 0 0 0; 216 224 117; ",
    "255 255 255; 44 160 44; 0 0 0; 255 0 0; 255 255 255; 44 160 44; 0 0 0; 255 0 0; \
     255 255 255; 44 160 44; 0 0 0; 255 0 0; ",
    "255 255 255; 0 0 0; 124 7 34; 183 34 48; 251 229 216; 38 108 175; 228 128 102; 13 63 118; \
     29 95 162; 55 131 187; 168 21 41; 107 172 209; ",
    "255 255 255; 255 215 0; 31 119 180; 63 188 115; 38 130 142; 51 99 141; 31 160 136; \
     216 226 25; 72 24 106; 132 212 75; 66 64 134; 255 255 255; ",
];

/// Every mark, line, hole and number lies where matplotlib puts it, in the same color to within one
/// step of 255.
#[test]
fn polar_plots_look_as_matplotlib_draws_them() {
    let directory = package("plotting-polar", &[("main.byn", PROGRAM)]).unwrap();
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

/// A program that prints the radii and angles written on eight plots, one line each.
const LABELS: &str = r#"import byplot as plt
from math import cos, pi


def written(ax: plt.PolarAxes) -> Raises[None, OSError | ValueError]:
    ax.savefig("a.svg")
    with open("a.svg") as file:
        words: list[str] = []
        for line in file:
            if line.startswith("<text"):
                words.append(line.split(">")[1].split("<")[0].copy())
        print(" ".join(words[8:]))


def main() -> Raises[None, OSError | ValueError]:
    t = Array.linspace(0.0, 2.0 * pi, 100)
    for low, high in [(1.0, 2.0), (-30.0, 0.0), (-3.0, 3.0), (5.0, 5.0), (-30.0, -5.0)]:
        ax = plt.PolarAxes()
        ax.plot(t, 0.5 * (low + high) + 0.5 * (high - low) * cos(t))
        written(ax)
    ax = plt.PolarAxes()
    ax.plot(t, t)
    ax.set_rmin(-2.0)
    written(ax)
    ax = plt.PolarAxes()
    ax.plot(t, t)
    ax.set_rlim(-30.0, 2.0)
    ax.set_rticks([-30.0, -20.0, 0.0], ["a", "b", "c"])
    written(ax)
    written(plt.PolarAxes())
"#;

/// The radii start at 0 unless the data go below it, end at 0 when all lie below it, and nothing is
/// written at the centre, as in matplotlib.
#[test]
fn radii_start_at_the_centre() {
    let directory = package("plotting-polar-radii", &[("main.byn", LABELS)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(&directory)
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "0.25 0.50 0.75 1.00 1.25 1.50 1.75 2.00\n\
         −30 −25 −20 −15 −10 −5 0\n\
         −3 −2 −1 0 1 2 3\n\
         1 2 3 4 5\n\
         −30 −25 −20 −15 −10 −5\n\
         −1 0 1 2 3 4 5 6\n\
         b c\n\
         0.2 0.4 0.6 0.8 1.0\n"
    );
}

/// What polar axes do not draw stops the program with a message, and never leaves it out.
#[test]
fn what_polar_axes_cannot_draw_says_so() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.PolarAxes()
    ax.set_xlabel(\"angle\")
    ax.savefig(\"a.svg\")
";
    let directory = package("plotting-polar-refused", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(&directory)
        .output()
        .unwrap();
    assert!(!ran.status.success());
    let message = stderr(&ran);
    let wanted = "polar axes have no labels beside them yet: use set_title or text";
    assert!(message.contains(wanted), "{message}");
}

/// The examples of the page on polar plots build, run and write their pictures.
#[test]
fn the_examples_of_the_polar_page_run() {
    let page = include_str!("../../../../docs/reference/plot-polar.md");
    let pictures = ["dipole.svg", "wind.png", "mirror.png"];
    let programs: Vec<&str> = page
        .split("```python\n")
        .skip(1)
        .filter_map(|rest| rest.split("```").next())
        .collect();
    assert_eq!(programs.len(), pictures.len());
    for (program, picture) in programs.iter().zip(pictures) {
        let directory = package(
            &format!("plotting-polar-{picture}"),
            &[("main.byn", program)],
        )
        .unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable)
            .current_dir(&directory)
            .output()
            .unwrap();
        assert_eq!(stderr(&ran), "", "{picture}");
        assert!(directory.join(picture).exists(), "{picture}");
    }
}

/// The whole numbers in `line`.
fn numbers(line: &str) -> Vec<i32> {
    line.split([' ', ';'])
        .filter_map(|word| word.parse().ok())
        .collect()
}
