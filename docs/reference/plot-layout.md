# Laying plots out

Axes that share a range, axes of any size, a plot over its residuals, circles that look round,
steps, bands, stacked areas and legends in columns. This page continues [Plotting](plotting.md),
which covers the `byplot` module ([decision 0046](../decisions/0046-plotting.md)). Names, defaults
and results are matplotlib's.

| Call | Does | matplotlib |
| --- | --- | --- |
| `plt.subplots(nrows, ncols, figsize, *, sharex=False, sharey=False, height_ratios=[], width_ratios=[])` | A grid whose axes share x, y or both, all of them or those of a row or column, with rows and columns of the sizes you give | `pyplot.subplots` |
| `layout="constrained"` or `"tight"` of `subplots`, `figure` and `subplot_mosaic`, `fig.set_layout_engine("constrained")` | Makes [room for every label](#room-for-every-label) each time the figure is saved | `pyplot.subplots`, `Figure.set_layout_engine` |
| `plt.figure(figsize=(6.4, 4.8))`, `fig.add_subplot(212)`, `fig.add_subplot(nrows, ncols, index)`, `fig.add_subplot(gs[0, 1:])` of `gs = plt.GridSpec(nrows, ncols)`, `fig.add_axes((left, bottom, width, height))` | Makes an empty figure and adds axes to it, in cells of any grid or [at any place](#axes-of-any-size) | `pyplot.figure`, `Figure.add_subplot`, `GridSpec`, `Figure.add_axes` |
| `plt.subplot_mosaic(mosaic, *, sharex=False, sharey=False, width_ratios=[], height_ratios=[], empty_sentinel=".", figsize=(6.4, 4.8))` | Lays axes out [as a picture of letters shows them](#axes-of-any-size) | `pyplot.subplot_mosaic` |
| `ax.axis("equal")`, `ax.set_aspect("equal")` | Makes a unit of x and of y the same length, by widening a range or by narrowing the box | `Axes.axis`, `Axes.set_aspect` |
| `ax.tick_params(axis="x", *, rotation=45.0)` or `labelrotation=45.0`, `ax.set_xticks(ticks, labels, *, rotation=45.0, ha="right")`, `ax.set_yticks(...)` | Turns the numbers or names at the ticks | `Axes.tick_params`, `Axes.set_xticks` |
| `ax.xaxis.set_major_locator(locator)`, `ax.yaxis.set_minor_locator(locator)` | Places the ticks [by a rule](#ticks-by-rule), such as `plt.MultipleLocator(0.5)` | `Axis.set_major_locator`, `Axis.set_minor_locator` |
| `ax.inset_axes(bounds, inset)`, `ax.indicate_inset_zoom(edgecolor="0.5", alpha=0.5, linewidth=1.0)` | Draws the axes `inset` in a box inside these; frames what the last one shows | `Axes.inset_axes`, `Axes.indicate_inset_zoom` |
| `ax.axis("off")`, `ax.set_axis_off()` | Hides the box, the ticks and the labels; `ax.axis("on")` shows them | `Axes.axis`, `Axes.set_axis_off` |
| `ax.spines["top"].set_visible(False)`, `.set_color(c)`, `.set_linewidth(w)`, `.set_position(("outward", 10.0))`, `.set_bounds(low, high)` | Hides, colors or [moves one line of the box](#the-lines-of-the-box) | `Axes.spines`, `spines.Spine` |
| `zorder=3` of `plot`, `scatter` and the others, `ax.set_axisbelow(True)` | Says [what is drawn over what](#what-is-drawn-over-what); puts the grid under it all | `Artist.set_zorder`, `Axes.set_axisbelow` |
| `ax.step(x, y, fmt="", *, where="pre", color="", linewidth=1.5, linestyle=None, marker="", markersize=6.0, label="", alpha=1.0)` | Draws level steps, with a marker at each point when `marker` is given | `Axes.step` |
| `ax.axvspan(xmin, xmax, ymin=0.0, ymax=1.0, color="C0", alpha=1.0, label="")`, `ax.axhspan(ymin, ymax, ...)` | Fills a band up, or across, the axes | `Axes.axvspan`, `Axes.axhspan` |
| `ax.hlines(y, xmin, xmax, colors="C0", linestyles="solid", label="", *, linewidth=1.5, alpha=1.0)`, `ax.vlines(x, ymin, ymax, ...)` | Draws a line at each value of an array or a list, between two ends | `Axes.hlines`, `Axes.vlines` |
| `ax.eventplot(positions, *, orientation="horizontal", lineoffsets=1.0, linelengths=1.0, linewidths=1.5, colors="C0", alpha=1.0, linestyles="solid", label="")` | Draws a [short line at each moment](#marks-at-moments), in a row for each array | `Axes.eventplot` |
| `ax.axline(xy1, xy2=None, *, slope=None, color="C0", linewidth=1.5, linestyle="-", label="", alpha=1.0)` | Draws a [line without ends](#areas-and-lines-without-ends) through two points, or through one with a slope | `Axes.axline` |
| `ax.stairs(values, edges=None, *, orientation="vertical", baseline=0.0, fill=False, color="", linewidth=1.0, linestyle="-", label="", alpha=1.0)` | Draws the outline of a histogram that is already counted, or fills it | `Axes.stairs` |
| `ax.ecdf(x, weights=Array.zeros(0), *, complementary=False, orientation="vertical", color="", linewidth=1.5, linestyle="-", label="", alpha=1.0)` | Draws the part of the data that is at most each value, [stepping up from 0 to 1](#areas-and-lines-without-ends) | `Axes.ecdf` |
| `ax.stackplot(x, y, *, labels=[], colors=[], alpha=1.0, baseline="zero", hatch=[])` | Fills an area for each row of `y`, each on the one before | `Axes.stackplot` |
| `ax.fill_betweenx(y, x1, x2=Array.zeros(0), color="", alpha=1.0, label="", where=..., *, step="")` | `fill_between` on its side: fills across from `x1` to `x2` | `Axes.fill_betweenx` |
| `ax.fill(x, y, fmt="", *, color="", facecolor="", edgecolor="", linewidth=1.0, alpha=1.0, label="")` | Fills the [polygon](#areas-and-lines-without-ends) whose corners are `(x[i], y[i])` | `Axes.fill` |
| `ax.label_outer(remove_inner_ticks=False)` | Leaves out the labels and numbers that the axes below or to the left show too | `Axes.label_outer` |
| `ax.legend(loc="best", *, title="", ncols=1, frameon=True, fontsize=10.0, fancybox=True, framealpha=0.8)` | A legend with a title, in columns, with or without its box, whose corners are round and whose opacity is `framealpha` | `Axes.legend` |
| `fig.subplots_adjust(left=None, bottom=None, right=None, top=None, wspace=None, hspace=None)` | Moves the edges of the grid and sets the gaps in it | `Figure.subplots_adjust` |
| `ax.tick_params(axis="both", *, which="major", direction="", bottom=None, top=None, left=None, right=None, labelbottom=None, labelleft=None, labeltop=None, labelright=None, color="", labelcolor="", colors="", labelsize=None, rotation=None, length=None, width=None, pad=None)` | Says where the ticks stand, which way they point, how long and wide they are, and the color, size, turn and distance of their numbers | `Axes.tick_params` |
| `ax.xaxis.tick_top()`, `ax.yaxis.tick_right()`, `.set_label_position("top")`, `.set_visible(False)` | Moves the ticks with their numbers, and the label, [to the other edge](#the-other-edges); hides an axis | `Axis.tick_top`, `Axis.set_label_position`, `Axis.set_visible` |
| `ax.minorticks_on()` | Draws minor ticks on even axes too | `Axes.minorticks_on` |

## A fit over its residuals

```python
from math import exp
from random import default_rng
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    t = Array.linspace(0.0, 5.0, 11)
    fit = 3.0 * exp(-0.7 * t)
    rng = default_rng(1)
    counts = fit + rng.normal(0.0, 0.05, 11)
    fig = plt.subplots(2, 1, sharex=True, height_ratios=[3, 1])
    fig.axes[0].errorbar(t, counts, 0.05, fmt="o", markersize=4.0, label="data")
    fig.axes[0].plot(t, fit, label="fit")
    fig.axes[0].set_ylabel("counts")
    fig.axes[0].legend()
    fig.axes[1].errorbar(t, counts - fit, 0.05, fmt="o", markersize=4.0)
    fig.axes[1].axhline(0.0, color="k", linewidth=0.8)
    fig.axes[1].set_xlabel("time (s)")
    fig.savefig("fit.png")
```

With `sharex=True` all the axes show one x range, and `sharey=True` does the same for y. It holds
the data of them all, or is the one that `set_xlim` fixed on any of them; when several fixed one,
the last of the grid counts. A logarithmic scale and ticks set on one hold for all. Only the bottom
row has numbers along x, and only the left column along y. Linked axes of different lengths each
choose their own ticks in the range they share, where matplotlib gives all of them the first one's
choice.

`sharex="col"` shares x within each column alone and `sharey="row"` y within each row, which suits a
grid whose columns hold different quantities; `"all"` and `"none"` are `True` and `False`. Numbers
stay beside every axes that `sharex="row"` or `sharey="col"` links, as in matplotlib.

`height_ratios=[3, 1]` makes the first row three times as tall as the second, and `width_ratios`
does the same for columns. The gaps between them stay as they were. `fig.tight_layout()` works with
both. `fig.subplots_adjust(hspace=0)` closes the gap, so that the residuals touch the fit: `hspace` and
`wspace` are parts of an axes' height and width, and `left`, `right`, `bottom` and `top` places in the
figure from 0 to 1. A label that reaches into the axes below or beside it is then hidden behind them,
as in matplotlib. A row of plots that share an axis needs its numbers once:
`ax.label_outer()` leaves the x axis's label and numbers out unless the axes are in the last row,
and the y axis's unless they are in the first column, and `remove_inner_ticks=True` leaves out the
ticks as well:

```python
import math

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    fig = plt.subplots(2, 2, sharex=True, sharey=True)
    t = Array.linspace(0.0, 10.0, 200)
    for k in range(4):
        fig.axes[k].plot(t, math.sin(t + 0.5 * float(k)))
        fig.axes[k].set_xlabel("time (s)")
        fig.axes[k].set_ylabel("height (m)")
        fig.axes[k].label_outer()
    fig.savefig("tides.svg")
```

It leaves the axis on the right that `twinx` adds as it is.

## Axes of any size

`subplot_mosaic` takes a picture of the figure, a row of letters for each row of its grid. Axes
cover the cells their letter fills, and a `.` leaves a cell empty:

```python
from math import cos, exp, sin

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    t = Array.linspace(0.0, 10.0, 200)
    fig = plt.subplot_mosaic("AAB;AAC;DDD", figsize=(8.0, 6.0), height_ratios=[2, 2, 1])
    fig.axes[0].plot(cos(t), exp(-0.1 * t) * sin(t))
    fig.axes[0].set_title("orbit")
    fig.axes[1].plot(t, cos(t))
    fig.axes[2].plot(t, exp(-0.1 * t) * sin(t))
    fig.axes[3].plot(t, exp(-0.1 * t))
    fig.axes[3].set_xlabel("time (s)")
    fig.tight_layout()
    fig.savefig("orbit-and-parts.svg")
```

`fig.axes` lists the axes in the order their letters first appear, row by row, so `A` is
`fig.axes[0]` and `D` is `fig.axes[3]`; matplotlib returns a dictionary with the letters as keys. A
`;` or a new line ends a row, and a list of lists of names, `[["orbit", "x"], ["orbit", "y"]]`, does
the same. `sharex`, `sharey` and the ratios are those of `subplots`.

`plt.figure()` starts with no axes at all. `fig.add_subplot(2, 2, 1)` adds axes in the first cell of
a grid of two rows and two columns, counted from 1 row by row, `fig.add_subplot(221)` is short for
it, and `fig.add_subplot(2, 2, (1, 3))` covers the cells from the first to the third. Each call may
name another grid. `fig.add_axes((left, bottom, width, height))` takes a box in parts of the
figure, from its lower left corner, for a plot inside a plot or one that no grid fits:

```python
from math import exp

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    hours = Array.linspace(0.0, 48.0, 400)
    counts = 900.0 * exp(-hours / 9.0) + 40.0
    fig = plt.figure(figsize=(7.0, 5.0))
    fig.add_subplot()
    fig.axes[0].plot(hours, counts)
    fig.axes[0].set_xlabel("time (h)")
    fig.add_axes((0.45, 0.45, 0.4, 0.38))
    fig.axes[-1].semilogy(hours, counts, color="C3")
    fig.axes[-1].set_title("the same, logarithmic")
    fig.savefig("decay.svg")
```

`plt.GridSpec(nrows, ncols, left=None, bottom=None, right=None, top=None, wspace=None, hspace=None,
width_ratios=[], height_ratios=[])` is a grid whose cells you take by row and column, as those of an
array, and hand to `fig.add_subplot`; `fig.add_gridspec` makes the same:

```python
from random import default_rng

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    rng = default_rng(7)
    x = rng.normal(0.0, 1.0, 500)
    y = 0.5 * x + rng.normal(0.0, 0.6, 500)
    fig = plt.figure(figsize=(6.0, 6.0))
    gs = plt.GridSpec(2, 2, wspace=0.05, hspace=0.05, width_ratios=[4, 1], height_ratios=[1, 4])
    fig.add_subplot(gs[1, 0])
    fig.axes[-1].scatter(x, y, s=8.0)
    fig.add_subplot(gs[0, 0])
    fig.axes[-1].hist(x, bins=25)
    fig.axes[-1].tick_params(labelbottom=False)
    fig.add_subplot(gs[1, 1])
    fig.axes[-1].hist(y, bins=25, orientation="horizontal")
    fig.axes[-1].tick_params(labelleft=False)
    fig.savefig("scatter-and-counts.svg")
```

`gs[0, :]` is the whole first row, `gs[1:, -1]` the last column from the second row on and `gs[2]`
the third cell, counted from 0 row by row. The edges are parts of the figure from its lower left
corner, so that two grids with `right=0.48` and `left=0.55` stand side by side.

- A grid with edges or gaps of its own stays as it is under `tight_layout`, which warns so, and
  `layout="constrained"` fills the figure with it whatever its edges are, both as in matplotlib.
- In matplotlib `add_subplot` and `add_axes` return the axes. Here the figure owns them, and the
  ones added last are `fig.axes[-1]`.
- Axes added later lie over those before them, on a white ground.
- `fig.tight_layout()` moves the axes of grids, several grids together when one's rows and columns
  divide the other's. It leaves the axes of `add_axes` where they are and warns that they may be in
  the way, as matplotlib does.
- `add_subplot` and `add_axes` take `facecolor`, the color inside the box: `facecolor="0.9"`.
- A grid or a mosaic inside another is not offered.

## Room for every label

With `layout="constrained"` a figure moves its axes each time it is saved, so that labels, titles,
legends outside the axes and colorbars do not overlap, and the axes of a row or a column keep one
size:

```python
from math import sin

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 6.0, 40)
    y = Array.linspace(0.0, 3.0, 20)
    wave = Array.zeros((20, 40))
    for i in range(20):
        for j in range(40):
            wave[i, j] = sin(x[j]) * sin(y[i])
    fig = plt.subplots(2, 2, figsize=(8.0, 5.0), layout="constrained")
    for k in range(4):
        fig.axes[k].pcolormesh(x, y, f64(k + 1) * wave)
        fig.axes[k].set_title(f"{k + 1} times the wave")
        fig.axes[k].set_ylabel("y (m)")
    fig.axes[1].colorbar(label="height (m)")
    fig.axes[3].colorbar(label="height (m)")
    fig.suptitle("One wave")
    fig.savefig("waves.svg")
```

- It works with shared axes, ratios, `subplot_mosaic`, `add_subplot` and a colorbar of the whole
  figure. Every box comes out within about a point of matplotlib's. Axes of `add_axes` stay where
  they are.
- `layout="tight"` calls `fig.tight_layout()` at each `savefig`, which leaves the same gap between
  all columns and keeps the room of a colorbar within its axes.
- `fig.subplots_adjust` has no say in a constrained figure, and warns so, and `fig.tight_layout()`
  ends its constrained layout, as in matplotlib.
- A figure too small for its labels keeps its axes in place, with matplotlib's `UserWarning`.
- It costs a copy of what the axes hold and two passes over their labels: a figure of four lines of
  a million points each is saved as a PNG file in 0.26 s, where one without a layout takes 0.12.
- `layout="compressed"` and the paddings of matplotlib's `ConstrainedLayoutEngine` are not offered.

## Ticks

Ticks point outwards from the bottom and the left. Many journals want them inside, on all four edges:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot([12.1, 13.4, 14.8, 16.2], [0.41, 0.38, 0.52, 0.74], "*", markersize=10)
    ax.minorticks_on()
    ax.tick_params(which="both", direction="in", top=True, right=True)
    ax.savefig("ticks.svg")
```

`direction` is `"in"`, `"out"` or `"inout"`; `bottom`, `top`, `left` and `right` turn the ticks of an
edge on or off. `which` picks the `"major"` ticks, those with numbers and the default, the `"minor"`
ones or `"both"`, and `axis` the `"x"` or the `"y"` axis. What a call leaves out stays as it was.
`minorticks_on` puts three or four ticks between two numbers, as matplotlib does; a logarithmic axis
has them always. `color` is the color of the ticks, `labelcolor` that of their numbers and `colors`
both; `labelsize` is the size of the numbers, and a larger one leaves room for fewer ticks.

`length` and `width` are those of the ticks, in points: 3.5 and 0.8 unless you say, 2 and 0.6 for
the minor ones. `pad` is the gap between a tick and its number, 3.5 points. `length=0` leaves the
ticks out and keeps the numbers, as under named bars:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.bar(["elliptical", "spiral", "irregular"], [13, 77, 3])
    ax.tick_params(axis="x", length=0, pad=6)
    ax.tick_params(axis="y", length=6, width=1.5)
    ax.set_ylabel("galaxies")
    ax.savefig("galaxy-types.svg")
```

The grid's settings of matplotlib's `tick_params` are not offered: `ax.grid` has them. A
[second axis](plot-second-axes.md) keeps its ticks outside.

`ax.grid(which="minor")` draws lines at the minor ticks, and `which="both"` at all of them, so a
paper's logarithmic plot is:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.loglog([1.0, 10.0, 100.0, 1000.0], [0.02, 0.35, 4.1, 52.0], "o-")
    ax.grid(color="0.6")
    ax.grid(which="minor", color="0.85", linewidth=0.5)
    ax.set_xlabel("frequency (Hz)", fontsize=12)
    ax.set_ylabel("power", color="C0", fontsize=12)
    ax.tick_params(axis="y", labelcolor="C0")
    ax.savefig("noise.svg")
```

Names too long to stand side by side fit when they are slanted:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    fig = plt.subplots()
    fig.axes[0].bar(["Betelgeuse", "Aldebaran", "Proxima Centauri"], Array([5.8, 0.4, 0.1]))
    fig.axes[0].tick_params(axis="x", rotation=30)
    fig.tight_layout()
    fig.savefig("stars.svg")
```

`rotation` is in degrees anticlockwise, and each name stays centred under its tick. `tight_layout`
makes room for them below the plot. To have the end of a name at its tick, give the ticks and names
yourself:
`ax.set_xticks([0, 1, 2], names, rotation=45, ha="right")`.

## The other edges

A matrix is read from its top left corner, so its columns are often numbered along the top:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    found = Array([[41.0, 3.0, 0.0], [5.0, 30.0, 2.0], [1.0, 4.0, 52.0]])
    kinds = ["star", "galaxy", "quasar"]
    ax = plt.axes()
    ax.imshow(found, cmap="Blues")
    ax.set_xticks([0.0, 1.0, 2.0], kinds)
    ax.set_yticks([0.0, 1.0, 2.0], kinds)
    ax.xaxis.tick_top()
    ax.xaxis.set_label_position("top")
    ax.set_xlabel("found as")
    ax.set_ylabel("is a")
    ax.savefig("confusion.svg")
```

- `tick_top` and `tick_right` move the ticks and their numbers, `tick_bottom` and `tick_left` move
  them back, and `set_label_position` moves the label alone. A title goes above all of them.
- `ax.tick_params(labeltop=True, labelright=True)` writes the numbers on both edges, and
  `top=True, right=True` draws the ticks there.
- `ax.xaxis.set_visible(False)` hides the ticks, the numbers, the label and the grid lines of one
  axis. The box stays; `ax.axis("off")` hides everything.
- `set_ticks_position` takes one edge. matplotlib's `"both"`, `"default"` and `"none"` are what
  `tick_params` does.

## Ticks by rule

`ax.xaxis` and `ax.yaxis` take a rule for where the ticks stand, as matplotlib's do. The rule holds
whatever range is shown, so it suits a plot whose data change, and `set_xticks` a fixed list:

```python
from math import sin

import byplot as plt
from ticker import AutoMinorLocator, MaxNLocator


def main() -> Raises[None, OSError | ValueError]:
    hours = Array.linspace(0.0, 72.0, 289)
    visitors = Array([round(4.0 + 3.0 * sin(hour / 3.82)) for hour in hours]).astype(f64)
    ax = plt.axes()
    ax.plot(hours, visitors)
    ax.xaxis.set_major_locator(plt.MultipleLocator(12.0))
    ax.xaxis.set_minor_locator(plt.MultipleLocator(3.0))
    ax.yaxis.set_major_locator(MaxNLocator(integer=True))
    ax.yaxis.set_minor_locator(AutoMinorLocator(2))
    ax.set_xlabel("time (h)")
    ax.set_ylabel("visitors")
    ax.savefig("visitors.svg")
```

| Rule | Ticks |
| --- | --- |
| `MultipleLocator(base=1.0, offset=0.0)` | At every multiple of `base`, moved by `offset` |
| `MaxNLocator(nbins=10, steps=[...], integer=False)` | At round numbers with at most `nbins` steps between them; with `integer=True` at whole numbers alone |
| `FixedLocator(locs, nbins=None)` | At the numbers of a list or an array; the range shown does not widen to hold them, as `set_xticks` has it. `nbins` thins them out |
| `LinearLocator(numticks=11)` | That many, from one end of the axis to the other |
| `NullLocator()` | None |
| `AutoMinorLocator(n=None)` | For `set_minor_locator`: `n` parts to each step between two major ticks, or four or five |

- All are in `ticker`, and all but `AutoMinorLocator` in `byplot` too, as in matplotlib.
- The last call wins: `set_major_locator` takes the place of `set_xticks` and the other way around,
  and so do `set_minor_locator` and `minorticks_on`.
- Axes that [share an axis](plotting.md#grids-of-plots) share its rule. Along names or dates
  the ticks keep their names or days.
- Months, weekdays and hours have [rules of their own](plot-dates.md#ticks-of-your-own) in
  `byplot.dates`. A program cannot write another rule yet.

## Numbers with a unit

`ax.xaxis.set_major_formatter` and `ax.yaxis.set_major_formatter` say how the numbers at the ticks
are written. The simplest is a pattern in which `{x}` stands for the number, with a [format
specification](types.md#indexing-slicing-and-methods) if you like; others are made by a struct of
`ticker`:

```python
import byplot as plt
from ticker import EngFormatter, PercentFormatter


def main() -> Raises[None, OSError | ValueError]:
    frequency = 10.0 ** Array.linspace(1.0, 5.0, 101)
    passed = 1.0 / (1.0 + (frequency / 2000.0) ** 2)
    fig = plt.subplots(1, 2, figsize=(9.0, 4.0))
    fig.axes[0].semilogx(frequency, passed)
    fig.axes[0].xaxis.set_major_formatter(EngFormatter("Hz"))
    fig.axes[0].yaxis.set_major_formatter(PercentFormatter(1.0))
    fig.axes[1].plot(Array([0.0, 1.0, 2.0, 3.0]), Array([20.0, 13.5, 7.0, 0.5]))
    fig.axes[1].xaxis.set_major_formatter("{x:.1f} km")
    fig.axes[1].yaxis.set_major_formatter("{x:.0f} °C")
    fig.savefig("units.svg")
```

| Formatter | Writes |
| --- | --- |
| `"{x:.1f} km"`, or `StrMethodFormatter("{x:.1f} km")` | The pattern with the number in the place of `{x}` and the tick's place in the row, from 0, in that of `{pos}`; `{{` and `}}` are braces |
| `PercentFormatter(xmax=100.0, decimals=None, symbol="%")` | The number as a percentage of `xmax`: with `PercentFormatter(1.0)` 0.25 is `25%` |
| `EngFormatter(unit="", places=None, sep=" ")` | An SI prefix and the unit: `2.5 MHz` |
| `FormatStrFormatter("%.1f m")` | A pattern in the style of C |
| `FixedFormatter(["low", "high"])` | The texts one after the other, whatever the numbers are; use it with a `FixedLocator` |
| `NullFormatter()` | Nothing: the ticks stay and their numbers go |

- `set_minor_formatter` takes the same for the shorter ticks, which have no numbers otherwise. Say
  where they stand with `set_minor_locator`: after `minorticks_on()` alone they get none.
- All are in `ticker`, and the last three in `byplot` too, as in matplotlib.
- The last call wins: names given to `set_xticks` or `set_yticks` afterwards take the place of the
  formatter, and ticks given without names keep it. Axes that
  [share an axis](plotting.md#grids-of-plots) share its formatter.
- An axis with a formatter shows no power of ten or offset at its end, except through
  `EngFormatter`'s prefixes.
- A pattern that does not suit a number, such as `"{x:d}"`, panics when the plot is drawn, where
  matplotlib raises `ValueError`.
- A function that writes the numbers, matplotlib's `FuncFormatter`, is not offered: write the texts
  yourself and give them with the ticks, `ax.set_xticks(places, names)`.

## The lines of the box

The box around a plot is four lines, as in matplotlib: `ax.spines["left"]`, `"right"`, `"bottom"`
and `"top"`. Without the two that carry no ticks a plot looks lighter:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    year = Array([2000.0, 2005.0, 2010.0, 2015.0, 2020.0, 2025.0])
    ax = plt.axes()
    ax.plot(year, Array([50.0, 180.0, 500.0, 2000.0, 4300.0, 6000.0]), "o-")
    for side in ["top", "right"]:
        ax.spines[side].set_visible(False)
    ax.set_ylabel("known exoplanets")
    ax.savefig("exoplanets.svg")
```

`set_position` moves a line, and the ticks of the left or the bottom one with it:
`("outward", 10.0)` is that many points outside the axes, `("axes", 0.5)` a part of the way across
or up, and `("data", 1.0)` a value. `"zero"` and `"center"` are short for `("data", 0.0)`
and `("axes", 0.5)`:

```python
import byplot as plt
from math import pi, sin


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(-pi, pi, 201)
    ax = plt.axes()
    ax.plot(x, sin(x))
    ax.spines["left"].set_position("zero")
    ax.spines["bottom"].set_position("zero")
    for side in ["top", "right"]:
        ax.spines[side].set_visible(False)
    ax.savefig("sine.svg")
```

`set_bounds(low, high)` draws a line only between two values, `set_color("none")` leaves it out, and
the lines are 0.8 points wide until `set_linewidth` says otherwise. For a third axis beside the
second, move the right line of another `twinx` outwards. matplotlib also takes a list of names,
`ax.spines[["top", "right"]]`, writes `ax.spines.top`, and changes the lines in a loop over
`ax.spines.values()`: here a loop over the names does all three.

## What is drawn over what

Each thing on a plot has a place in the order of drawing, a number, and what has a higher one covers
what has a lower one. The numbers are matplotlib's:

| `zorder` | What |
| --- | --- |
| 0 | Images of `imshow` and `pcolormesh` |
| 1 | Markers of `scatter`, bars, filled areas and bands, patches, arrows |
| 1.5 | The grid |
| 2 | Lines, error bars, contour lines, streamlines |
| 2.5 | The box, with its ticks and their numbers |
| 3 | Text and annotations |
| 5 | The legend |

`zorder` gives a thing another place. Markers of `scatter` go over a line with any number above 2:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    epochs = Array.linspace(0.0, 10.0, 11)
    flux = 2.0 + 0.3 * epochs
    ax.bar(epochs, flux, width=0.6, color="0.85")
    ax.plot(epochs, flux, color="k", linewidth=3.0)
    ax.scatter(epochs, flux, s=80.0, color="tab:orange", edgecolors="k", zorder=3)
    ax.grid(axis="y")
    ax.set_axisbelow(True)
    ax.savefig("order.svg")
```

`ax.set_axisbelow(True)` puts the grid at 0.5, under the bars here, `False` at 2.5, over the lines,
and `"line"` back at 1.5. The ticks stay where they are, where matplotlib moves them too.

These take `zorder`: `plot` and its logarithmic forms, `scatter`, `errorbar`, `bar`, `barh`, `hist`,
`hist2d`, `fill_between`, `step`, `axhline`, `axvline`, `axhspan`, `axvspan`, `hlines`, `vlines`,
`eventplot`, `axline`, `stairs`, `stackplot`, `fill_betweenx`, `imshow`, `pcolormesh`, `contour`,
`contourf`, `text`, `annotate`, `quiver`, `streamplot` and `boxplot`, whose median goes 0.1 higher
than the box. A patch takes its own: `ax.add_patch(plt.Circle((2.0, 3.0), 0.5, zorder=3))`. Two
things with the same number are drawn by kind: images, bars with areas and markers, lines, then
text, each in the order of the calls. matplotlib goes by the order of the calls alone, so give them
different numbers where they overlap.

## Insets

A small plot inside a plot shows a part of it larger, or something else beside it. Draw it as axes
of its own, then give it to the plot:

```python
from math import exp

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 10.0, 500)
    y = exp(-x) + 0.02 * exp(-50.0 * (x - 6.0) ** 2)
    ax = plt.axes()
    ax.plot(x, y)
    inset = plt.axes()
    inset.plot(x, y)
    inset.set_xlim(5.5, 6.5)
    inset.set_ylim(0.0, 0.03)
    ax.inset_axes([0.45, 0.45, 0.5, 0.5], inset)
    ax.indicate_inset_zoom(edgecolor="black")
    ax.savefig("faint.svg")
```

- `[0.45, 0.45, 0.5, 0.5]` is the left, the bottom, the width and the height of the box, in parts of
  the outer box. Its numbers and labels lie outside it.
- `indicate_inset_zoom` frames what the last inset shows and joins it to the frame. Leave it out for
  an inset that shows something else.
- matplotlib's `axins = ax.inset_axes(bounds)` makes the axes and `ax.indicate_inset_zoom(axins)`
  names them. In Baryon a value has one owner, so the inset is drawn first and given to the plot, as
  [second axes](plot-second-axes.md) are, and cannot be used afterwards.
- An inset lies over the legend, and cannot have axes attached itself.

## Units of one length

A circle drawn on axes of any shape comes out as an ellipse. Two calls keep it round:
`ax.axis("equal")` keeps the box and widens the x or the y range, and `ax.set_aspect("equal")` keeps
the ranges and narrows the box.

```python
from math import cos, pi, sin
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    turn = Array.linspace(0.0, 2.0 * pi, 200)
    fig = plt.subplots(1, 2, figsize=(9.0, 4.0))
    for k in range(2):
        fig.axes[k].plot(1.5 * cos(turn) - 0.9, 1.2 * sin(turn), label="orbit")
        fig.axes[k].plot(Array([0.0]), Array([0.0]), "yo", label="Sun")
    fig.axes[0].axis("equal")
    fig.axes[1].set_aspect("equal")
    fig.axes[1].legend(title="Around the Sun", ncols=2, loc="upper center")
    fig.savefig("orbit.png")
```

`set_aspect` also takes a number, how many times as long as a unit of x a unit of y is, and
`adjustable="datalim"`, which widens a range as `axis("equal")` does. `"auto"` undoes either.

Among linked axes `axis("equal")` widens the range that is not shared, and panics when both are, as
matplotlib raises `RuntimeError`.

A range that `set_xlim` or `set_ylim` fixed stays fixed after `axis("equal")`, `"scaled"`,
`"image"`, `"auto"` and `"tight"`, where matplotlib goes back to the data's. Fix the range after
`axis` and both draw one picture.

## Steps, bands and lines

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    hours = Array.linspace(0.0, 23.0, 24)
    ax.step(hours, (hours - 12.0) ** 2, where="mid", label="counts")
    ax.axvspan(9.0, 17.0, color="orange", alpha=0.3, label="day")
    ax.hlines(Array([20.0, 60.0]), 2.0, 22.0, colors="k", linestyles="--")
    ax.vlines([9, 17], 0, [9, 25], colors="k")
    ax.legend()
    ax.savefig("levels.svg")
```

`where="pre"`, the default, holds each `y[i]` before its `x[i]`, `"post"` after it, and `"mid"` on
both sides, changing halfway between two points, which suits counts in bins. `ax.plot(x, y,
drawstyle="steps-mid")` draws the same.

A band crosses the whole axes, whatever range they show, and widens the range only in the direction
it marks. In matplotlib a band with a `color` also has an edge of that color a point wide; here it
has none. `hlines` and `vlines` draw every line in one color, where matplotlib takes a color for
each. Ends may be one number for all the lines or one for each, and the lines stop at them, however
wide they are.

## Marks at moments

`eventplot` draws a short line at each moment of a list, such as the photons of a source or the
spikes of a nerve, and a row of them for each array:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    first = Array([0.3, 0.9, 1.0, 1.1, 2.4, 3.8])
    second = Array([0.5, 1.9, 2.0, 2.2, 3.1])
    both = Array([0.3, 0.5, 0.9, 1.0, 1.1, 1.9, 2.0, 2.2, 2.4, 3.1, 3.8])
    ax = plt.axes()
    ax.eventplot([first, second, both], colors=["C0", "C1", "k"], linelengths=[0.8, 0.8, 0.4])
    ax.set_yticks([0.0, 1.0, 2.0], ["detector 1", "detector 2", "both"])
    ax.set_xlabel("time (s)")
    ax.savefig("photons.svg")
```

The first row is at 0 and the others are `lineoffsets` apart; one array alone is at `lineoffsets`.
`linelengths` is the whole length of a line, whose middle is on its row, and
`orientation="vertical"` lets the moments run up the plot.

`colors` or `lineoffsets` may be a list with a value for each row. `linelengths`, `linewidths`,
`alpha` and `linestyles` are then lists too, or left out, where matplotlib also takes one number for
all rows beside a list of colors. The moments are numbers: a list of dates is not taken yet.

## Areas and lines without ends

```python
from random import default_rng
from stats import histogram

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    years = Array.linspace(1990.0, 2020.0, 7)
    optical = Array([5.0, 7.0, 9.0, 12.0, 14.0, 15.0, 18.0])
    radio = Array([2.0, 2.5, 4.0, 4.5, 6.0, 9.0, 11.0])
    rng = default_rng(1)
    seen = rng.normal(20.0, 0.3, 300)
    fig = plt.subplots(1, 3, figsize=(12.0, 4.0))
    fig.axes[0].stackplot(years, [optical.copy(), radio.copy()], labels=["optical", "radio"])
    fig.axes[0].legend(loc="upper left")
    counts, edges = histogram(seen, 15)
    fig.axes[1].stairs(counts, edges, label="brightness")
    fig.axes[1].legend()
    fig.axes[2].scatter(optical, radio)
    fig.axes[2].axline((0.0, 0.0), slope=1.0, color="k", linestyle=":", label="as many")
    fig.axes[2].legend()
    fig.savefig("wavebands.svg")
```

- `stackplot` takes a list of curves or an array with a row for each. `baseline="sym"` lays the
  whole evenly about 0, and `"wiggle"` and `"weighted_wiggle"` choose a lowest edge that keeps the
  others calm. Along dates, `x` is an `Array[datetime, 1]`.
- `stairs` needs one edge more than values. A value of NaN leaves a gap, `fill=True` fills the
  steps, `baseline=None` leaves out the lines down at both ends, and `orientation="horizontal"`
  lays them on their side.
- `stackplot(hatch=["//", "", "x"])` lays [patterns](plot-patches.md#patterns) over the areas, taken
  in turn.
- `axline` goes from edge to edge whatever range is shown, and the range holds the points you give.
  Two points also work on [logarithmic axes](plotting.md#logarithmic-axes), where the line is
  straight on the page; a `slope` does not, as in matplotlib.
- `fill_betweenx` takes the arguments of
  [`fill_between`](plotting.md#error-bars-filled-areas-and-text), `where`, `step` and
  `interpolate` among them.
- `ecdf` shows all of the data with no bins to choose: where the line crosses 0.5 is the median.
  `complementary=True` draws the part that is greater, and `weights` says how much each element
  counts. Equal elements make one step, so there is no `compress`.

Where one curve is above another, in two colors that meet where the curves cross:

```python
import byplot as plt
from math import sin


def main() -> Raises[None, OSError | ValueError]:
    day = Array.linspace(0.0, 12.0, 25)
    supply = Array([4.0 + 2.0 * sin(0.8 * one) for one in day])
    demand = Array.fill(25, 4.0)
    ax = plt.axes(facecolor="0.95")
    ax.fill_between(
        day, supply, demand, where=supply > demand, interpolate=True, color="C2", label="spare"
    )
    ax.fill_between(
        day, supply, demand, where=supply < demand, interpolate=True, color="C3", label="short"
    )
    ax.plot(day, supply, "k")
    ax.legend()
    ax.savefig("spare-and-short.svg")
```

Without `interpolate=True` each area ends at the last point that `where` holds for, which leaves a
white wedge at every crossing. The range shown holds the crossings, which matplotlib's leaves out.

Two sets of data compared, and a day's forecast whose values hold for three hours each:

```python
from random import default_rng

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    rng = default_rng(5)
    fig = plt.subplots(1, 2, figsize=(9.0, 4.0))
    fig.axes[0].ecdf(rng.normal(10.0, 2.0, 200), label="before")
    fig.axes[0].ecdf(rng.normal(12.0, 3.0, 80), label="after")
    fig.axes[0].legend()
    hours = Array.linspace(0.0, 24.0, 9)
    low = Array([8.0, 7.0, 7.5, 11.0, 15.0, 16.0, 13.0, 10.0, 9.0])
    fig.axes[1].fill_between(hours, low, low + 3.0, step="post", alpha=0.4)
    fig.axes[1].set_ylabel("temperature (°C)")
    fig.savefig("steps-of-data.svg")
```

- `fill` joins the last corner to the first. `ax.fill(x, y, "r")` colors the inside alone, and
  `color="r"` the edge too; `facecolor` and `edgecolor` name one of them, and `"none"` leaves it
  out. `alpha` holds for both, where a [patch](plot-patches.md) keeps its edge opaque. The corners
  of the edge are round, where matplotlib's are pointed. A call fills one polygon.

```python
from math import cos, pi, sin

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    angles = Array([0.5 * pi + 0.8 * pi * k for k in range(5)])
    x = Array([cos(angle) for angle in angles])
    y = Array([sin(angle) for angle in angles])
    ax = plt.axes()
    ax.fill(x, y, facecolor="gold", edgecolor="k", linewidth=2.0, label="star")
    ax.fill([0.5, 1.0, 1.0], [0.8, 0.8, 1.0], "C0", alpha=0.5)
    ax.set_aspect("equal")
    ax.legend(loc="lower right")
    ax.savefig("filled-star.svg")
```

## Legends

The box of a legend has round corners and lets a fifth of what it covers show through, as
matplotlib's has. `fancybox=False` leaves the corners square, as journals often want them, and
`framealpha=1` hides what lies below.

A legend names lines, markers and bands first and what `bar` and `errorbar` drew after them, as
matplotlib's does. `ncols` fills each column before the next. `frameon=False` leaves out the white box,
and `fontsize` sizes the labels and the space around them.

`handles` lists the entries yourself, in place of what is drawn, for ten lines that need three names
or a color that stands for a group:

| Entry | Shows |
| --- | --- |
| `plt.Line2D([0], [0], *, color="C0", linewidth=1.5, linestyle="-", marker="", markersize=6.0, markeredgewidth=1.0, markeredgecolor="", markerfacecolor="", alpha=1.0, label="")` | A line, or with a `marker` and `linestyle=""` a marker alone |
| `plt.Patch(color="", facecolor="", edgecolor="", fill=True, linewidth=1.0, alpha=1.0, hatch="", label="")` | A filled box |

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 10.0, 50)
    ax = plt.axes()
    for k in range(6):
        ax.plot(x, f64(k) * x, color="C0" if k < 3 else "C3", linewidth=1.0)
    ax.axvspan(4.0, 6.0, color="0.85")
    ax.legend(
        handles=[
            plt.Line2D([0], [0], color="C0", linewidth=3.0, label="slow"),
            plt.Line2D([0], [0], color="C3", linewidth=3.0, label="fast"),
            plt.Patch(color="0.85", label="no data"),
        ],
        loc="upper left",
    )
    ax.savefig("groups.svg")
```

- `ax.legend(handles, ["slow", "fast"])` names the entries in place of their own labels.
- The two lists of points that `Line2D` takes first are there as in matplotlib, and a legend shows
  none of them. Each entry is a handle for the legend, and lines and boxes stand in one list.
- A `plt.Circle` or another [patch](plot-patches.md) shows as a box of its colors, as in matplotlib.
- `plot` gives back no line, so `handles=[line]` with one it drew is not offered: give it a `label`.
