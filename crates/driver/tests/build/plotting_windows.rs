//! Figures in windows (roadmap 4.6.9.1, decision 0046): `show` on a screen of the test's own,
//! moved, enlarged and saved with the mouse, the toolbar and the keys.
//!
//! The axes keep what the person did, so each program prints their limits after its window closed.
//! In a window of 640 by 480 the box of the axes reaches from 80 to 576 across and from 57.6 to
//! 427.2 down, as in a PNG file.

use super::window::Screen;
use super::{Scratch, baryon_build, error_report, package, stderr};
use std::io::{self, BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// What a person does in one window, as lines of words for `xdotool`.
type Acts<'a> = &'a [&'a str];

/// Builds `main` as the package `name` and checks that without a screen its first `show` says to
/// save the figure, except on a Mac, which always has a screen. Gives the package and the program.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn build(name: &str, main: &str) -> io::Result<(Scratch, PathBuf)> {
    let directory = package(name, &[("main.byn", main)])?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    if !cfg!(target_os = "macos") {
        let output = Command::new(&program).env_remove("DISPLAY").output()?;
        let error = error_report(&output);
        assert!(
            error.starts_with("error: OSError: no window: th"),
            "{error}"
        );
        let advice = "; `savefig(\"plot.png\")` writes the figure to a file instead\n";
        assert!(error.ends_with(advice), "{error}");
    }
    Ok((directory, program))
}

/// Builds and runs `main` as the package `name` on a screen of its own, doing `acts[k]` in its
/// window number `k`, which they close. The program prints one line after each, and this gives
/// them, or `None` on a machine without a screen.
///
/// # Errors
///
/// Fails when the package cannot be written or a program cannot be run.
fn show(name: &str, main: &str, acts: &[Acts]) -> io::Result<Option<String>> {
    let (directory, program) = build(name, main)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(None);
    };
    let mut running = Command::new(&program)
        .current_dir(&directory)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut printed = String::new();
    if let Some(output) = running.stdout.take() {
        let mut lines = BufReader::new(output);
        for window in acts {
            screen.act("search --sync --onlyvisible --name Figure windowfocus --sync")?;
            for act in *window {
                screen.act(act)?;
            }
            // The next window has the same name, and is there only after this line.
            lines.read_line(&mut printed)?;
        }
    }
    let output = running.wait_with_output()?;
    assert_eq!(stderr(&output), "");
    Ok(Some(printed))
}

/// Eight windows of the same axes, x from 0 to 10 and y from 0 to 1, and the limits that each left
/// them with.
const ONE_PLOT: &str = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    for _ in range(8):
        ax = plt.axes()
        ax.plot([0.0, 10.0], [0.0, 1.0])
        ax.set_xlim(0.0, 10.0)
        ax.set_ylim(0.0, 1.0)
        ax.show()
        left, right = ax.get_xlim()
        bottom, top = ax.get_ylim()
        print(f"{left:.3f} {right:.3f} {bottom:.3f} {top:.3f}", flush=True)
"#;

/// The mouse moves a plot, enlarges a box of it, or the place under its wheel, and home, back and
/// forward go through the limits it had. A quarter of the box is 124 pixels across, a tenth 37
/// down. The limits after the first two and the last are matplotlib's 3.11.2 for the same pixels.
#[test]
fn the_mouse_moves_and_enlarges_a_plot() {
    let pan = "mousemove 200 200 mousedown 1 mousemove 260 237 mousemove 324 237 mouseup 1";
    let acts: [Acts; 8] = [
        &["key p", pan, "key q"],
        &["key o mousemove 204 150 mousedown 1 mousemove 452 335 mouseup 1 key q"],
        &[
            "key o keydown x mousemove 204 150 mousedown 1 mousemove 452 300 mouseup 1 keyup x",
            "key q",
        ],
        &["mousemove 328 242 click 4 key q"],
        &["mousemove 80 427 click 4 click 4 click 5 key q"],
        &["key p", pan, "key h key q"],
        &["key p", pan, "key h key Left key Left key Right key q"],
        &["key p mousemove 328 242 mousedown 3 mousemove 378 242 mouseup 3 key ctrl+w"],
    ];
    if let Some(printed) = show("plotting-window", ONE_PLOT, &acts).unwrap() {
        let expected = "-2.500 7.500 0.100 1.100\n\
                        2.500 7.500 0.249 0.750\n\
                        2.500 7.500 0.000 1.000\n\
                        0.750 9.250 0.075 0.925\n\
                        0.000 8.500 0.000 0.850\n\
                        0.000 10.000 0.000 1.000\n\
                        -2.500 7.500 0.100 1.100\n\
                        1.036 8.964 0.000 1.000\n";
        assert_eq!(printed, expected);
    }
}

/// A plot whose x axis becomes logarithmic, two plots that share x, the first with a second axis,
/// and two figures at once.
const SEVERAL_PLOTS: &str = r#"
import byplot as plt
from images import Image


def told(ax: plt.Axes) -> str:
    left, right = ax.get_xlim()
    bottom, top = ax.get_ylim()
    return f"{left:.3f} {right:.3f} {bottom:.3f} {top:.3f}"


def same(one: str, other: str) -> Raises[bool, OSError]:
    first = Array.fromfile(one, u8)
    second = Array.fromfile(other, u8)
    return len(first) == len(second) and (first == second).all()


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot([1.0, 100.0], [1.0, 100.0])
    ax.set_xlim(1.0, 100.0)
    ax.set_ylim(1.0, 100.0)
    ax.show()
    ax.savefig("after.png")
    size = Image.open("Figure_1.png").size
    print(told(ax), size, same("Figure_1.png", "after.png"), flush=True)

    fig = plt.subplots(2, 1, sharex=True, figsize=(4.0, 3.0))
    for k in range(2):
        fig.axes[k].plot([0.0, 10.0], [0.0, 1.0])
        fig.axes[k].set_ylim(0.0, 1.0)
        fig.axes[k].set_xlim(0.0, 10.0)
    right = plt.axes()
    right.plot([0.0, 10.0], [5.0, 7.0])
    right.set_ylim(5.0, 7.0)
    fig.axes[0].twinx(right)
    fig.show()
    links = [told(fig.axes[0]), told(fig.axes[1]), told(fig.axes[0]._twins[0])]
    print(" | ".join(links), "|", fig.figsize[0], fig.figsize[1], flush=True)

    first = plt.subplots(figsize=(3.0, 2.0))
    second = plt.subplots(figsize=(2.0, 2.0))
    first.axes[0].set_xlim(0.0, 10.0)
    second.axes[0].set_xlim(0.0, 10.0)
    figs = [first, second]
    plt.show(figs)
    print(told(figs[0].axes[0]), "|", told(figs[1].axes[0]), flush=True)
"#;

/// The keys change a scale, the grid and write a file that is the picture shown, which `savefig`
/// writes too afterwards; the toolbar has the same buttons; axes that share x move together, and a
/// second axis moves with its first; a window made wider gives the figure its size; and of two
/// windows each has its own plot.
#[test]
fn several_plots_move_as_they_are_linked() {
    let drag = "mousemove 100 80 mousedown 1 mousemove 177 80 mouseup 1";
    let acts: [Acts; 3] = [
        &[
            "mousemove 200 200 key k key p mousedown 1 mousemove 324 200 mouseup 1",
            "key g key s key q",
        ],
        &[
            "mousemove 212 316 click 1",
            drag,
            "search --name Figure windowsize 500 332",
            "mousemove 80 316 click 1 mousemove 130 316 click 1",
            "mousemove 256 80 click 4 key q",
        ],
        &[
            "search --sync --onlyvisible --name 2 windowfocus --sync",
            "mousemove 100 100 click 5 key q",
            "search --sync --onlyvisible --name 1 windowfocus --sync",
            "mousemove 212 216 click 1 mousemove 100 100 mousedown 1 mousemove 155 100 mouseup 1",
            "key q",
        ],
    ];
    if let Some(printed) = show("plotting-windows-linked", SEVERAL_PLOTS, &acts).unwrap() {
        let expected = "0.316 31.623 1.000 100.000 (640, 480) True\n\
                        -1.735 6.765 0.087 0.937 | -1.735 6.765 0.000 1.000 | \
                        -0.500 10.500 5.174 6.874 | 5.0 3.0\n\
                        -2.366 7.634 0.000 1.000 | -0.854 10.911 -0.089 1.087\n";
        assert_eq!(printed, expected);
    }
}
