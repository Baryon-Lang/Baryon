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
    rendered(&program)
}

/// The rendered diagnostics of `program`.
fn rendered(program: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", program) {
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
            "ax.pie([1.0, 2.0], hatch=\"/\")",
            "leave it out: `byplot` does not change that yet",
        ),
        (
            "ax.set_xscale(\"log\", base=2)",
            "its ticks can stand at any values: `ax.set_xticks([1, 2, 4, 8])`",
        ),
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
    assert_notes(&cases);
}

/// Asserts that the error of each line of `cases` holds the words beside it.
///
/// # Panics
///
/// Panics when one does not.
fn assert_notes(cases: &[(&str, &str)]) {
    for (line, note) in cases {
        let report = check_plot(&[line]);
        let words = report.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(words.contains(note), "{line}\n{report}");
    }
}

/// The same for rarer lines: places, the looks of an axes, and the parts of a figure.
#[test]
fn rarer_matplotlib_lines_name_one_that_works() {
    let cases = [
        (
            "ax.spines.top.set_visible(False)",
            "one edge is `ax.spines[\"top\"]`, by its name in quotes",
        ),
        (
            "ax.spines[[\"top\", \"right\"]].set_visible(False)",
            "`for edge in [\"top\", \"right\"]:`, and in the loop `ax.spines[edge].set_visible(False)`",
        ),
        (
            "ax.get_xaxis().set_visible(False)",
            "`ax.xaxis` and `ax.yaxis`",
        ),
        (
            "ax.set_title(\"a\", loc=\"left\")",
            "`ax.text(0.0, 1.02, \"left\", fontsize=12, transform=ax.transAxes)`",
        ),
        (
            "ax.set_xlabel(\"a\", loc=\"right\")",
            "`ax.text(1.0, -0.12, \"time\", ha=\"right\", va=\"top\", transform=ax.transAxes)`",
        ),
        (
            "ax.axvspan(0.1, 0.2, transform=ax.transAxes)",
            "`text`, `plot` and `fill_between` take a `transform`",
        ),
        (
            "ax.add_patch(plt.Circle((0.5, 0.5), 0.1, transform=ax.transAxes))",
            "`text`, `plot` and `fill_between` take a `transform`",
        ),
        (
            "ax.arrow(0.0, 0.0, 1.0, 1.0)",
            "`ax.annotate(\"\", (x + dx, y + dy), (x, y), arrowprops=plt.FancyArrowPatch(arrowstyle=\"->\"))`",
        ),
        ("ax.hist(x, align=\"left\")", "`bins=edges - 0.5`"),
        (
            "ax.barh(x, y, align=\"center\")",
            "leave out `align=\"center\"`, which is what it does",
        ),
        (
            "ax.errorbar(x, y, 0.1, errorevery=2)",
            "`ax.errorbar(x[::5], y[::5], error[::5], fmt=\"none\")`",
        ),
        (
            "ax.tick_params(grid_color=\"r\")",
            "`ax.grid(color=\"0.8\", linestyle=\":\", alpha=0.5)`",
        ),
        (
            "ax.set_facecolor(\"r\")",
            "`ax.fill_between(Array([0.0, 1.0]), 0, 1, color=\"0.9\", zorder=-1, transform=ax.transAxes)`",
        ),
        ("ax.set_xbound(1.0, 2.0)", "`ax.set_xlim(low, high)`"),
        (
            "ax.relim()",
            "leave it out: the range shown follows all that is drawn",
        ),
        (
            "ax.locator_params(nbins=4)",
            "`ax.xaxis.set_major_locator(plt.MaxNLocator(4))`",
        ),
        (
            "ax.ticklabel_format(style=\"sci\")",
            "`ax.xaxis.set_major_formatter(\"{x:.1e}\")`",
        ),
        ("ax.acorr(x)", "`from signal import correlate`"),
        (
            "ax.magnitude_spectrum(x)",
            "`from fft import rfft, rfftfreq`",
        ),
    ];
    assert_notes(&cases);
}

/// The same for the lines about a figure and its parts.
#[test]
fn figure_lines_name_one_that_works() {
    let cases = [
        (
            "ax.set_position([0.1, 0.1, 0.5, 0.5])",
            "`fig.add_axes((left, bottom, width, height))`",
        ),
        (
            "plt.setp(ax, \"a\")",
            "`ax.tick_params(axis=\"x\", labelrotation=45)`",
        ),
        (
            "plt.Normalize(0.0, 1.0)",
            "`ax.imshow(data, vmin=0.0, vmax=1.0)`",
        ),
        (
            "plt.figtext(0.5, 0.5, \"a\")",
            "`fig.text(0.5, 0.02, \"May 2026\")`",
        ),
        (
            "plt.Line2D([0], [0], lw=4)",
            "write the name in full: `linewidth=`",
        ),
        (
            "plt.GridSpec(2, 2, figure=plt.figure())",
            "the grid belongs to the figure whose `add_subplot` takes its cells",
        ),
        (
            "plt.subplots(1, 2).legend()",
            "`fig.axes[0].legend(bbox_to_anchor=(1.02, 1.0), loc=\"upper left\")`",
        ),
        (
            "plt.subplots(1, 2).set_size_inches(5, 5)",
            "`plt.subplots(1, 2, figsize=(8.0, 4.0))`",
        ),
        (
            "plt.subplots(1, 2).canvas.draw()",
            "`fig.savefig(\"plot.png\")` draws the figure",
        ),
    ];
    assert_notes(&cases);
}

/// A day given to a method that takes numbers alone is told the number to write, and a number
/// chosen by a condition is accepted, as in 1.0.0.
#[test]
fn a_day_where_a_number_goes_names_the_number() {
    let number = "`float((day - date(1970, 1, 1)).days)`";
    let imports = "from datetime import date, datetime";
    let report = |line: &str| {
        let program = format!(
            "import byplot as plt\n{imports}\n\n\ndef main() -> Raises[None, ValueError]:\n    \
             up = True\n    day = date(2026, 1, 2)\n    ax = plt.axes()\n    {line}\n    \
             print(up, day)\n"
        );
        rendered(&program)
    };
    for line in [
        "ax.axvline(day)",
        "ax.axhspan(day, day)",
        "ax.set_xlim(day, day)",
        "ax.annotate(\"a\", (day, 1.0))",
    ] {
        let found = report(line);
        let words = found.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(words.contains(number), "{line}\n{found}");
    }
    let found = report("ax.axvline(datetime(2026, 1, 2))");
    assert!(found.contains(".total_seconds() / 86400.0`"), "{found}");
    let found = report("ax.step([day], Array([1.0]))");
    assert!(found.contains("drawstyle=\"steps-pre\""), "{found}");
    for line in [
        "ax.axvline(1 if up else 2)",
        "ax.axhspan(0, 1 if up else 2)",
        "ax.set_xlim(0, 1 if up else 2)",
        "ax.step(Array([1.0]), Array([1.0]), linewidth=1 if up else 2)",
    ] {
        let found = report(line);
        assert!(!found.contains("error"), "{line}\n{found}");
    }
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

/// matplotlib's modules of lines and patches are one import away.
#[test]
fn the_modules_of_lines_and_patches_name_what_byplot_has() {
    for import in [
        "from matplotlib.lines import Line2D",
        "import matplotlib.patches as mpatches",
    ] {
        let report = rendered(&format!("{import}\n\n\ndef main():\n    print(1)\n"));
        assert!(
            report.contains("then `plt.Line2D`, `plt.Patch`"),
            "{report}"
        );
    }
}

/// So is its grid.
#[test]
fn the_module_of_the_grid_names_what_byplot_has() {
    let report =
        rendered("from matplotlib.gridspec import GridSpec\n\n\ndef main():\n    print(1)\n");
    assert!(
        report.contains("then `gs = plt.GridSpec(2, 2)`"),
        "{report}"
    );
}
