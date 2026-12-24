# Laying plots out

Axes that share a range, a plot over its residuals, circles that look round, steps, bands and
legends in columns. This page continues [Plotting](plotting.md), which covers the `byplot` module
([decision 0046](../decisions/0046-plotting.md)). Names, defaults and results are matplotlib's.

| Call | Does | matplotlib |
| --- | --- | --- |
| `plt.subplots(nrows, ncols, figsize, *, sharex=False, sharey=False, height_ratios=[], width_ratios=[])` | A grid whose axes share x, y or both, with rows and columns of the sizes you give | `pyplot.subplots` |
| `ax.axis("equal")`, `ax.set_aspect("equal")` | Makes a unit of x and of y the same length, by widening a range or by narrowing the box | `Axes.axis`, `Axes.set_aspect` |
| `ax.axis("off")`, `ax.set_axis_off()` | Hides the box, the ticks and the labels; `ax.axis("on")` shows them | `Axes.axis`, `Axes.set_axis_off` |
| `ax.step(x, y, fmt="", *, where="pre", color="", linewidth=1.5, linestyle=None, label="", alpha=1.0)` | Draws level steps | `Axes.step` |
| `ax.axvspan(xmin, xmax, ymin=0.0, ymax=1.0, color="C0", alpha=1.0, label="")`, `ax.axhspan(ymin, ymax, ...)` | Fills a band up, or across, the axes | `Axes.axvspan`, `Axes.axhspan` |
| `ax.hlines(y, xmin, xmax, colors="C0", linestyles="solid", label="", *, linewidth=1.5, alpha=1.0)`, `ax.vlines(x, ymin, ymax, ...)` | Draws a line at each value, between two ends | `Axes.hlines`, `Axes.vlines` |
| `ax.legend(loc="best", *, title="", ncols=1, frameon=True, fontsize=10.0)` | A legend with a title, in columns, with or without its box | `Axes.legend` |
| `fig.subplots_adjust(left=None, bottom=None, right=None, top=None, wspace=None, hspace=None)` | Moves the edges of the grid and sets the gaps in it | `Figure.subplots_adjust` |
| `ax.tick_params(axis="both", *, which="major", direction="", bottom=None, top=None, left=None, right=None, labelbottom=None, labelleft=None)` | Says where the ticks stand, which way they point and whether they have numbers | `Axes.tick_params` |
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
row has numbers along x, and only the left column along y. matplotlib's `"row"` and `"col"`, which
share within one row or column, are not offered yet. Linked axes of different lengths each choose
their own ticks in the range they share, where matplotlib gives all of them the first one's choice.

`height_ratios=[3, 1]` makes the first row three times as tall as the second, and `width_ratios`
does the same for columns. The gaps between them stay as they were. `fig.tight_layout()` works with
both. `fig.subplots_adjust(hspace=0)` closes the gap, so that the residuals touch the fit: `hspace` and
`wspace` are parts of an axes' height and width, and `left`, `right`, `bottom` and `top` places in the
figure from 0 to 1. A label that reaches into the axes below or beside it is then hidden behind them,
as in matplotlib. A row of plots that share an axis needs its numbers once:
`ax.tick_params(labelbottom=False)` leaves them out.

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
has them always. Other settings of matplotlib's `tick_params`, such as `length` and `labelsize`, are
not offered, and neither are `top` and `right` numbers. A [second axis](plot-second-axes.md) keeps its
ticks outside.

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
    ax.legend()
    ax.savefig("levels.svg")
```

`where="pre"`, the default, holds each `y[i]` before its `x[i]`, `"post"` after it, and `"mid"` on
both sides, changing halfway between two points, which suits counts in bins.

A band crosses the whole axes, whatever range they show, and widens the range only in the direction
it marks. In matplotlib a band with a `color` also has an edge of that color a point wide; here it
has none. `hlines` and `vlines` draw every line in one color, where matplotlib takes a color for
each. Ends may be one number for all the lines or one for each.

A legend names lines, markers and bands first and what `bar` and `errorbar` drew after them, as
matplotlib's does. `ncols` fills each column before the next. `frameon=False` leaves out the white box,
and `fontsize` sizes the labels and the space around them.
