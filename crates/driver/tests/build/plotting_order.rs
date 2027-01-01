//! What is drawn over what: `zorder` and `set_axisbelow` of `byplot` (roadmap 3.15.52 and
//! 3.15.62, decision 0046), built and run. The places in the order are matplotlib 3.11.2's.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::{Command, Output};

/// Builds and runs the `main` whose lines are `body`, as the package `name`. `order(ax)` prints the
/// colors of the SVG file of `ax` in the order drawn, each once, from `names`, and `image` and
/// `grid` at the first of each.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, body: &str) -> io::Result<Output> {
    let program = format!(
        r##"import byplot as plt


def order(ax: plt.Axes) -> Raises[None, OSError | ValueError]:
    ax.savefig("a.svg")
    ax.savefig("a.png")
    ax.savefig("a.pdf")
    marks = ["#ff0000", "#00ff00", "#0000ff", "#ffff00", "#ff00ff", "#00ffff", "#b0b0b0", "<image"]
    names = ["red", "lime", "blue", "yellow", "magenta", "cyan", "grid", "image"]
    found: list[str] = []
    with open("a.svg") as file:
        for line in file.read().split("\n"):
            for k in range(len(marks)):
                if marks[k] in line and names[k] not in found:
                    found.append(names[k].copy())
            if ">over<" in line:
                found.append("text")
            if "#000000" in line and "<rect" in line:
                found.append("box")
    print(" ".join(found))


def main() -> Raises[None, OSError | ValueError]:
    x = Array([1.0, 2.0, 3.0])
    z = Array([[1.0, 2.0], [3.0, 4.0]])
{body}"##
    );
    let directory = package(name, &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Command::new(&executable).current_dir(&directory).output()
}

/// Without `zorder` things are drawn by kind, and with it from the lowest number to the highest:
/// under images, between kinds, over the box, over text and over the legend.
#[test]
fn what_has_a_higher_place_is_drawn_later() {
    let body = r#"    ax = plt.axes()
    ax.plot(x, x, color="red")
    ax.scatter(x, x, color="lime")
    ax.bar(x, x, color="blue")
    ax.imshow(z, aspect="auto")
    ax.text(1.0, 1.0, "over")
    ax.grid()
    order(ax)
    ax = plt.axes()
    ax.plot(x, x, color="red", zorder=-1)
    ax.scatter(x, x, color="lime", zorder=2.5)
    ax.bar(x, x, color="blue", zorder=2.6)
    ax.imshow(z, aspect="auto", zorder=2)
    ax.hlines(x, 0.0, 1.0, colors="yellow", zorder=4)
    ax.fill_between(x, x, color="magenta", zorder=0.5)
    ax.barh(x, x, color="cyan", zorder=1.7)
    ax.text(1.0, 1.0, "over")
    ax.grid()
    order(ax)
    ax = plt.axes()
    ax.errorbar(x, x, yerr=0.5, color="red", zorder=0.1)
    ax.axvline(1.0, color="lime", zorder=0.3)
    ax.axhline(1.0, color="blue", zorder=0.2)
    ax.axvspan(1.0, 2.0, color="yellow", zorder=6)
    ax.axhspan(1.0, 2.0, color="magenta", zorder=5.5)
    ax.step(x, x, color="cyan", zorder=-2)
    order(ax)
    ax = plt.axes()
    ax.contour(z, colors="red", zorder=0.4)
    ax.pcolormesh(z, zorder=0.6)
    ax.hist(x, bins=2, color="blue", zorder=0.5)
    ax.hist(x, bins=2, color="lime", histtype="step")
    ax.scatter(x, x, s=Array([10.0, 20.0, 30.0]), color="yellow", zorder=0.2)
    ax.grid()
    order(ax)
"#;
    let ran = run("plotting-order", body).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "image lime blue grid red box text\n\
red magenta grid cyan image lime box blue text yellow\n\
cyan red blue lime box magenta yellow\n\
yellow red blue image grid lime box\n"
    );
}

/// Texts, notes, fields of arrows, streamlines, boxes and patches go under and over the others too,
/// each from its place in matplotlib's order, with the lines inside a box over the box.
#[test]
fn texts_arrows_and_boxes_take_a_place() {
    let body = r##"    ax = plt.axes()
    ax.plot(x, x, color="red")
    ax.text(1.0, 1.0, "over", zorder=1)
    ax.add_patch(plt.Circle((2.0, 2.0), 0.5, color="lime", zorder=3))
    ax.add_patch(plt.Rectangle((2.0, 2.0), 0.5, 0.5, color="blue"))
    ax.quiver(x, x, x, x, color="yellow", zorder=2.2)
    order(ax)
    ax = plt.axes()
    ax.plot(x, x, color="red")
    ax.annotate("over", (1.0, 1.0), zorder=0)
    ax.quiver(x, x, x, x, color="yellow")
    ax.streamplot(x, x, Array.fill((3, 3), 1.0), Array.fill((3, 3), 1.0), color="lime", zorder=0.5)
    ax.add_patch(plt.Polygon(Array([[1.0, 1.0], [2.0, 1.0], [2.0, 3.0]]), color="blue", zorder=9))
    ax.add_patch(plt.Ellipse((2.0, 2.0), 1.0, 0.5, color="cyan", zorder=-1))
    order(ax)
    ax = plt.axes()
    ax.axhspan(1.0, 2.0, color="red")
    ax.boxplot([x], patch_artist=True, zorder=0.95)
    ax.text(1.0, 1.0, "over", bbox=plt.FancyBboxPatch(facecolor="lime"), zorder=0.2)
    ax.savefig("a.svg")
    with open("a.svg") as file:
        drawing = file.read()
        box, line = drawing.index("#1f77b4"), drawing.index("#ff7f0e")
        note, area = drawing.index(">over<"), drawing.index("#ff0000")
        print(note < box, box < area, area < line)
"##;
    let ran = run("plotting-order-of-texts", body).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "blue text red yellow box lime\ncyan text lime yellow red box blue\nTrue True True\n"
    );
}

/// `set_axisbelow` moves the grid under the bars, over the lines or back between them.
#[test]
fn the_grid_goes_under_or_over() {
    let body = r#"    ax = plt.axes()
    ax.plot(x, x, color="red")
    ax.bar(x, x, color="blue")
    ax.grid()
    ax.set_axisbelow(True)
    order(ax)
    ax.set_axisbelow(False)
    order(ax)
    ax.set_axisbelow("line")
    order(ax)
    ax.set_axisbelow("under")
"#;
    let ran = run("plotting-axisbelow", body).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "grid blue red box\nblue red grid box\nblue grid red box\n"
    );
    let report = panic_report(&ran);
    let message = "set_axisbelow takes True, False or 'line', not 'under'";
    assert!(report.contains(message), "{report}");
}
