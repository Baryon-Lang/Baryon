//! Values that are only limits, which `errorbar` of `byplot` draws with an arrow (roadmap 3.15.49,
//! decision 0046), built and run against what matplotlib 3.11.2 draws.

use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::io;
use std::process::{Command, Output};

/// Builds and runs the `main` whose lines are `body`, as the package `name`.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, body: &str) -> io::Result<(Output, Scratch)> {
    let program = format!(
        r"from datetime import date, datetime
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array([0.5, 1.0, 1.5, 2.0])
    y = Array([1.0, 0.7, 0.55, 0.42])
    up = Array([False, True, True, False])
    low = Array([False, False, True, True])
{body}"
    );
    let directory = package(name, &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    Ok((ran, directory))
}

/// The ends of the error bars in the picture `svg`, one line each, sorted: the mark as matplotlib
/// names it (8 to 11 are arrows left, right, up and down), its size, the width of its line, and how
/// far across and down it is.
fn ends(svg: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut lines = svg.lines();
    while let Some(line) = lines.next() {
        let Some((_, rest)) = line.split_once("\" d=\"") else {
            continue;
        };
        let path = rest.split('"').next().unwrap_or_default();
        let corners: Vec<f64> = path
            .split(['M', 'L', 'H', 'V', ' '])
            .filter_map(|number| number.parse().ok())
            .collect();
        let (mark, size) = match corners[..] {
            [across, _, tip, _, _, _] if tip != 0.0 => (if tip < 0.0 { "8" } else { "9" }, across),
            [across, _, _, tip, _, _] => (if tip < 0.0 { "10" } else { "11" }, across),
            [across, _, _] if path.contains('H') => ("_", across),
            [_, down, _] if path.contains('V') => ("|", down),
            _ => continue,
        };
        let size = 2.0
            * if mark == "8" || mark == "9" {
                corners[1]
            } else {
                size
            }
            .abs();
        let width = line.split("stroke-width=\"").nth(1).unwrap_or_default();
        let width = width.split('"').next().unwrap_or_default();
        for place in lines.next().unwrap_or_default().split(" x=\"").skip(1) {
            let place: Vec<&str> = place.split('"').collect();
            found.push(format!(
                "{mark} {size:.3} {width} {} {}",
                place[0], place[2]
            ));
        }
    }
    found.sort();
    found
}

/// Upper limits for all points, limits of both kinds at some of them beside plain bars with caps,
/// and limits across on an axis that is turned around: every arrow and cap has matplotlib's place,
/// direction, size and width.
#[test]
fn limits_end_in_arrows_where_matplotlib_draws_them() {
    let body = r#"    down = plt.axes()
    down.errorbar(x, y, yerr=0.1, uplims=True)
    down.savefig("down.svg")
    mixed = plt.axes()
    mixed.errorbar(
        x, y, yerr=0.2 * y, xerr=0.1 * x, uplims=up, lolims=low, xlolims=True, capsize=4,
        capthick=2, fmt="o",
    )
    mixed.savefig("mixed.svg")
    turned = plt.axes()
    turned.errorbar(x, y, xerr=0.2 * x, xuplims=up, xlolims=low)
    turned.invert_xaxis()
    turned.savefig("turned.svg")
    for name in ["png", "pdf"]:
        mixed.savefig("mixed." + name)
"#;
    let (ran, directory) = run("plotting-limits", body).unwrap();
    assert_eq!(stderr(&ran), "");
    let expected = include_str!("../fixtures/plotting/matplotlib_limits.txt");
    for name in ["down", "mixed", "turned"] {
        let svg = std::fs::read_to_string(directory.join(format!("{name}.svg"))).unwrap();
        let theirs: Vec<&str> = expected
            .lines()
            .filter_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
            .collect();
        assert_eq!(ends(&svg), theirs, "{name}");
    }
}

/// Every form of `errorbar` takes the limits: numbers, pairs of errors, dates, and an error across
/// alone. A limit has no bar on its other side.
#[test]
fn every_form_of_errorbar_takes_limits() {
    let body = r#"    ax = plt.axes()
    ax.errorbar(x, y, 0.1, uplims=up)
    ax.errorbar(x, y, 0.1, lolims=low)
    ax.errorbar(x, y, 0.1 * x, lolims=low)
    ax.errorbar(x, y, [0.1 * x, 0.2 * x], uplims=True)
    ax.errorbar(x, y, xerr=0.25, xlolims=True)
    ax.errorbar(x, y, 0.5, x, xuplims=True)
    ax.errorbar(x, y, xerr=x, xlolims=low)
    for k in [0, 2, 4, 6, 8, 10, 11, 13]:
        print(ax.artists[k].x[3:5], ax.artists[k].y[3:5], ax.artists[k].widths)
    days = [date(2026, 1, 1), date(2026, 1, 2), date(2026, 1, 3), date(2026, 1, 4)]
    moments = Array([datetime(2026, 1, day) for day in range(1, 5)])
    when = plt.axes()
    when.errorbar(days, y, 0.1, uplims=True, linestyle="none", marker="s")
    when.errorbar(moments, y, 0.1 * y, uplims=up)
    print(when.artists[0].widths, when.artists[2].widths)
    print(when.artists[1].marker, when.artists[1].linewidth)
"#;
    let (ran, _directory) = run("plotting-limit-forms", body).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
[1. 1.] [0.6 0.7] [0. 2. 2. 0.]
[1. 1.] [0.6 0.8] [0. 0. 1. 1.]
[1. 1.] [0.6 0.8] [0. 0. 1. 1.]
[1. 1.] [0.6 0.7] [2. 2. 2. 2.]
[1.   1.25] [0.7 0.7] [1. 1. 1. 1.]
[0. 1.] [0.7 0.7] [2. 2. 2. 2.]
[1. 1.] [0.2 1.2] []
[0. 2.] [0.7 0.7] [0. 0. 1. 1.]
[2. 2. 2. 2.] [0. 2. 2. 0.]
s 0.0
"
    );
}

/// The bars take `elinewidth`, or the line's `linewidth`, and the caps `capthick`; `marker` and
/// `linestyle` win over `fmt`, and a length that does not fit is named.
#[test]
fn bars_and_caps_have_widths_of_their_own() {
    let body = r#"    ax = plt.axes()
    ax.errorbar(x, y, 0.1, elinewidth=0.5, capthick=2.5, linewidth=3, capsize=2)
    ax.errorbar(x, y, 0.1, linewidth=3, fmt="o-", linestyle="None", marker="^")
    for artist in ax.artists:
        print(artist.linewidth, artist.edgewidth, artist.markersize, artist.marker)
    ax.errorbar(x, y, 0.1, uplims=Array([True]))
"#;
    let (ran, _directory) = run("plotting-bar-widths", body).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "0.5 2.5 4.0 _\n3.0 1.0 6.0 \n3.0 1.0 0.0 _\n0.0 1.0 6.0 ^\n"
    );
    let report = panic_report(&ran);
    let message = "errorbar needs True or False for each point: 4, not 1";
    assert!(report.contains(message), "{report}");
}
