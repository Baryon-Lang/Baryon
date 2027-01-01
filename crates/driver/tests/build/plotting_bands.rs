//! Filled contours through a scale of color (roadmap 3.15.67, decision 0046), built and run: their
//! levels, colors and colorbars are those of matplotlib 3.11.2.
//!
//! The reference file is in `tests/fixtures/plotting`, whose `README.md` says how it was made.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::{Command, Output};

/// What matplotlib 3.11.2 makes of the plots of `bands_follow_matplotlib`.
const BANDS: &str = include_str!("../fixtures/plotting/matplotlib_bands.txt");

/// Builds `program` as the package `name`, runs it there, and returns what it printed.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<Output> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Command::new(&executable).current_dir(&directory).output()
}

/// `contourf` chooses the levels matplotlib chooses, gives each band, and what lies past the last
/// ones, the same color, and its colorbar has the same ticks: with `norm="log"`, with `vmin` and
/// `vmax`, and through each scale of color, for levels of a program's own and chosen ones.
#[test]
fn bands_follow_matplotlib() -> io::Result<()> {
    let program = r##"
import byplot as plt
from math import exp, log10


def bands(ax: InOut[plt.Axes]) -> Raises[None, OSError]:
    print(" ".join([artist.color.removeprefix("#").lower() for artist in ax.artists]))
    ax.colorbar()
    shown = ax.images[0].copy()
    low, high = (shown.vmin, shown.vmax)
    parts: list[f64] = []
    for tick in ax._colorbars[0].ticks:
        place = log10(tick) if shown.log else tick
        parts.append(round((place - low) / (high - low), 3))
    print(parts)


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(-3.0, 3.0, 31)
    z = Array([[1000.0 * exp(-a * a - b * b) for a in x] for b in x])
    w = Array([[a * 20.0 * exp(-0.3 * (a * a + b * b)) + 3.0 for a in x] for b in x])
    some = Array([-10.0, -5.0, 0.0, 2.0, 4.0, 16.0])
    fig = plt.subplots(3, 4)
    fig.axes[0].contourf(x, x, z, norm="log")
    fig.axes[1].contourf(x, x, z, 4, norm="log")
    decades = [0.1, 1, 3, 30, 100, 1000]
    fig.axes[2].contourf(x, x, z, decades, cmap="inferno", norm="log", extend="min")
    fig.axes[3].contourf(x, x, z, [1, 10, 100], norm="log", vmin=0.1, vmax=1000, extend="both")
    fig.axes[4].contourf(x, x, w, some, vmin=-5, vmax=10)
    fig.axes[5].contourf(x, x, w, 12, cmap="RdBu_r", norm=plt.TwoSlopeNorm(0))
    fig.axes[6].contourf(x, x, w, cmap="RdBu_r", norm=plt.CenteredNorm(), extend="both")
    fig.axes[7].contourf(x, x, w, some, norm=plt.CenteredNorm(2, 9), extend="max")
    fig.axes[8].contourf(x, x, w, 20, norm=plt.BoundaryNorm([-15, 0, 5, 20], 256))
    fig.axes[9].contourf(x, x, z, [0, 1, 10, 100, 1000], norm=plt.PowerNorm(0.5))
    sign = plt.SymLogNorm(1, vmin=-20, vmax=20)
    fig.axes[10].contourf(x, x, w, [-10, -1, 0, 1, 10], norm=sign)
    for k in range(11):
        bands(fig.axes[k])
    fig.savefig("plot.svg")
"##;
    let ran = run("plot-bands", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), BANDS);
    Ok(())
}

/// Every form of `contourf` takes a scale: 1-D axes or a grid or neither, and levels left out, in
/// an array or a list, or a number of them. The same plot has the same bands in each form.
#[test]
fn every_form_takes_a_scale() -> io::Result<()> {
    let program = r#"
import byplot as plt


def colors(ax: plt.Axes) -> str:
    return " ".join([artist.color.copy() for artist in ax.artists])


def main():
    x = Array([0.0, 1.0, 2.0])
    X, Y = Array.meshgrid(x, x)
    z = Array([[1.0, 4.0, 9.0], [3.0, 20.0, 50.0], [8.0, 60.0, 99.0]])
    steps = Array([1.0, 5.0, 25.0, 100.0])
    fig = plt.subplots(6, 2)
    fig.axes[0].contourf(x, x, z, steps, norm="log")
    fig.axes[1].contourf(X, Y, z, steps, norm="log")
    fig.axes[2].contourf(z, steps, norm="log")
    fig.axes[3].contourf(z, [1, 5, 25, 100], norm="log")
    fig.axes[4].contourf(x, x, z, steps, norm=plt.PowerNorm(0.5))
    fig.axes[5].contourf(X, Y, z, steps, norm=plt.PowerNorm(0.5))
    fig.axes[6].contourf(z, steps, norm=plt.PowerNorm(0.5))
    fig.axes[7].contourf(z, [1, 5, 25, 100], norm=plt.PowerNorm(0.5))
    for k in range(1, 4):
        assert colors(fig.axes[k]) == colors(fig.axes[0])
        assert colors(fig.axes[k + 4]) == colors(fig.axes[4])
    assert colors(fig.axes[4]) != colors(fig.axes[0])
    fig.axes[8].contourf(X, Y, z, 3, norm=plt.PowerNorm(0.5))
    fig.axes[9].contourf(z, 3, norm=plt.PowerNorm(0.5))
    assert colors(fig.axes[8]) == colors(fig.axes[9])
    fig.axes[10].contourf(z, 3)
    fig.axes[11].contourf(x, x, z, 3)
    assert colors(fig.axes[10]) == colors(fig.axes[11])
    print(len(fig.axes[8].artists), len(fig.axes[10].artists))
"#;
    let ran = run("plot-bands-forms", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(())
}

/// Values at or below 0 have no logarithm: as data they stay clear, and as levels, or as all
/// of the data, they stop the program with what is wrong.
#[test]
fn logarithms_need_values_above_zero() -> io::Result<()> {
    let clear = r#"
import byplot as plt


def main():
    ax = plt.axes()
    ax.contourf(Array([[-1.0, 0.0, 1.0], [-5.0, 1.0, 10.0], [1.0, 10.0, 100.0]]), norm="log")
    for artist in ax.artists:
        print(len(artist.x) > 0)
"#;
    let ran = run("plot-bands-clear", clear)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "True\nTrue\nTrue\nFalse\n"
    );
    let cases = [
        (
            "plot-bands-zero",
            "contourf(Array([[1.0, 2.0], [3.0, 4.0]]), [0, 1, 10], norm=\"log\")",
            "contourf with norm='log' needs levels above 0",
        ),
        (
            "plot-bands-below",
            "contourf(Array([[-1.0, -2.0], [-3.0, 0.0]]), norm=\"log\")",
            "Data cannot be log-scaled because all values are <= 0.",
        ),
    ];
    for (name, call, message) in cases {
        let program = format!("import byplot as plt\n\n\ndef main():\n    plt.axes().{call}\n");
        let ran = run(name, &program)?;
        assert_eq!(ran.status.code(), Some(101), "{name}");
        assert!(stderr(&ran).contains(message), "{name}: {}", stderr(&ran));
    }
    Ok(())
}

/// Two bands meet without a line of the page between them: bands of one color are one area in a PNG
/// file. What equals the first level belongs to what lies below where `extend` draws that, and
/// is not colored twice.
#[test]
fn bands_meet_without_a_pale_line() -> io::Result<()> {
    let program = r#"
import byplot as plt
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    z = Array([[f64(i) + 0.37 * f64(j) for j in range(9)] for i in range(9)])
    ax = plt.axes()
    ax.contourf(z, 12, norm=plt.BoundaryNorm([-100, 100], 256))
    ax.savefig("plot.png")
    picture = Image.open("plot.png").convert("RGB")
    width, height = picture.size
    first = picture.getpixel((width // 2, height // 2))
    others = 0
    for y in range(height // 4, height * 3 // 4):
        for x in range(width // 4, width * 3 // 4):
            if picture.getpixel((x, y)) != first:
                others += 1
    print(len(ax.artists), others)

    ax = plt.axes()
    level = Array([[1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [3.0, 3.0, 3.0]])
    ax.contourf(level, [1, 2, 3], extend="min", alpha=0.5)
    ax.savefig("plot.png")
    print(Image.open("plot.png").convert("RGB").getpixel((width // 2, height * 3 // 4)))
"#;
    let ran = run("plot-bands-seams", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "11 0\n[162, 128, 170]\n"
    );
    Ok(())
}
