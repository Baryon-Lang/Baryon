//! The notes under errors about plots written as matplotlib writes them: each names a line that
//! works (roadmap 3.15.83).

use driver::Session;

/// Checks a program whose `main` holds `lines` after an axes `ax`, `x`, `y` and a table `z`, and
/// returns every diagnostic, rendered and joined by blank lines.
fn check_plot(lines: &[&str]) -> String {
    let mut program = String::from(
        "import byplot as plt\n\n\ndef main():\n    x = Array.linspace(0.0, 1.0, 50)\n    \
         y = x * x\n    z = Array.zeros((8, 8))\n    ax = plt.axes()\n    \
         ax.pcolormesh(z)\n    ax.plot(x, y)\n",
    );
    for line in lines {
        program += "    ";
        program += line;
        program += "\n";
    }
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", &program) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Every line of matplotlib's that stops names what to write for it. The first list is what people
/// type, and the second the words of the note.
#[test]
fn each_matplotlib_line_that_stops_names_one_that_works() {
    let cases = [
        ("ax.plot(x, y, \"o\", mfc=\"none\")", "`markerfacecolor=`"),
        ("ax.plot(x, y, \"o\", mec=\"r\")", "`markeredgecolor=`"),
        ("ax.plot(x, y, \"o\", mew=2)", "`markeredgewidth=`"),
        (
            "ax.plot(x, y, \"r--\", x, y * 2.0, \"b-\")",
            "a call draws one line: write `ax.plot(...)` once for each pair of x and y",
        ),
        (
            "ax.stackplot(x, y, y * y, alpha=0.7)",
            "give the heights as one list: `ax.stackplot(x, [first.copy(), second.copy()])`",
        ),
        (
            "ax.bar([\"a\"], [1.0], hatch=\"/\")",
            "leave it out: `byplot` does not change that yet",
        ),
        (
            "ax.set_xscale(\"log\", base=2)",
            "its ticks can stand at any values: `ax.set_xticks([1, 2, 4, 8])`",
        ),
        ("ax.eventplot(x)", "`ax.vlines(times, 0.5, 1.5)`"),
        (
            "ax.spy(z)",
            "`ax.imshow(Array.where(matrix != 0.0, 1.0, 0.0), cmap=\"Greys\")`",
        ),
        ("ax.secondary_xaxis(\"top\")", "then `ax.twiny(top)`"),
        ("ax.secondary_yaxis(\"right\")", "then `ax.twinx(right)`"),
        ("plt.ecdf(x)", "then `ax.ecdf(...)`"),
        (
            "ax.broken_barh([(1, 2)], (0, 1))",
            "`ax.barh([1.0, 1.0], widths, left=starts)`",
        ),
        (
            "ax.barbs(x, y, x, y)",
            "`ax.quiver(x, y, u, v)` draws the wind as arrows",
        ),
        (
            "ax.psd(x)",
            "`freq, power = welch(x, fs=rate)`, then `ax.semilogy(freq, power)`",
        ),
        ("ax.specgram(x)", "then `ax.pcolormesh(time, freq, power)`"),
        (
            "ax.tricontourf(x, y, x)",
            "with `griddata` of `interpolate`, then `ax.contourf(x, y, z)`",
        ),
        (
            "ax.table(loc=\"bottom\")",
            "write each entry with `ax.text(x, y, words)`",
        ),
        (
            "ax.xaxis.set_ticklabels([\"a\", \"b\"])",
            "give the names with the ticks: `ax.set_xticks(places, names)`",
        ),
        (
            "ax.xaxis.set_visible(False)",
            "`ax.tick_params(axis=\"x\", bottom=False, labelbottom=False)`",
        ),
        (
            "ax.xaxis.tick_top()",
            "`ax.tick_params(top=True, bottom=False)` moves the ticks",
        ),
        ("ax.yaxis.grid(True)", "`ax.grid(axis=\"x\")`"),
        (
            "color = plt.get_cmap(\"viridis\")",
            "`ax.imshow(z, cmap=\"viridis\")`",
        ),
        (
            "plt.rcParams[\"font.size\"] = 14",
            "`ax.set_xlabel(\"time\", fontsize=14)`",
        ),
        (
            "plt.style.use(\"ggplot\")",
            "`byplot` has one style, matplotlib's default",
        ),
        (
            "ax.add_patch(plt.Polygon([(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]))",
            "`Array([(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)])`",
        ),
    ];
    for (line, note) in cases {
        let report = check_plot(&[line]);
        let words = report.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(words.contains(note), "{line}\n{report}");
    }
}

/// matplotlib's last line, `plt.show()`, says what to write, with the script's own name for its
/// plot.
#[test]
fn a_bare_show_names_the_plot() {
    let expected = r"
error: `plt.show` is missing the argument `figs`
  --> main.byn:11:5
   |
11 |     plt.show()
   |     ^^^^^^^^^^ missing arguments
   = note: no figure is the current one, so say which: `ax.show()`";
    let report = check_plot(&["plt.show()"]);
    assert!(report.starts_with(expected.trim_start()), "{report}");
    let figures = ["sky = plt.subplots(2, 1)", "star = plt.subplots()"];
    let report = check_plot(&[figures[0], "plt.show()"]);
    assert!(report.contains("which: `sky.show()`"), "{report}");
    let report = check_plot(&[figures[0], figures[1], "plt.show()"]);
    assert!(
        report.contains("which: `plt.show([sky, star])`"),
        "{report}"
    );
    let report = check_plot(&["ax.show(block=True)"]);
    assert!(report.contains("leave it out: `show` returns"), "{report}");
}

/// `[]` has no type of its own, and `set_xticks` takes numbers, dates or names, so the error shows
/// the empty list of numbers, once.
#[test]
fn no_ticks_are_an_empty_array() {
    let expected = r"
error: `set_xticks` cannot tell what type of ticks `[]` holds
  --> main.byn:11:19
   |
11 |     ax.set_xticks([])
   |                   ^^ the item type is unknown
   = note: an empty array leaves the ticks out: `ax.set_xticks(Array.zeros(0))`";
    assert_eq!(check_plot(&["ax.set_xticks([])"]), expected.trim_start());
}

/// A locator or a formatter that matplotlib has in another module than `pyplot` names that module.
#[test]
fn locators_and_formatters_say_where_they_are() {
    let cases = [
        (
            "ax.xaxis.set_minor_locator(plt.AutoMinorLocator(2))",
            "`from ticker import AutoMinorLocator`",
        ),
        (
            "ax.yaxis.set_major_formatter(plt.PercentFormatter())",
            "`from ticker import PercentFormatter`",
        ),
        (
            "ax.xaxis.set_major_locator(plt.MonthLocator())",
            "`from byplot.dates import MonthLocator`",
        ),
        (
            "ax.yaxis.set_major_formatter(plt.FuncFormatter(lambda v, pos: \"\"))",
            "a pattern such as `\"{x:.0f} km\"` writes every number the same way",
        ),
    ];
    for (line, note) in cases {
        let report = check_plot(&[line]);
        let words = report.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(words.contains(note), "{line}\n{report}");
    }
}

/// A function that names the ticks is refused with the two ways that do the same.
#[test]
fn a_function_for_the_labels_says_what_names_them() {
    let expected = r#"
error: `set_major_formatter` takes no function
  --> main.byn:11:34
   |
11 |     ax.xaxis.set_major_formatter(lambda v, pos: "a")
   |                                  ^^^^^^^^^^^^^^^^^^ a function
   = note: give the names with the ticks: `ax.set_xticks(places, LIST)`; a pattern such as `"{x:.0f} km"` writes every number the same way"#;
    let line = "ax.xaxis.set_major_formatter(lambda v, pos: \"a\")";
    let list = "[f\"{place:.0f} km\" for place in places]";
    let report = check_plot(&[line]).replace(list, "LIST");
    assert_eq!(report, expected.trim_start());
}

/// A list of pairs of numbers becomes the array of two columns a function wants: as it stands when
/// written out, and number by number when it has a name.
#[test]
fn a_list_of_pairs_says_how_it_becomes_an_array() {
    let expected = r"
error: `xy` has type `Array[f64, 2]`, found `list[tuple[f64, f64]]`
  --> main.byn:12:23
   |
12 |     one = plt.Polygon(corners)
   |                       ^^^^^^^ type `list[tuple[f64, f64]]`
   = note: an array is made from lists of numbers: `Array([[x, y] for x, y in corners])`

error: `xy` has type `Array[f64, 2]`, found `list[tuple[i64, i64]]`
  --> main.byn:14:23
   |
14 |     two = plt.Polygon(whole)
   |                       ^^^^^ type `list[tuple[i64, i64]]`
   = note: an array is made from lists of numbers: `Array([[f64(x), f64(y)] for x, y in whole])`

error: `xy` has type `Array[f64, 2]`, found `list[list[f64]]`
  --> main.byn:16:25
   |
16 |     three = plt.Polygon(rows)
   |                         ^^^^ type `list[list[f64]]`
   = note: an array is made from a list: `Array(rows)`";
    let report = check_plot(&[
        "corners = [(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]",
        "one = plt.Polygon(corners)",
        "whole = [(0, 0), (1, 0), (1, 1)]",
        "two = plt.Polygon(whole)",
        "rows = [[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]]",
        "three = plt.Polygon(rows)",
    ]);
    assert_eq!(report, expected.trim_start());
}

/// What the notes say to write passes the check.
#[test]
fn what_the_notes_say_passes_the_check() {
    let program = r#"
from interpolate import griddata
from signal import spectrogram, welch

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 1.0, 2048)
    y = x * x
    matrix = Array.zeros((8, 8))
    ax = plt.axes()
    ax.plot(x, y, "o", markerfacecolor="none", markeredgecolor="r", markeredgewidth=2.0)
    ax.stackplot(x, [x.copy(), y.copy()])
    ax.vlines([1.0, 2.0], 0.5, 1.5)
    ax.imshow(Array.where(matrix != 0.0, 1.0, 0.0), cmap="Greys")
    top = plt.axes()
    top.set_xlim(0.0, 2.0)
    ax.twiny(top)
    right = plt.axes()
    right.set_ylim(0.0, 2.0)
    ax.twinx(right)
    ax.hist(x, 200, density=True, cumulative=True, histtype="step")
    ax.barh([1.0, 1.0], [0.5, 0.5], left=[0.0, 2.0])
    ax.quiver(x, y, x, y)
    freq, power = welch(x, fs=100.0)
    ax.semilogy(freq, power)
    often, time, parts = spectrogram(x, 100.0, window="hann")
    ax.pcolormesh(time, often, parts)
    grid = Array.linspace(0.0, 1.0, 3)
    even_x = Array([[a for a in grid] for _ in range(3)])
    even_y = Array([[b for _ in range(3)] for b in grid])
    points = Array([[a, b] for a, b in zip(x, y)])
    values = griddata(points, y, (even_x.copy(), even_y.copy()))
    ax.contourf(even_x, even_y, values)
    ax.set_xlabel("time", fontsize=14)
    ax.set_xticks([1, 2, 4, 8])
    ax.set_xticks([1.0, 2.0], ["one", "two"])
    ax.set_yticks(Array.zeros(0))
    ax.scatter(x, y, c=y, cmap="viridis")
    ax.add_patch(plt.Polygon(Array([(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)])))
    whole = [(0, 0), (1, 0), (1, 1)]
    ax.add_patch(plt.Polygon(Array([[f64(a), f64(b)] for a, b in whole])))
    plt.subplots(1, 1, figsize=(8.0, 6.0)).savefig("plot.svg")
"#;
    let mut session = Session::new();
    let added = session.add_file("main.byn", program.trim_start());
    assert!(added.is_ok(), "{added:?}");
    let reports: Vec<String> = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect();
    assert!(reports.is_empty(), "{}", reports.join("\n\n"));
}
