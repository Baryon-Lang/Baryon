# Plotting

The `byplot` module draws plots with matplotlib's names and matplotlib's default look, written in
Baryon and saved as SVG files that any browser, VS Code or a LaTeX toolchain can show, as PNG
images, or as PDF pages ([decision 0046](../decisions/0046-plotting.md)). The `ticker` module
beside it places and labels the ticks, as `matplotlib.ticker` does. These two are the modules a
program imports.

`byplot` draws through smaller files of the standard library, named as matplotlib names its own.
They are internal, so a program's own `colors.byn` or `image.byn` is never hidden by them:

| Internal files | What they do |
| --- | --- |
| `colors`, `css_colors`, `cm`, `cm_linear` | Read color names; hold the CSS names; hold the colormaps, and those that run evenly between a few colors |
| `axes_base`, `artist`, `contour`, `contour_trace`, `contour_fill`, `transforms`, `axes_ranges` | Hold an axes's titles, ranges, scales and ticks; hold what it draws; find contour lines and bands; color the bands; find the ranges an axes shows |
| `axes_lines`, `axes_logs`, `axes_transforms`, `date_ticks` | Hold the methods that draw lines, and along logarithmic axes; say what a place is measured in; place and name the ticks of an axis of dates |
| `axes_areas` | Holds the methods that draw areas on their side, on one another and inside corners, outlines of steps, and lines without ends |
| `areas`, `hatch` | Paint areas with their edges; hold the patterns of `hatch=` |
| `axes_pies`, `axes_violins`, `axes_events` | Hold the methods that draw pies, violins, and marks at moments |
| `axes_ticks`, `spines`, `axes_points`, `axes_errors`, `error_limits` | Hold the methods that place and style ticks, the lines of the box, and those that draw markers and error bars |
| `axes_marks`, `axes_texts`, `axes_hist`, `hist_bars`, `axes_levels`, `axes_bars`, `axes_groups`, `bars`, `aspect` | Hold the methods that draw steps and bands, write text, draw histograms, with their heights and bars worked out, level bars, upright bars and stems, and bars in groups; draw bars that start anywhere; widen a range so units have one length |
| `axes_fields`, `axes_bands`, `axes_arrows`, `norms`, `symlog`, `symlog_ticks`, `axes_contours`, `axes_streams`, `contour_labels`, `insets`, `mesh`, `slanted`, `axes_hexagons`, `hexagons`, `quiver`, `quiver_key`, `streamplot`, `axes_extras` | Hold the methods that draw values over a plane and arrows; scale the colors, and lay an axis out on both sides of 0, and place its ticks; draw contour lines and streamlines; place the labels on those; frame what an inset shows; lay out a mesh's cells; count points in a honeycomb; work out arrows; follow a flow; list what only some programs draw |
| `figure`, `figure_grids`, `figure_places`, `gridspec`, `figure_overhangs`, `figure_bars`, `figure_links`, `constrained_layout`, `layout_margins`, `figure_saving`, `axes_draw`, `axes_layers`, `axes_role`, `axis`, `axis_sides`, `legend`, `legend_handles`, `image`, `colorbar` | Lay axes out in a figure; make a figure and its grid; say where in it each axes stands, by a `GridSpec` too; measure its labels; make room for a colorbar of them all; share ranges and size rows and columns; move the axes for their labels; size the lines of a grid by what its labels need; draw one axes and those attached to it; draw what it holds in order; say which is attached to which; draw an axis's ticks and numbers, choose its edge, draw a legend, make its entries, an image and a colorbar |
| `round_box` | Gives the outline of the box with round corners around a legend or a text |
| `backend_bases` | Lists the calls every renderer takes |
| `backend_svg`, `svg_shapes` | Writes the SVG file, with outlines as its path data |
| `backend_agg`, `line_points`, `raster`, `font`, `dejavu_sans`, `png` | Draw the PNG image: `line_points` leaves out the points of a line that do not show, `raster` turns shapes into pixels, `font` reads DejaVu Sans's outlines from `dejavu_sans`, and `png` writes the file |
| `backend_pdf`, `pdf_file` | Draw a PDF page and write it |

[The files under `byplot`](plotting-internals.md) lists what each of them holds.

This chapter covers what builds today, roadmap 3.15.1 to 3.15.11: line plots, scatter plots,
bars, histograms, error bars, filled areas, text, markers, legends, grid lines, images and
colorbars, contour plots, titles, axis labels, axis ranges, logarithmic axes, grids of plots, and
SVG, PNG and PDF output.

## A first plot

A damped oscillator's position and velocity over ten seconds:

```python
from math import cos, exp, sin
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    t = Array.linspace(0.0, 10.0, 200)
    x = exp(-0.2 * t) * cos(2.0 * t)
    v = exp(-0.2 * t) * sin(2.0 * t)
    ax = plt.axes()
    ax.plot(t, x, label="position")
    ax.plot(t, v, linestyle="--", label="velocity")
    ax.set_xlabel("time (s)")
    ax.set_ylabel("amplitude (m)")
    ax.set_title("Damped oscillator")
    ax.savefig("oscillator.svg")
```

`plt.axes()` makes an empty `Axes`: the rectangle the data are drawn in, with an x axis below it
and a y axis to its left. Each method changes the axes in place, and `savefig` writes a 6.4 by
4.8 inch figure holding them. The first line is drawn in matplotlib's blue and the second in its
orange, the first two colors of its `tab10` cycle; the ticks fall at 0, 2, 4, ... and at 0.25
steps, where matplotlib puts them, and negative labels use the minus sign `−`, as matplotlib's do.

### Several settings at once

`set` does in one call what `set_xlabel`, `set_xlim` and their like do one by one, and leaves alone
what it is not given:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot([1, 2, 3, 4], [3, 40, 500, 6000])
    ax.set(xlabel="generation", ylabel="neutrons", yscale="log", xlim=(0, 5), xticks=[1, 2, 3, 4])
    ax.savefig("neutrons.svg")
```

Ranges are pairs and ticks are lists. A size, a color, an `Array` of ticks or a date goes to the
method of its own, such as `ax.set_xlabel("generation", fontsize=12)`.

## Coming from matplotlib

A matplotlib script changes in these places:

| matplotlib | Baryon | Why |
| --- | --- | --- |
| `import matplotlib.pyplot as plt` | `import byplot as plt` | Libraries are named without their package, as `linalg` is for `numpy.linalg`, and Baryon's own names say `by` where Python's say `py` ([decision 0046](../decisions/0046-plotting.md)) |
| `fig, ax = plt.subplots()` | `ax = plt.axes()` | Baryon values have one owner, so `fig` and `ax` cannot share a figure: drawing on `ax` would not change `fig` |
| `fig.savefig("p.svg")` | `ax.savefig("p.svg")` | The axes are saved in a figure of their own |
| `fig, axs = plt.subplots(2, 2)`, `axs[1, 0].plot(t, x)` | `fig = plt.subplots(2, 2)`, `fig.axes[2].plot(t, x)` | The figure owns its axes, so they are reached through it, row by row, as matplotlib's `fig.axes` lists them |
| `ax = fig.add_subplot(212)`, `ax.plot(t, x)`, `fig.add_axes([0.6, 0.6, 0.3, 0.2])` | `fig.add_subplot(212)`, `fig.axes[-1].plot(t, x)`; `add_axes` the same | The axes added last are the last of `fig.axes` ([Axes of any size](plot-layout.md#axes-of-any-size)) |
| `ax.plot([1, 2, 3])`, `ax.plot(counts)` | The same | [Lists and whole numbers](#lists-and-whole-numbers) work where a plot takes them most; a `list[str]` as x names categories |
| `ax.plot(t, x, "r--", t, y, "bs")` | one `ax.plot` for each line | A call draws one line |
| `ax.plot(t, x, lw=2, c="r", ls=":", ms=3)`, `ax.scatter(x, y, c="r")` | `linewidth=2`, `color="r"`, `linestyle=":"`, `markersize=3` | Each argument has one name; `scatter`'s `c` is an array of values |
| `ax.hist(x, facecolor="g")`, `ax.axis([0, 6, 0, 20])` | `color="g"`; `ax.axis((0, 6, 0, 20))` | One name again; four limits are a tuple |
| `arrowprops=dict(...)` in `ax.annotate`, `bbox=dict(...)` | `arrowprops=plt.FancyArrowPatch(...)`, `bbox=plt.FancyBboxPatch(...)` | The keys are [arguments](plot-annotations.md), so a wrong one is a compile error |
| `ax.set_xlabel(r"$\lambda$ [$\mu$m]")` | The same | [Formulas](plot-formulas.md) are laid out as matplotlib lays them; `\mathbf` and a few others raise |
| `ax.errorbar(x, y, yerr=None)` | leave `yerr` out | An array argument that may be absent is an empty array by default |
| `ax.imshow(z, cmap=ListedColormap(table))` | `ax.imshow(z, cmap=table)` | The table of colors is the colormap |
| `ax.imshow(z, norm=LogNorm(1, 1000))` | `ax.imshow(z, norm="log", vmin=1, vmax=1000)` | matplotlib takes this form too |
| `im = ax.imshow(z)`, `fig.colorbar(im)` | `ax.imshow(z)`, `ax.colorbar()` | The colorbar belongs to the axes and shows its last image or `scatter` with `c` |
| `fig.colorbar(im, ax=fig.axes)` | `fig.colorbar()` | One bar for all the axes of the figure, of the last image on them |
| `top = ax.twiny()`, `right = ax.twinx()` | `top = plt.axes()`, draw on it, then `ax.twiny(top)`; the same for `ax.twinx(right)` | The second axes are given to the first, which then own them ([Second axes](plot-second-axes.md)) |
| `plt.tight_layout()` | `fig.tight_layout()` | The same: there is no hidden current figure |
| `plt.plot(t, x)`, `plt.savefig(...)` | not provided | These draw on a hidden current figure, a module-level variable, and Baryon has none: a parallel loop would race on it |

Everything else keeps matplotlib's names: the methods, their keyword arguments and the color and
line style names. A script that uses `plt.plot` fails to compile with the missing name, so a
moved script is never drawn wrong in silence.

The error names what to write instead wherever `byplot` has a way to the same plot: `ax.spy(matrix)`
is answered with the `imshow` that draws it, `mfc=` with `markerfacecolor=`, and the list of corners
of a `plt.Polygon` with the array it becomes. What there is no way to yet, such as the shadow of a
pie, says so.

## `Axes`

| Method | Does | matplotlib |
| --- | --- | --- |
| `ax.plot(x, y, fmt="", color="", linewidth=1.5, linestyle=None, marker="", markersize=6.0, label="", alpha=1.0, *, markerfacecolor="", markeredgecolor="", markeredgewidth=1.0, markevery=1, drawstyle="default", clip_on=True)` | Draws the points `(x[i], y[i])` joined by straight lines, with a marker at each when `marker` is given; [`fmt`](#short-forms) is a short form such as `"r--"`; `clip_on=False` draws past the edge of the axes too, as for the whole of a marker on it | `Axes.plot(x, y, ...)` |
| `ax.plot(1.0, 2.0, "ro")` | Marks one point | `Axes.plot` of two numbers |
| `ax.plot(y, ...)` | `plot` of `y` against 0, 1, 2 and so on | `Axes.plot(y, ...)` |
| `ax.loglog(x, y, ...)`, `ax.semilogx(x, y, ...)`, `ax.semilogy(x, y, ...)` | `plot` with both axes, x or y [logarithmic](#logarithmic-axes); they take `plot`'s arguments | `Axes.loglog`, `Axes.semilogx`, `Axes.semilogy` |
| `ax.scatter(x, y, s=36.0, color="", marker="o", label="", alpha=1.0)` | Draws a marker at each point; `s` is its area in points squared | `Axes.scatter` |
| `ax.scatter(x, y, c=values, cmap="viridis", vmin=None, vmax=None, *, norm="log", ...)` | Colors each marker [by its value](#markers-colored-by-a-value) | `Axes.scatter`, with an array as `c` |
| `ax.scatter(x, y, s=areas, edgecolors="k", linewidths=None, facecolors="", ...)` | Gives each marker [its own size](#sizes-and-edges), and all of them an edge of one color | `Axes.scatter` |
| `ax.bar(x, height, width=0.8, color="", label="", alpha=1.0, *, align="center", yerr=..., edgecolor="", linewidth=1.0)` | Draws a bar from 0 to `height[i]` centred on each `x[i]`, or [beginning there](plot-bars.md#where-a-bar-stands), with an edge when `edgecolor` is given and an [error bar](plot-bars.md#error-bars) of `yerr[i]`; `x` may be names, a list or a column of `str`, each written under its bar | `Axes.bar` |
| `ax.plot(x, y, ...)` and others with a `date` or a `datetime` as x, `fig.autofmt_xdate()` | Draws against [dates](plot-dates.md), which name the ticks | The same names |
| `ax.barh(y, width, ...)`, `ax.bar(x, height, ..., bottom=...)`, `ax.bar_label(bars)`, `ax.stem(x, y, ...)`, `ax.boxplot(x, ...)` | Draws [level bars, bars on top of others, numbers on bars, stems and boxes with whiskers](plot-bars.md) | The same names |
| `ax.pie(x, labels=[...], autopct="%.0f%%")`, `ax.violinplot(dataset, ...)` | Draws [shares of a circle, and the shape of samples](plot-pies.md) | The same names |
| `counts, edges = ax.hist(x, bins=10, color="", label="", density=False, alpha=1.0, *, histtype="bar", edgecolor="", linewidth=1.0, orientation="vertical", cumulative=False, weights=..., range=None, log=False, rwidth=None)` | Draws the histogram of `x` in `bins` equal bins, from its least to its largest element or over `range=(low, high)`, or between the edges `bins` holds when it is an array or a list, or in the bins that [a rule](statistics.md#bins-by-a-rule) such as `bins="auto"` chooses, and returns the counts, or with `density` the bars' heights that make their areas add up to 1, and the `bins + 1` edges. NaN elements are left out. `log=True` makes the axis of the counts logarithmic, and `rwidth=0.8` leaves a gap between the bars | `Axes.hist`, which also returns the bars |
| `heights, edges = ax.hist([a, b], bins=10, color=[], label=[], density=False, alpha=1.0, *, stacked=False, histtype="bar", weights=[], ...)` | Counts [several sets of data](#several-sets-in-one-histogram) in the same bins: a list of arrays, or the columns of an `Array[f64, 2]` | `Axes.hist` |
| `counts, xedges, yedges = ax.hist2d(x, y, bins=10, cmap="viridis", vmin=None, vmax=None, alpha=1.0, norm="linear")` | Draws how many points fall in each cell of a [grid of `bins` by `bins`](#points-counted-on-a-grid), or of `bins=(across, up)`, and returns [`stats.histogram2d`](statistics.md#histogram2d)'s counts and edges | `Axes.hist2d`, which also returns the image |
| `ax.errorbar(x, y, yerr=Array.zeros(0), xerr=Array.zeros(0), fmt="", *, color="", capsize=0.0, label="", ecolor="", alpha=1.0, markersize=6.0, markerfacecolor="", markeredgecolor="", markeredgewidth=None, linewidth=1.5, linestyle=None, marker="", elinewidth=None, capthick=1.0, lolims=False, uplims=False, xlolims=False, xuplims=False, errorevery=1)` | Draws the points with an error bar of `yerr[i]` up and down and `xerr[i]` left and right of each; an empty array draws no bars. `ecolor` colors the bars and caps, and `uplims` and its like draw [limits](#error-bars-filled-areas-and-text) as arrows. `errorevery=5` draws the bars of every fifth point | `Axes.errorbar`, with errors of the data's length |
| `ax.errorbar(x, y, yerr=[low, high], ...)`, `ax.errorbar(x, y, xerr=[left, right], ...)` | Errors that [differ on the two sides](#error-bars-filled-areas-and-text) of a point, as a list of two arrays or an `Array` of two rows | `Axes.errorbar`, with errors of shape `(2, N)` |
| `ax.errorbar(x, y, yerr, xerr=0.0, ...)` with numbers | The same error at every point; 0 draws no bars. Either may be a number beside an array for the other, or stand alone, as in `ax.errorbar(x, y, xerr=0.1)`. `x` and `y` may then be lists, and with `yerr` and `xerr` in lists of floats too | `Axes.errorbar`, with numbers |
| `ax.axhline(y=0.0, xmin=0.0, xmax=1.0, color="C0", linewidth=1.5, linestyle="-", label="", alpha=1.0)` | Draws a line across the axes at `y`, from `xmin` to `xmax` of its width | `Axes.axhline` |
| `ax.axvline(x=0.0, ymin=0.0, ymax=1.0, ...)` | Draws a line up the axes at `x`, from `ymin` to `ymax` of its height | `Axes.axvline` |
| `ax.fill_between(x, y1, y2=Array.zeros(0), color="", alpha=1.0, label="", where=..., *, step="", interpolate=False)` | Fills the area between the curves `y1` and `y2`, or down to 0 when `y2` is left out; `y2`, or both, may be a number, `where` chooses the parts to fill, and `step` `"pre"`, `"mid"` or `"post"` makes [level steps](plot-layout.md#areas-and-lines-without-ends) of the curves. `interpolate=True` fills up to where they cross | `Axes.fill_between` |
| `ax.step(x, y, ...)`, `ax.axvspan(xmin, xmax, ...)`, `ax.axhspan(ymin, ymax, ...)`, `ax.hlines(y, xmin, xmax, ...)`, `ax.vlines(x, ymin, ymax, ...)` | Draws [steps, bands and lines](plot-layout.md#steps-bands-and-lines) between two ends | The same names |
| `ax.eventplot(positions, *, colors="C0", lineoffsets=1.0, ...)` | Draws [a short line at each moment](plot-layout.md#marks-at-moments), in a row for each array | `Axes.eventplot` |
| `ax.axline(xy1, xy2)`, `ax.stairs(values, edges)`, `ax.ecdf(x)`, `ax.stackplot(x, y)`, `ax.fill_betweenx(y, x1, x2)`, `ax.fill(x, y)` | Draws [lines without ends, steps and areas](plot-layout.md#areas-and-lines-without-ends) | The same names |
| `ax.set_facecolor(color)`, `plt.axes(facecolor="")` | Colors the inside of the box beneath all that is drawn, as `"0.9"`; `"none"` leaves it clear | `Axes.set_facecolor`, `pyplot.axes` |
| `ax.text(x, y, s, fontsize=10.0, ha="left", va="baseline", color="k")` | Writes `s` at the data point `(x, y)`; a size below 1 is drawn at 1, and `"\n"` starts a new line; `rotation` turns it by degrees anticlockwise, `alpha` makes it see-through, as for a watermark, and `bbox` puts it [in a box](plot-annotations.md#boxes) | `Axes.text` |
| `ax.annotate(text, xy, xytext, arrowprops=plt.FancyArrowPatch("->"))` | Writes `text` at `xytext` with an [arrow](plot-annotations.md) to the point `xy` | `Axes.annotate` |
| `hatch="//"` of `bar`, `barh`, `hist`, `fill_between`, `fill_betweenx`, `fill`, `axvspan`, `axhspan` and the patches | Lays [a pattern](plot-patches.md#patterns) over the inside | The same name |
| `zorder=3` of these methods, `ax.set_axisbelow(True)` | Says [what is drawn over what](plot-layout.md#what-is-drawn-over-what) | The same names |
| `ax.add_patch(p)` | Draws the [patch](#patches) `p` in data coordinates | `Axes.add_patch` |
| `ax.contour(x, y, Z, levels=Array.zeros(0), colors="", cmap="viridis", linewidths=1.5, *, norm="linear", vmin=None, vmax=None, linestyles="", alpha=1.0)` | Draws the lines where the `Array[f64, 2]` `Z` crosses each level | `Axes.contour(x, y, Z, ...)` |
| `ax.contourf(x, y, Z, levels=Array.zeros(0), cmap="viridis", alpha=1.0)` | Fills the bands between neighbouring levels of `Z` | `Axes.contourf(x, y, Z, ...)` |
| `ax.pcolormesh(X, Y, C, cmap="viridis", vmin=None, vmax=None, alpha=1.0, norm="linear")` | Draws a [colored cell](plot-fields.md#cells) of any size for each element of `C` | `Axes.pcolormesh` |
| `ax.quiver(X, Y, U, V, ...)` | Draws an [arrow](plot-fields.md#arrows) at each point | `Axes.quiver` |
| `ax.quiverkey(Q, X, Y, U, label, ...)` | Draws an arrow that says [how long `U` is](plot-fields.md#arrows) | `Axes.quiverkey` |
| `ax.streamplot(x, y, u, v, ...)` | Draws the [lines a flow follows](plot-fields.md#streamlines) | `Axes.streamplot` |
| `ax.legend(loc="best", *, title="", ncols=1, frameon=True, fontsize=10.0, fancybox=True, framealpha=0.8, bbox_to_anchor=None, borderaxespad=0.5)` | Draws a legend of every labelled line, set of markers, set of bars, set of error bars and filled area | `Axes.legend` |
| `ax.legend(labels, loc="best", *, title="", ncols=1, ...)` | Names what is drawn so far, in the legend's order, by the `list[str]` `labels`, then draws the legend | `Axes.legend(labels)` |
| `ax.legend(handles, labels=[], loc="best", *, title="", ncols=1, ...)` | Draws a legend of the entries `handles`, made with `plt.Line2D` and `plt.Patch`, in place of what is drawn ([Legends](plot-layout.md#legends)) | `Axes.legend(handles=)` |
| `ax.grid(visible=True, *, which="major", axis="both", color="#b0b0b0", linestyle="-", linewidth=0.8, alpha=1.0)` | Draws lines across the axes at every tick, or stops drawing them; `axis="x"` or `"y"` for the ticks of one axis, and `which="minor"` or `"both"` for the [minor ticks](plot-layout.md#ticks) | `Axes.grid` |
| `ax.imshow(X, cmap="viridis", vmin=None, vmax=None, origin="upper", aspect="equal", extent=None, alpha=1.0, norm="linear", *, interpolation="auto")` | Draws the `Array[f64, 2]` `X`, or one of `f32`, `u8`, `i16`, `u16`, `i32` or `i64`, as an image, one colored cell per element; `cmap` is a name or a table of colors, and [`norm="log"`](plot-fields.md#logarithmic-colors) spreads them over the logarithms, and [other scales](plot-fields.md#other-scales-of-color) show both signs or small values | `Axes.imshow` |
| `ax.imshow(X, *, origin="upper", aspect="equal", extent=None, alpha=1.0, interpolation="auto")` | Draws an `Array[u8, 3]` or `Array[f64, 3]` as a [picture with its own colors](#pictures-with-their-own-colors) | `Axes.imshow` of an RGB or RGBA array |
| `ax.colorbar(label="", ticks=Array.zeros(0), ticklabels=[], *, extend="", orientation="vertical", fraction=0.15, shrink=1.0, aspect=20.0, pad=None, format="")` | Draws a colorbar of the last image, `hist2d`, `pcolormesh`, `contourf`, or `scatter` or `quiver` with `c` on the right of the axes, or [under them](#colorbars), with ticks at `ticks` named by `ticklabels` when they are given | `Figure.colorbar(im, ax=ax, label=..., ticks=...)`, then `cbar.ax.set_yticklabels` |
| `ax.set_title(label, fontsize=12.0)` | Sets the title, centred above the axes | `Axes.set_title` |
| `ax.set_xlabel(xlabel, *, fontsize=10.0, color="k", labelpad=4.0)`, `ax.set_ylabel(...)` | Sets the label under the x axis, or left of the y axis, `labelpad` points from the numbers | `Axes.set_xlabel`, `Axes.set_ylabel` |
| `ax.set(title=..., xlabel=..., ylabel=..., xlim=..., ylim=..., xscale=..., yscale=..., xticks=..., xticklabels=..., yticks=..., yticklabels=..., aspect=...)` | Sets [several of these](#several-settings-at-once) in one call | `Axes.set` |
| `ax.set_xlim(left=None, right=None)`, `ax.set_ylim(bottom=None, top=None)` | Fixes the range shown; a first value larger than the second turns the axis around, and an end left out [stays where it is](#ranges-and-ticks) | `Axes.set_xlim`, `Axes.set_ylim` |
| `ax.margins(m)`, `ax.margins(mx, my)`, `ax.margins(*, x=None, y=None)`, `ax.set_xmargin(m)`, `ax.set_ymargin(m)` | Sets the part of the data's range left free on each side of it, 0.05 unless set | The same names |
| `left, right = ax.get_xlim()`, `bottom, top = ax.get_ylim()` | The range shown now, as for a line from edge to edge. It follows what is drawn later, unless the range is fixed | `Axes.get_xlim`, `Axes.get_ylim` |
| `ax.invert_xaxis()`, `ax.invert_yaxis()` | Turns the axis around, so x grows to the left or y downwards, as a [colour-magnitude diagram](#turning-an-axis-around) is drawn; the range goes on following the data | `Axes.invert_xaxis`, `Axes.invert_yaxis` |
| `ax.axis((xmin, xmax, ymin, ymax))` | Fixes both ranges in one call | `Axes.axis` |
| `ax.axis("equal")`, `ax.axis("off")`, `ax.set_aspect(aspect, adjustable="box")` | Gives x and y [units of one length](plot-layout.md#units-of-one-length), or hides the box | `Axes.axis`, `Axes.set_aspect` |
| `ax.tick_params(axis="both", *, which="major", direction="", ...)`, `ax.minorticks_on()` | Points the ticks inwards, puts them on every edge, leaves out the numbers, colors, sizes or turns them, or adds [minor ticks](plot-layout.md#ticks) | `Axes.tick_params`, `Axes.minorticks_on` |
| `ax.set_xticks(ticks, labels=[])`, `ax.set_yticks(ticks, labels=[])` | Puts an axis's ticks at the given values, none for an empty array, named by `labels`, a list or an array of text, or by their numbers; the range widens to hold them | `Axes.set_xticks`, `Axes.set_yticks` |
| `ax.set_xscale(value, *, linthresh=2.0, linscale=1.0)`, `ax.set_yscale(value, ...)` | Lays an axis out evenly, `"linear"`, by the logarithm of the value, `"log"`, or by [logarithms on both sides of 0](#logarithms-on-both-sides-of-0), `"symlog"` | `Axes.set_xscale`, `Axes.set_yscale` |
| `ax.twiny(top)`, `ax.twinx(right)` | Draws the axes `top` or `right` over these, with an x axis of their own [along the top](plot-second-axes.md) or a y axis of their own along the right | `top = Axes.twiny()`, `right = Axes.twinx()` |
| `fig.suptitle(t, fontsize=12.0, *, x=0.5, y=0.98)` | Sets the title of a [grid of plots](#grids-of-plots), centred at the top of the figure | `Figure.suptitle` |
| `fig.text(x, y, s, ...)` | Writes `s` at a [part of the figure](plot-annotations.md#where-a-place-is) | `Figure.text` |
| `fig.supxlabel(t, fontsize=12.0, *, x=0.5, y=0.01)`, `fig.supylabel(t, fontsize=12.0, *, x=0.02, y=0.5)` | Sets one label for all the x axes of a grid of plots, or for all its y axes | The same names |
| `fig.colorbar(label="", ticks=Array.zeros(0), ticklabels=[], *, extend="", orientation="vertical", fraction=0.15, shrink=1.0, aspect=20.0, pad=None, format="")` | Draws [one colorbar for all the axes](#colorbars) of a grid of plots, of the last image on them | `Figure.colorbar(im, ax=fig.axes)` |
| `ax.savefig(fname, dpi=100.0, *, bbox_inches=None, pad_inches=0.1, transparent=False)` | Writes a figure holding the axes; the extension picks the format, `.svg`, [`.png`](plot-files.md#png-files) or [`.pdf`](plot-files.md#pdf-files), and `dpi` a PNG's dots an inch; [`bbox_inches="tight"`](plot-files.md#the-page) cuts the page to the plot | `Figure.savefig` |

A `\n` in a title, a label, a name at a tick or a text starts a new line, as in matplotlib.

`x` and `y` are `Array[f64, 1]`s of the same length; `plot` copies them, so they can change
afterwards.

### Lists and whole numbers

These forms take data as matplotlib does, and draw what the same call with arrays of `f64` draws:

| Method | Also takes |
| --- | --- |
| `plot` | Two lists, one list, one `Array[i64, 1]`, or an `Array[i64, 1]` as `x`, as `y` or as both |
| `loglog`, `semilogx`, `semilogy`, `fill` | Two lists |
| `scatter` | Two lists, an `Array[i64, 1]` as `x`, as `y` or as both, or one point: `ax.scatter(0, 0)` |
| `bar` | Two lists, an `Array[i64, 1]` as `x` or as both, and over names a list or an `Array[i64, 1]` of heights |
| `hist` | A list or an `Array[i64, 1]` |
| `stairs` | Two lists, or an `Array[i64, 1]` of values |
| `ecdf` | A list, or an `Array[i64, 1]` |
| `imshow` | An `Array[i64, 2]`, such as the spins of an Ising model |
| `set_xticks`, `set_yticks` | A list or an `Array[i64, 1]` |

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.semilogy([10, 100, 1000], [0.1, 0.012, 0.0009], "o-", label="error")
    ax.set_xticks([0, 500, 1000])
    ax.savefig("error.svg")
```

`plot`, `scatter`, `bar`, `barh`, `hist`, `set_xticks` and `set_yticks` also take a `list[int]` held
in a variable, such as `steps = [10, 100]`; `plot` and `scatter` take one beside a `list[f64]` too.
For every other argument, `Array(values)` makes an array of a `list[f64]` and `counts.astype(f64)`
one of whole numbers. `[]` has no type of its own, so `ax.set_xticks(Array.zeros(0))` hides an
axis's ticks.

A bar or a text whose place, height or width is NaN or infinite is left out, as matplotlib does.
A point with a NaN or infinite coordinate is left out and breaks the line there, as matplotlib
breaks it, so missing measurements show as gaps; `scatter` leaves such a point out.

`plot(x, y, "o-", markevery=10)` marks every tenth point, the first one among them, and joins them
all, as for a model with many points. `markevery` is a whole number; matplotlib also takes a list of
points or a part of the figure. `drawstyle="steps-pre"`, `"steps-mid"` or `"steps-post"` joins the
points by [level steps](plot-layout.md#steps-bands-and-lines), with the markers at the points.

`hist` counts as `stats.histogram` does, with NumPy's edges and NumPy's rule that the last bin holds
its right edge; `counts` is an `Array[f64, 1]`, as matplotlib's is, so it can be scaled or plotted
straight away. Bars and histograms start at 0: the y axis reaches 0 exactly, with no margin below
it, as matplotlib's does. `histtype="step"` draws the outline of all the bars in `color`, which lets
several histograms share one plot, and `"stepfilled"` fills it. An `edgecolor` draws each bar's
edge, or that outline's, `linewidth` points wide; `alpha` leaves an edge opaque, where matplotlib's
fades with the bar. `orientation="horizontal"` lays the bars along y, as beside a scatter plot;
`cumulative=True` adds to each bin all those before it, and with `density` ends at 1; and `weights`
holds what each element counts for, such as the mass of a particle.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    data = Array.zeros(200)
    for i in range(200):
        data[i] = 0.25 * f64((i * i) % 17)
    ax = plt.axes()
    counts, edges = ax.hist(data, bins=8, label="counts")
    print(counts)  # [35. 24. 23.  0. 47.  0. 24. 47.]
    ax.legend(loc="upper left")
    ax.savefig("histogram.svg")
```

### Several sets in one histogram

`hist` of a list of arrays counts them in the same bins, whose range holds them all. The bars of a
bin stand side by side, or on one another with `stacked=True`:

```python
from random import default_rng

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    rng = default_rng(2)
    disk = rng.normal(0.0, 25.0, 400)
    halo = rng.normal(0.0, 110.0, 150)
    fig = plt.subplots(1, 2, figsize=(10.0, 4.0))
    fig.axes[0].hist([disk.copy(), halo.copy()], 12, label=["disk", "halo"])
    fig.axes[0].legend()
    fig.axes[1].hist([disk.copy(), halo.copy()], 12, label=["disk", "halo"], stacked=True)
    fig.axes[1].set_xlabel("velocity (km/s)")
    fig.savefig("velocities.svg")
```

`color`, `label` and `weights` are lists with one for each set. The heights come back as an array
with a row for each set, and a stacked row holds those before it too, as matplotlib's do.
`density=True` makes the area of each set 1, or that of the whole pile. `histtype` takes
`"barstacked"`, `"step"` and `"stepfilled"` as well. Sets of whole numbers are given as
`counts.astype(f64)`.

The columns of a table are sets too, so `ax.hist(table)` of an `Array[f64, 2]` with a row for each
star and a column for each color draws one set for each color; `weights` then has the shape of the
table. Use `table.ravel()` to count all of it as one set, such as the pixels of an image.

### Short forms

`plot`'s third argument, `fmt`, is matplotlib's short form of a line: a color, a marker and a line
style in any order, each left out when it is not wanted.

| `fmt` | Draws |
| --- | --- |
| `"r--"` | A red dashed line |
| `"bo"` | Blue circles, with no line: a marker without a line style draws none |
| `"o-"` | Circles on a line, in the next color of the cycle |
| `"g^"`, `"ks"`, `"C1:"` | Green triangles; black squares; an orange dotted line |
| `"red"`, `"C2"`, `"0.5"` | A line in that color: any [color name](#colors-and-line-styles) alone |

The color beside a marker or a style is a letter or `"C0"` and so on; the markers are
[these](#markers). An argument given by name wins over `fmt`: `ax.plot(x, y, "ro", color="k")` is
black. `errorbar`'s `fmt` is read the same way, and takes `"none"` for no points. Text that is not
a short form panics, where matplotlib raises `ValueError`.

`alpha` is an opacity from 0, invisible, to 1. Many faint markers show where points crowd:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    t = Array.arange(0.0, 5.0, 0.25)
    ax = plt.axes()
    ax.plot(t, t, "r--", label="linear")
    ax.plot(t, t ** 2, "bs", label="square")
    ax.scatter(t, 0.5 * t ** 2, s=200, color="green", alpha=0.3, label="half")
    ax.axhline(10.0, color="gray", linestyle=":", label="limit")
    ax.legend()
    ax.savefig("short.svg")
```

A marker's edge and its fill fade together, where matplotlib draws one over the other, so its faint
markers have a darker rim. `axhline` and `axvline` cross the whole axes whatever range they show, and
widen the range only in the direction they mark, as matplotlib's do.

### Categories

A `list[str]` or an array of text, such as a column of a table, as x names categories. `bar`,
`scatter` and `plot` put the first name at 0, the next at 1 and so on, and write each name under its
place. A name given again on the same axes keeps its place, so bars, markers and lines over the same
names line up:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    names = ["apples", "pears", "plums"]
    ax = plt.axes()
    ax.bar(names, Array([4.0, 7.0, 3.0]), label="sold", alpha=0.5)
    ax.plot(names, Array([5.0, 6.0, 4.0]), "ko--", label="ordered")
    ax.set_ylabel("crates")
    ax.legend()
    ax.savefig("fruit.svg")
```

Names along y are for [level bars](plot-bars.md), `ax.barh(names, width)`; `plot` and `scatter` take
them along x only.

### Images

`imshow` draws `X[i, j]` as a cell centred on x = `j` and y = `i`, colored by its colormap from
`vmin`, the first color, to `vmax`, the last; they default to the smallest and largest finite
element, and a value outside them takes the end color, as matplotlib's does. NaN and infinity are
left transparent. On a logarithmic axis each cell keeps its place on the scale. Row 0 is at the top,
so the y axis runs downwards, until `origin="lower"` puts it at the bottom; `extent=(left, right,
bottom, top)` stretches the image over that rectangle of data instead. With `aspect="equal"`, the
default, a unit of x and of y have the same length, so the axes narrow as matplotlib's do, about
their centre or, with a colorbar, towards it; `aspect="auto"` lets the image fill them.

`interpolation` says what is drawn between the cells' middles. `"nearest"`, or `"none"`, keeps each
cell one color with sharp edges. `"bilinear"` blends the four values around each dot and colors the
result, so a small table looks smooth. `"auto"`, or `"antialiased"`, is the default: sharp cells,
and blended ones when they are below three pixels of the picture in size, so a PNG file with a
larger `dpi` keeps more images sharp. matplotlib's other kinds, such as `"bicubic"`, are not built
and panic with a list of those that are.

`cmap` is one of matplotlib's colormaps: `"viridis"`, `"plasma"`, `"inferno"`, `"magma"`,
`"cividis"`, `"gray"`, `"binary"`, `"Greys"`, `"Blues"`, `"Reds"`, `"Greens"`, `"YlOrRd"`,
`"Spectral"`, `"coolwarm"`, `"RdBu"`, `"seismic"`, `"bwr"`, `"hot"`, `"jet"` or `"hsv"`, or any of
them with `"_r"` for the same colors reversed. Each is matplotlib's table of 256 colors, and a value picks its color as
matplotlib picks it, so an image's pixels are matplotlib's bytes; the tests check every map
against colors recorded from matplotlib.

`cmap` can also be your own table of colors, an `Array[f64, 2]` with one row a color: red, green,
blue and, if you like, alpha, each from 0 to 1. It is matplotlib's `ListedColormap(table)`: `n`
rows split the range from `vmin` to `vmax` into `n` equal parts. For whole numbers 0 to `n - 1`,
`vmin=-0.5` and `vmax=n - 0.5` give each number its own row. `alpha` fades the whole image, from
1, opaque, to 0.

#### Pictures with their own colors

An array of three axes is a picture: `X[i, j]` holds a pixel's red, green and blue, and its opacity
if there is a fourth number. An `Array[u8, 3]` runs from 0 to 255, and an `Array[f64, 3]` from 0 to
1, where a number outside is taken as the nearest end and a pixel with a NaN is clear. `cmap`,
`vmin` and `norm` have no meaning here and are not arguments of this form, where matplotlib passes
over them:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    picture: Array[f64, 3] = Array.zeros((60, 90, 3))
    for i in range(60):
        for j in range(90):
            picture[i, j, 0] = j / 89
            picture[i, j, 1] = i / 59
            picture[i, j, 2] = 0.5
    ax = plt.axes()
    ax.imshow(picture)
    ax.savefig("mixture.png")
```

`colorbar` takes 20% of the axes' width on the right, as matplotlib's default does, and draws
the colormap from `vmin` to `vmax` with ticks placed and labelled by `ticker`. When the image has
one value, such as a blank frame, `vmin` and `vmax` move a tenth of it apart on each side, or to
-0.1 and 0.1 for zero, as matplotlib's do, and the image takes the middle color. `ticks` places
them yourself, and `ticklabels` names each one, which suits an image of classes:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    land = Array([[0.0, 0.0, 1.0], [0.0, 2.0, 1.0], [2.0, 2.0, 1.0]])
    colors = Array([[0.1, 0.3, 0.7], [0.8, 0.7, 0.5], [0.2, 0.5, 0.2]])
    ax = plt.axes()
    ax.imshow(land, cmap=colors, vmin=-0.5, vmax=2.5)
    ax.colorbar(ticks=Array([0.0, 1.0, 2.0]), ticklabels=["sea", "sand", "forest"])
    ax.savefig("land.svg")
```

### Colorbars

`orientation="horizontal"` lays the bar under the axes, which leaves a wide image its width:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    sky = Array([[float(i * j) for j in range(60)] for i in range(20)])
    ax = plt.axes()
    ax.imshow(sky)
    ax.colorbar(label="counts", orientation="horizontal", shrink=0.8, pad=0.1)
    ax.savefig("sky.svg")
```

Four numbers say where a bar lies, as in matplotlib: `fraction`, the part of the axes' room it
takes; `pad`, the part left free between the two, 0.05, or 0.15 under the axes, where their own
numbers and label need it; `shrink`, its length beside that of the room; and `aspect`, how many
times as long as thick it is. `extend="both"` gives it points for
[values past its ends](plot-fields.md#logarithmic-colors).

`format` writes the numbers at the ticks: `"{x:.0f} K"`, with `{x}` for the number, or `"%.1f"`, as
[the formatters of an axis](plot-layout.md#ticks) take their patterns. `ticklabels` go before it.

`fig.colorbar` draws one bar for a whole grid of plots, and every axes gives up its part of the
room, as with matplotlib's `fig.colorbar(im, ax=fig.axes)`. It shows the last image of the last axes
that has one, so give every image the same `vmin` and `vmax`, or the same `norm`:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    heat = Array([[float(i * j) for j in range(30)] for i in range(20)])
    fig = plt.subplots(1, 3, figsize=(8.0, 3.0), sharey=True)
    for hour in range(3):
        fig.axes[hour].imshow(heat * (0.5 + 0.25 * float(hour)), vmin=0.0, vmax=551.0)
        fig.axes[hour].set_title(f"{hour} h")
    fig.colorbar("temperature", format="{x:.0f} K", shrink=0.6)
    fig.savefig("heat.svg")
```

`fig.tight_layout()` leaves room for the labels of that bar too, where matplotlib warns that it
cannot.

A map of numbers over a grid is drawn the same way with a named colormap:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    z = Array.zeros((24, 40))
    for i in range(24):
        for j in range(40):
            x = 0.125 * f64(j - 20)
            y = 0.125 * f64(i - 12)
            z[i, j] = x * x - y * y
    ax = plt.axes()
    ax.imshow(z, cmap="RdBu_r", vmin=-4.0, vmax=4.0, origin="lower")
    ax.colorbar(label="height (m)")
    ax.savefig("saddle.svg")
```

The image goes into the SVG file as a PNG with one pixel a cell. When a cell spans three pixels or
more each way, at matplotlib's 100 dots an inch, or a PNG file's own `dpi`, cells are kept sharp, as
matplotlib's `"nearest"` interpolation does; a smaller image is smoothed, in an SVG file by its
viewer, which is close to matplotlib's antialiasing but not the same pixels.

### Markers colored by a value

`scatter` with `c`, an array of one value a point, shows a third quantity as color: how far each
star is, or how fast. The colors are an image's: `cmap` names the colormap, and `vmin` and `vmax`
give the values of its first and last color, the smallest and largest `c` when left out.
`colorbar` then shows which color is which value:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    age = Array([1.0, 2.0, 3.5, 5.0, 8.0])
    mass = Array([4.0, 2.9, 2.2, 1.6, 1.1])
    distance = Array([40.0, 220.0, 90.0, 150.0, 310.0])
    ax = plt.axes()
    ax.scatter(age, mass, s=60.0, c=distance, cmap="plasma")
    ax.colorbar(label="distance (pc)")
    ax.set_xlabel("age (Gyr)")
    ax.savefig("stars.svg")
```

A point whose value is NaN or infinite is not drawn, and the value of a point with no place does
not count for the limits, as in matplotlib. The legend's sample has the color of the first point
that is drawn; matplotlib takes the first point's, and shows no sample when that one has no value.
Without `c`, `cmap`, `vmin` and `vmax` do nothing. `norm="log"` spreads
[the colors over the logarithms](plot-fields.md#logarithmic-colors). In an SVG file such a marker is
about twice as long as a plain one, since it holds its color.

### Sizes and edges

`s` takes an area for each marker, in points squared, so a marker of twice the area shows twice the
quantity. `edgecolors` draws every marker's edge in one color, `linewidths` points wide, and
`facecolors="none"` leaves the markers open:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    period = Array([0.24, 0.62, 1.0, 1.88, 11.9, 29.5])
    mass = Array([0.055, 0.82, 1.0, 0.11, 318.0, 95.0])
    radius = Array([0.38, 0.95, 1.0, 0.53, 11.2, 9.4])
    ax = plt.axes()
    ax.scatter(period, mass, s=30.0 * radius, edgecolors="k", linewidths=0.5, alpha=0.8)
    ax.scatter([1.0], [1.0], s=200, facecolors="none", edgecolors="r", label="Earth")
    ax.set_xscale("log")
    ax.set_yscale("log")
    ax.legend(loc="upper left")
    ax.savefig("planets.svg")
```

`edgecolors="none"` leaves the edge out, which makes a small marker visibly smaller. Without
`linewidths` an edge is 1 point wide, and the lines of `"+"`, `"x"`, `"_"` and `"|"` 1.5. The legend
shows a marker of the middle size. A color for each edge is not built
yet. These markers are drawn one by one, so in an SVG file each costs a few hundred bytes,
where plain ones cost about 40.

### Points counted on a grid

Too many points to tell apart are better counted. `hist2d` divides the plane into equal cells and
colors each by the number of points in it, and `colorbar` shows the counts:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    n = 5000
    x = Array.zeros(n)
    y = Array.zeros(n)
    for i in range(n):
        x[i] = 0.01 * f64((i * i) % 211)
        y[i] = 0.01 * f64((i * 37) % 97) + x[i]
    ax = plt.axes()
    counts, xedges, yedges = ax.hist2d(x, y, bins=(20, 30))
    print(counts.shape, counts.sum())  # (20, 30) 5000.0
    ax.colorbar(label="points")
    ax.savefig("counts.png")
```

`counts[i, j]` is the number in cell `i` across and `j` up. The axes show the grid alone, with no
margin, as matplotlib's do. With `norm="log"`, matplotlib's `norm=LogNorm()`, an empty cell is left
clear and a few crowded cells do not hide the rest. matplotlib's `range=`, `density=`, `weights=`,
`cmin=` and `cmax=` are not built yet.

### Error bars, filled areas and text

`errorbar` draws its bars first, 1.5 points wide, then the points over them, all in one color, the
next of the line cycle unless `color` is given, as matplotlib does; `ecolor` gives the bars and caps
a color of their own, and `alpha` makes them all see-through. `fmt` says how the points are drawn,
as `plot`'s [short form](#short-forms) does: `""` or `"-"` joins them with a line, a marker such as
`"o"` marks each one, `"o-"` does both, and `"none"` draws the bars alone. An error is an array with
one value a point, or one number for them all. Errors that differ below and above are two arrays,
`yerr=[low, high]`, or the two rows of one, and `xerr=[left, right]` the same across; a list takes
its arrays over, so write `low.copy()` to keep one. `capsize` puts a cap across each end of each
bar, `capsize` points long on each side; the default, 0, draws none, as matplotlib's default does.
The range shown covers the ends of the bars. An error below 0 panics, with matplotlib's words. A
legend shows the bars, caps and points together. `elinewidth` is how wide the bars are, the line's
`linewidth` when it is left out, and `capthick` how wide the caps' lines are; `marker` and
`linestyle` say the same as `fmt` in words, as in `marker="o", linestyle="none"`.

A value that is only a limit, such as the brightness of a star too faint to be seen, gets an arrow
in place of its bar. `uplims=True` marks upper limits: each arrow points down and is `yerr` long.
`lolims` marks lower limits with an arrow up, and `xuplims` and `xlolims` do the same across, for
`xerr`. An array of `True` and `False` marks some of the points only. With a `capsize` the arrows
are as wide as the caps, and a cap stands at the point. On an axis that is turned around, as one of
magnitudes, an arrow still points to the smaller values for an upper limit; matplotlib does so only
when the axis was turned before `errorbar` was called.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    days = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    flux = Array([9.1, 6.0, 4.2, 2.6, 1.5, 1.5])
    error = Array([0.6, 0.5, 0.5, 0.4, 0.5, 0.5])
    unseen = Array([False, False, False, False, True, True])
    ax = plt.axes()
    ax.errorbar(days, flux, yerr=error, uplims=unseen, fmt="o", capsize=3.0)
    ax.set_xlabel("days since the burst")
    ax.set_ylabel("flux (mJy)")
    ax.savefig("afterglow.svg")
```

`fill_between` fills the polygon that runs along `y1` and back along `y2`, with no edge, in the
next color of the cycle bars take from, as matplotlib's does; `alpha` from 0 to 1 sets its
opacity. A NaN or infinite value in `x`, `y1` or `y2` splits the area there. `where`, an array of
`True` and `False` as long as `x`, fills only the runs of points where it is true: with a height
for each side, `ax.fill_between(hours, 0.0, 90.0, where=sun < -18.0)` shades the nights. With
`where=y1 > y2` the area stops at the last point that holds, short of where the curves cross;
`interpolate=True` [goes on to the crossing](plot-layout.md#areas-and-lines-without-ends). Fills lie
under the grid and lines, as bars do.

`text` writes at a point in data coordinates. `ha` puts the text's `"left"` side, the default,
its `"center"` or its `"right"` side at `x`; `va` puts its `"baseline"`, the default, the
`"bottom"` or `"top"` of its line or its `"center"` at `y`, measured with matplotlib's line box
for DejaVu Sans. Text is not clipped to the axes and does not change the range shown, as in
matplotlib.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    t = Array([1.0, 2.0, 3.0, 4.0, 5.0])
    rate = Array([2.1, 3.9, 6.2, 7.8, 10.1])
    spread = Array([0.3, 0.4, 0.4, 0.6, 0.7])
    ax = plt.axes()
    ax.fill_between(t, 2.0 * t - 0.5, 2.0 * t + 0.5, alpha=0.2, label="model")
    ax.errorbar(t, rate, yerr=spread, fmt="o", capsize=3.0, label="measured")
    ax.text(1.2, 9.0, "rate = 2t", fontsize=12.0)
    ax.legend(loc="lower right")
    ax.savefig("rate.svg")
```

### Contour plots

`contour` draws the lines where `Z` crosses each level, and `contourf` fills the bands between
neighbouring levels. `Z[i, j]` is the value at `(x[j], y[i])`, as matplotlib reads it with 1-D
`x` and `y`, so `x` has one value per column and `y` one per row. With `levels` left out, about
seven levels are chosen as matplotlib chooses them, at round values spanning the data; give
`levels` as a rising array to pick them. Lines and bands are colored by `cmap` over the levels,
in matplotlib's colors to the byte; `colors="k"` draws every line in one color instead, with the
negative levels dashed, as matplotlib draws them. A band holds its top level, and the lowest
band its bottom level too. The range shown fits the grid exactly, with no margin.

The lines are found by marching squares: each cell between four neighbouring points is crossed
where its edges cross a level, by straight-line interpolation along the edge, and a cell whose
corners alternate about a level is split by the mean of its corners, as matplotlib's default
algorithm splits it. A cell with a NaN corner is left out, where matplotlib also fills the
corner triangles beside it.

```python
from math import exp
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.zeros(41)
    y = Array.zeros(31)
    for j in range(41):
        x[j] = -2.0 + 0.1 * f64(j)
    for i in range(31):
        y[i] = -1.5 + 0.1 * f64(i)
    potential = Array.zeros((31, 41))
    for i in range(31):
        for j in range(41):
            potential[i, j] = x[j] * exp(-x[j] * x[j] - y[i] * y[i])
    ax = plt.axes()
    ax.contourf(x, y, potential, cmap="RdBu_r")
    ax.contour(x, y, potential, colors="k")
    ax.set_title("Dipole potential")
    ax.savefig("dipole.svg")
```

[Plotting values over a plane](plot-fields.md) has the other forms, 2-D `X` and `Y`, `Z` alone and
a number of levels, the colorbar of `contourf`, colored cells with `pcolormesh`, arrows with
`quiver`, a flow's lines with `streamplot`, the level written on each line with `clabel`, and bands
past the last level.
A file holds one path a level: about 15 bytes a point of a line, and a filled band has such a line
on each side. Bands that are not transparent reach halfway under the one above, so that no pale
line shows between two of them.

### Patches

`plt.Circle`, `plt.Ellipse`, `plt.Rectangle` and `plt.Polygon` make shapes in data
coordinates, as `matplotlib.patches` does, and `ax.add_patch` draws them.
[Patches](plot-patches.md) covers them.

### Second axes

`ax.twiny(top)` puts a second x axis along the top of a plot and `ax.twinx(right)` a second y axis
along its right edge. [Second axes](plot-second-axes.md) covers them.

### Insets

`ax.inset_axes([0.6, 0.6, 0.35, 0.35], inset)` draws the axes `inset` in a box inside `ax`.
[Insets](plot-layout.md#insets) covers them.

### Grids of plots

`plt.subplots(nrows, ncols, figsize=(6.4, 4.8))` makes a `Figure` holding a grid of empty axes, laid
out with matplotlib's default subplot parameters: the grid fills the same box one axes fills, with
gaps of a fifth of an axes between them. `fig.axes` lists them row by row, so in a 2 by 3 grid
`fig.axes[0]` is the top left one and `fig.axes[3]` the first of the second row. Each is an ordinary
`Axes`, with its own color cycles, ranges and legend, and `fig.savefig` writes them all in one file.
`fig.suptitle` puts a title over them all. A `"\n"` in a title, the figure's or an axes's, starts a
new line, and an axes's title grows upwards. When every axes shows the same quantity,
`fig.supxlabel("time (s)")` and `fig.supylabel("height (m)")` name it once, along the bottom and the
left of the whole figure; `fig.tight_layout()` then leaves room for them.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    t = Array.zeros(50)
    for i in range(50):
        t[i] = 0.1 * f64(i)
    fig = plt.subplots(2, 1)
    fig.suptitle("Constant acceleration")
    fig.axes[0].plot(t, t * t)
    fig.axes[0].set_ylabel("position (m)")
    fig.axes[1].plot(t, 2.0 * t)
    fig.axes[1].set_ylabel("velocity (m/s)")
    fig.axes[1].set_xlabel("time (s)")
    fig.savefig("motion.svg")
```

Labels and titles of neighbouring axes can overlap when the grid is dense, and a small figure can
cut off its labels, as in matplotlib. `fig.tight_layout()` moves and resizes the axes so that the
labels fit; call it after the last label is set. A title or a label longer than its axis is still
cut off, as in matplotlib, since no place of the axes would help: shorten it, break a title with
`"\n"`, or give a larger `figsize`, the figure's width and height in inches.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    t = Array.linspace(0.0, 5.0, 50)
    fig = plt.subplots(2, 2, figsize=(5.0, 4.0))
    for k in range(4):
        fig.axes[k].plot(t, f64(k + 1) * t)
        fig.axes[k].set_title(f"run {k}")
        fig.axes[k].set_xlabel("time (s)")
        fig.axes[k].set_ylabel("position (m)")
    fig.tight_layout()
    fig.savefig("runs.png")
```

`tight_layout(pad=1.08, h_pad=None, w_pad=None)` takes matplotlib's paddings, in font sizes of 10
points: `pad` around the grid, `h_pad` between rows and `w_pad` between columns, both `pad` when left
out. The axes land where matplotlib puts them, to about a pixel. A figure too small for its labels is
left as it was, with matplotlib's [warning](warnings.md), `UserWarning: Tight layout not applied.` and
the reason. A single plot takes it through `fig = plt.subplots()` and `fig.axes[0]`, since `ax` from
`plt.axes()` has no figure to ask. `rect` is not offered yet.

`plt.subplots(2, 2, layout="constrained")` does it by itself each time the figure is saved, and for
colorbars and titles too: see [Room for every label](plot-layout.md#room-for-every-label).

Axes that share a range, rows and columns of different sizes, axes that cover several cells and axes
at any place are in [Laying plots out](plot-layout.md):
`plt.subplots(2, 1, sharex=True, height_ratios=[3, 1])`.

`subplots` panics when either count is below 1 or
either size is not a positive number, where matplotlib raises `ValueError`.

### Ticks you choose

An axis picks its own ticks. `set_xticks` and `set_yticks` put them where you say, and a second
argument names them, which suits categories:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    bands = Array([0.0, 1.0, 2.0, 3.0])
    ax.bar(bands, Array([18.2, 17.1, 16.6, 16.4]))
    ax.set_xticks(bands, ["g", "r", "i", "z"])
    ax.set_yticks(Array([0.0, 10.0, 20.0]))
    ax.set_ylabel("magnitude")
    ax.savefig("bands.svg")
```

An empty array takes an axis's ticks away. The range shown widens to hold every tick, as
matplotlib's does. Grid lines follow the ticks, and a logarithmic axis keeps its minor ones.
`ax.xaxis.set_major_locator(plt.MultipleLocator(0.5))` places them
[by a rule](plot-layout.md#ticks-by-rule).

### Markers

`marker` is one of matplotlib's: `"o"` a circle, `"."` a small circle, `"s"` a square, `"^"`
and `"v"` triangles pointing up and down and `"<"` and `">"` left and right, `"D"` a diamond, the
square standing on a corner, `"*"` a star, `"+"` and `"x"` crosses, and `"_"`
and `"|"` short lines across and up. `","` is a pixel, a hundredth of an inch across whatever the
size asked, for clouds of many points. In `plot` a marker is `markersize` points across; a
`linestyle` of `""` or `"none"` leaves the line out, so only the markers show. Each marker is
written once in the file and placed at every point, so a point costs about 60 bytes.

A marker of `plot` has the line's color. `markerfacecolor` gives its inside another,
`markeredgecolor` its edge, and `markeredgewidth` says how wide that is, or how wide the lines of
`"+"`, `"x"`, `"_"` and `"|"` are. `"none"` leaves the inside or the edge out: open circles for one
set of points beside filled ones for another tell them apart without color. `errorbar` takes the
same three, and the width then counts for its caps too, as in matplotlib.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    phase = Array.linspace(0.0, 1.0, 11)
    ax = plt.axes()
    ax.plot(phase, 1.0 - 0.2 * phase, "o-", color="k", label="in the dark")
    ax.plot(phase, 1.0 - 0.5 * phase, "o-", color="k", markerfacecolor="w", label="in the light")
    ax.plot(phase, 1.2 - 0.5 * phase, "s", markerfacecolor="none", markeredgewidth=2.0)
    ax.legend()
    ax.savefig("decay.svg")
```

A marker, line, error bar cap or patch outline whose size is 0, negative, NaN or infinite draws
nothing. matplotlib agrees, but for a negative line width, which its PNG draws at the width
without its sign; a line width of NaN or infinity, which it writes into an SVG file as `nan` or
`inf` and which stops its PDF; and `scatter`'s `s`, for which it raises `ValueError`.

### Legends

A legend lists the artists with a `label` that does not begin with `_`, in the order they were drawn
but with those of `bar` and `errorbar` last, as matplotlib does, each with a short sample of its
line, marker, bar or filled area; an `errorbar`'s sample is its point with a bar through it, and its
caps. `loc` is `"best"`, or one of matplotlib's places: `"upper right"`, `"upper left"`, `"lower
left"`, `"lower right"`, `"right"`, `"center left"`, `"center right"`, `"lower center"`, `"upper
center"` and `"center"`. `"best"` tries the ten places matplotlib tries, in its order, and takes the
first that covers the fewest data points, bars and line segments, as matplotlib does. Calling
`legend` before or after drawing gives the same legend, since it is laid out when the plot is saved.

`bbox_to_anchor` puts the legend outside the axes, where it covers nothing. It is a point, 0 to 1
over the axes each way, and the corner or side of the legend that `loc` names stands there.
`borderaxespad` is the gap between them, in font sizes. `tight_layout` makes room for the legend:

```python
import byplot as plt
from math import exp


def main() -> Raises[None, OSError | ValueError]:
    time = Array.linspace(0.0, 5.0, 101)
    fig = plt.subplots(1, 1, figsize=(7.0, 4.0))
    for rate in [0.5, 1.0, 2.0, 4.0]:
        fig.axes[0].plot(time, exp(-rate * time), label=f"{rate} per second")
    fig.axes[0].legend(loc="upper left", bbox_to_anchor=(1.0, 1.0), title="decay")
    fig.tight_layout()
    fig.savefig("decays.png")
```

`loc="lower center", bbox_to_anchor=(0.5, 1.0), ncols=4` puts it above the axes in one row. The box
of four numbers that matplotlib also takes is not built.

### Colors and line styles

`color` takes the names matplotlib takes:

| Name | Color |
| --- | --- |
| `"red"`, `"darkgreen"`, `"cornflowerblue"` | The 148 color names of CSS, in capitals or not |
| `"b"`, `"g"`, `"r"`, `"c"`, `"m"`, `"y"`, `"k"`, `"w"` | Blue, green, red, cyan, magenta, yellow, black and white, as matplotlib defines the letters |
| `"C0"` to `"C9"` | The colors of the cycle, in order; `"C10"` is `"C0"` again |
| `"tab:blue"`, `"tab:orange"`, `"tab:green"`, `"tab:red"`, `"tab:purple"`, `"tab:brown"`, `"tab:pink"`, `"tab:gray"`, `"tab:olive"`, `"tab:cyan"` | The same colors by name |
| `"#rrggbb"`, `"#rgb"` | That color, in hexadecimal; `"#rgb"` doubles each digit |
| `"0"` to `"1"`, such as `"0.75"` | A gray, from black to white |

`"g"` is the CSS `"green"`, `#008000`, but `"c"`, `"m"` and `"y"` are darker than `"cyan"`,
`"magenta"` and `"yellow"`, as in matplotlib. Its `"xkcd:"` names, a color with an alpha such as
`"#rrggbbaa"` and tuples of numbers are not offered, and an unknown name panics at the call that
gives it. `"none"`, for no color, is taken by `edgecolors` and `facecolors` of `scatter` alone.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    t = Array([0.0, 1.0, 2.0, 3.0])
    ax = plt.axes()
    ax.plot(t, t, color="red", label="linear")
    ax.plot(t, t * t, color="0.6", linestyle="--", label="quadratic")
    ax.legend()
    ax.savefig("powers.png", dpi=200)
```

Left out, or `""`, each line takes the next color of the cycle, as matplotlib's `color=None`
does. Lines and `hist` share one cycle, and `scatter` and `bar` another, as in matplotlib: a
plot's first line and its first bars are both blue, and a curve drawn over a histogram is orange.

`linestyle` is `"-"` or `"solid"`, `"--"` or `"dashed"`, `":"` or `"dotted"`, and `"-."` or
`"dashdot"`. Dashes are matplotlib's, measured in line widths, so a thicker line has longer
dashes.

`byplot` turns each name into the `"#rrggbb"` form an SVG file holds, as matplotlib's
`colors.to_hex` does.

### Ranges and ticks

Each axis shows the finite data with a margin of 5% of its spread on each side, as matplotlib's
default, until `set_xlim` or `set_ylim` fixes it. `margins(x=0)` takes the margin off one axis, and
`margins(0.1)` makes both a tenth. With nothing drawn an axis shows 0 to 1, with no
finite point in what is drawn -0.055 to 0.055, as matplotlib's does, and a line whose values are all
equal is widened by 5% of its value. Fixed limits too close to tell apart are widened by 5% each
way, as matplotlib widens them, and a NaN or infinite limit panics with matplotlib's message, `Axis
limits cannot be NaN or Inf`. An axis can reach the largest `f64`, about 1.8e308, where matplotlib
fails with `OverflowError`; a range wider than that panics.

`ax.set_ylim(bottom=0)` after the data are drawn starts the axis at 0 and leaves its top where it
is. What is drawn after that no longer moves it, as in matplotlib, so call it last. In a figure
whose axes share the axis, the end left out holds the data of them all, what is drawn later too.

Ticks fall at multiples of a step of 1, 2, 2.5 or 5 times a power of ten, chosen so at most 9
intervals fit, which is what matplotlib's `AutoLocator` chooses at the default figure size. Their
labels share one number of decimals, the fewest that tell them apart. When the ticks are large,
small or close together, part of each number moves to the end of the axis, as matplotlib moves
it: the labels of ticks from 1000.00000002 to 1000.00000008 read `0.2` to `0.8`, and the y axis
says `1e−7+1e3` above its top end, meaning "times 10⁻⁷, plus 1000".

### Turning an axis around

`ax.invert_yaxis()` draws y growing downwards, as astronomers draw magnitudes, and
`ax.invert_xaxis()` draws x growing to the left, as they draw right ascension. The range still
follows the data; a range `set_xlim` or `set_ylim` fixed is turned around as it stands, and a second
call turns the axis back. An image drawn afterwards says itself which way round the axes run.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    color = Array([0.2, 0.5, 0.8, 1.1, 0.9])
    magnitude = Array([1.5, 3.6, 5.9, 7.4, 0.4])
    ax = plt.axes()
    ax.scatter(color, magnitude)
    ax.invert_yaxis()
    ax.grid(alpha=0.3)
    ax.set_xlabel("B - V")
    ax.set_ylabel("absolute magnitude")
    ax.savefig("diagram.svg")
```

### Logarithmic axes

`ax.set_xscale("log")` or `ax.set_yscale("log")`, or drawing with `loglog`, `semilogx` or `semilogy`
in place of `plot`, lays an axis out by the logarithm of the value, base 10, as matplotlib's `"log"`
scale does. The range follows the data above 0, with a margin of 5% of its logarithm on each side;
with no such data it is 1 to 10 and the margin. Such an axis has no place for 0: a marker there is
left out, and a line, an area, a bar or an error bar that reaches 0 or less leaves the axes at the
low end, as matplotlib's do. So `hist`, whose bars start at 0, works on one, and an error bar longer
than its value shows its upper half. A limit or a tick at or below 0 is ignored, as in matplotlib:
`set_ylim(0, 100)` starts where the data do. Ticks fall at powers of ten, every second or third one
when many decades show, labelled `10⁻²`, `10⁰`, `10³` with the exponent raised; shorter minor ticks
mark 2 to 9 times each power when fewer than ten decades show. Inside one decade the minor ticks
carry the labels instead, `2×10⁰`, `3×10⁰`, as matplotlib's do.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    frequency = Array.zeros(41)
    for i in range(41):
        frequency[i] = 10.0 ** (0.1 * f64(i))
    gain = 1.0 / (1.0 + frequency * frequency / 100.0)
    ax = plt.axes()
    ax.loglog(frequency, gain)
    ax.set_xlabel("frequency (Hz)")
    ax.savefig("response.svg")
```

`set_xscale` panics on any scale but `"linear"`, `"log"` and `"symlog"`, where matplotlib raises
`ValueError`; `"logit"` is not offered.

### Logarithms on both sides of 0

`"symlog"` is for values that span many powers of ten and change sign, such as a charge or the
residuals of a fit. The axis goes evenly from `-linthresh` to `linthresh`, as 0 has no logarithm,
and by the logarithm of the distance from 0 beyond:

```python
from math import exp, sin

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    time = Array.linspace(0.0, 30.0, 600)
    signal = Array([1000.0 * exp(-0.4 * t) * sin(2.0 * t) for t in time])
    ax = plt.axes()
    ax.plot(time, signal)
    ax.set_yscale("symlog", linthresh=0.1)
    ax.set_xlabel("time (s)")
    ax.grid()
    ax.savefig("ringing.svg")
```

Choose `linthresh` near the smallest size that means something, such as the noise. Each half of the
even part takes as much room as `linscale` powers of ten. Ticks fall at 0 and at powers of ten, and
every value has a place, so bars, error bars and areas work as on an even axis. matplotlib's
`base=` and `subs=` are not taken: the axis goes by powers of ten and has no minor ticks, as
matplotlib's has none unless asked.

## `ticker`

| Item | Does | matplotlib |
| --- | --- | --- |
| `MaxNLocator(nbins=10, steps=[...], integer=False)` | Places ticks at nice steps: `steps` rise from 1 to 10, and at most `nbins` intervals fit | `ticker.MaxNLocator` |
| `MultipleLocator`, `FixedLocator`, `LinearLocator`, `NullLocator`, `AutoMinorLocator` | Place ticks [by another rule](plot-layout.md#ticks-by-rule) | The same names |
| `StrMethodFormatter`, `PercentFormatter`, `EngFormatter`, `FormatStrFormatter`, `FixedFormatter`, `NullFormatter` | Write the numbers at the ticks [in other ways](plot-layout.md#numbers-with-a-unit) | The same names |
| `locator.tick_values(vmin, vmax)` | The positions for the range, as a `list[f64]`; the first and last can fall just outside it | `MaxNLocator.tick_values` |
| `ScalarFormatter(vmin, vmax)` | Labels ticks on an axis showing `vmin` to `vmax` | `ticker.ScalarFormatter()`, which reads the range from its axis |
| `formatter.format_ticks(values)` | The label of each tick, as a `list[str]` | `ScalarFormatter.format_ticks` |
| `formatter.get_offset(values)` | The offset text for those ticks, such as `1e−7+1e3`, or `""` | `ScalarFormatter.get_offset` |
| `LogLocator(*, subs, numticks)` | Places ticks on a logarithmic axis: at powers of ten with `subs` `[1.0]`, at those multiples of each power otherwise, and at 2 to 9 times each with `[]`; at most `numticks` decades are ticked | `ticker.LogLocator(subs=..., numticks=...)`, `[]` for `subs="auto"` |
| `LogFormatterSciNotation(vmin, vmax)` | Labels ticks on a logarithmic axis showing `vmin` to `vmax`, in matplotlib's mathtext: `$\mathdefault{10^{3}}$`, or `""` for a tick left unlabelled | `ticker.LogFormatterSciNotation()` |

```python
from ticker import MaxNLocator, ScalarFormatter


def main():
    locator = MaxNLocator(9, [1.0, 2.0, 2.5, 5.0, 10.0])
    ticks = locator.tick_values(-0.8, 1.1)
    print(ticks)  # [-1.0, -0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0, 1.25]
    print(ScalarFormatter(-0.8, 1.1).format_ticks(ticks))
```

The positions are matplotlib's to the last bit, and the labels and offsets its exact text: the
tests compare both with what matplotlib 3.11 gives for 310 ranges, from `0 10` to ranges a
millionth wide near `-77380925.9`.

On a logarithmic axis, `LogLocator` ticks every power of ten, or every second or third when more
than `numticks` decades show, and puts minor ticks at 2 to 9 times each power when fewer than ten
do. `LogFormatterSciNotation` labels only the powers when the axis spans more than one decade,
adds 2, 3, 4 and 6 times a power when it spans more than 0.4 of one, and labels every minor tick
in a narrower range, as matplotlib does. A range that starts at or below 0 labels only the powers,
and a negative tick is labelled with a `-`; `LogLocator` panics on such a range, or an infinite
one, where matplotlib raises. The tests compare both with matplotlib 3.11 for 176
ranges, from a tenth of a decade to sixty decades. A tick can differ from matplotlib's in its last
bit: NumPy raises 10 to a power with a vectorized `pow` on some processors that is not always
correctly rounded, so matplotlib's own ticks differ between machines. Only base 10 is offered.

## Output files

[Plot files](plot-files.md) says what `savefig` writes as SVG, PNG and PDF: sizes, fonts, how
text and images are stored, and how large a file gets.

## Errors

`savefig` raises `ValueError` for any extension but `.svg`, `.png` and `.pdf`, with matplotlib's
message, such as `Format 'jpg' is not supported (supported formats: pdf, png, svg)`, and `OSError`
when the file cannot be written. `plot`, `scatter`, `bar`, `errorbar` or `fill_between` with arrays
of different lengths, an unknown color, line style, legend place, colormap or table of colors,
`plot` or `errorbar` format or `text` alignment, a NaN or infinite `fontsize`, an `imshow` `origin` or
`aspect` it does not know, an `interpolation` that is not built, a picture without 3 or 4 numbers a
pixel, a `bar` `align` other than `"center"` and `"edge"`,
an `alpha` outside 0 to 1, contour levels that do not rise or a grid that
does not match its `x` and `y`, a `hist` with fewer than one bin, a `subplots` grid with no rows or
columns or a size that is not positive, tick labels that do not match their ticks, a tick that is
not finite, or a `colorbar` before any image panics, and so does `savefig` on an unknown marker,
where matplotlib raises `ValueError` or `RuntimeError`: each is a mistake in the program, not in its
data ([decision 0046](../decisions/0046-plotting.md)).