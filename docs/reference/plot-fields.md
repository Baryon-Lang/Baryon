# Plotting values over a plane

Contours, colored cells and arrows: how to draw a potential, a spectrogram or a flow. This page
continues [Plotting](plotting.md), which covers the `byplot` module that draws the plots
([decision 0046](../decisions/0046-plotting.md)). Names, defaults and results are matplotlib's.

| Method | Does | matplotlib |
| --- | --- | --- |
| `ax.contour(x, y, Z, levels=Array.zeros(0), colors="", cmap="viridis", linewidths=1.5)` | Draws a line wherever `Z` crosses each level | `Axes.contour` |
| `ax.clabel(CS, levels=Array.zeros(0), *, fontsize=10.0, inline=True, inline_spacing=5.0, colors="", fmt="")` | Writes the levels on the lines `CS`, what `contour` returned | `Axes.clabel` |
| `ax.contourf(x, y, Z, levels=Array.zeros(0), cmap="viridis", alpha=1.0, *, extend="neither")` | Fills the bands between neighbouring levels, and with `extend` what lies past them | `Axes.contourf` |
| `ax.pcolormesh(X, Y, C, cmap="viridis", vmin=None, vmax=None, alpha=1.0)` | Draws a colored cell for each element of `C` | `Axes.pcolormesh` |
| `ax.quiver(X, Y, U, V, C=None, *, angles="uv", scale=None, scale_units="width", width=None, pivot="tail", color="k", cmap="viridis", alpha=1.0)` | Draws an arrow at each point | `Axes.quiver` |
| `ax.colorbar(label="")` | Shows the colors of the last of them, or of the last image, beside the axes | `Figure.colorbar(cs, ax=ax)` |

A field and its potential, side by side:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(-2.0, 2.0, 40)
    y = Array.linspace(-1.5, 1.5, 30)
    X, Y = Array.meshgrid(x, y)
    V = X * X - Y * Y
    fig = plt.subplots(1, 2, figsize=(11.0, 4.5))
    fig.axes[0].contourf(X, Y, V, 20, cmap="RdBu_r")
    fig.axes[0].contour(X, Y, V, colors="k", linewidths=0.5)
    fig.axes[0].colorbar(label="V")
    ex = -2.0 * X
    ey = 2.0 * Y
    fig.axes[1].quiver(X[::3, ::3], Y[::3, ::3], ex[::3, ::3], ey[::3, ::3])
    fig.savefig("field.png")
```

## Where the values are

`Z[i, j]` is the value in row `i` and column `j`: rows go up the plot and columns across it. Say
where they are in one of three ways:

- `x` and `y` with one dimension: column `j` is at `x[j]` and row `i` at `y[i]`.
- `X` and `Y` with two, as `Array.meshgrid(x, y)` makes them: the value is at `(X[i, j], Y[i, j])`.
  `contour`, `contourf` and `quiver` take any grid here, such as one in polar coordinates,
  `R * cos(T)` and `R * sin(T)`.
- `Z` alone: column `j` is at `j` and row `i` at `i`.

## Levels

With no `levels`, `contour` and `contourf` pick about seven at round values, as matplotlib does.
A whole number asks for about that many, `ax.contourf(X, Y, V, 20)`, and an array gives them,
`levels=Array.linspace(-1.0, 1.0, 21)` or a list, `levels=[0.1, 0.5, 0.9]`; they must rise.

A colorbar after `contourf` shows its bands, with a tick at each level, or at every second, third
and so on when there are more than ten. Levels that are not evenly apart get bands of one height.

`extend` colors what lies past the levels too: `"min"` what is at or below the first in the
colormap's first color, `"max"` what is above the last in its last, and `"both"` the two. The
colorbar then has a pointed end there. `ax.colorbar(extend="max")` gives one to the colors of an
image whose `vmax` cuts some values off.

## The level on each line

`clabel` writes its value on each contour line, along the line, and breaks the line under it:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(-3.0, 3.0, 61)
    X, Y = Array.meshgrid(x, x)
    ax = plt.axes()
    ax.contourf(X, Y, X * Y, levels=[-2.0, 0.0, 2.0], extend="both", cmap="RdBu_r", alpha=0.4)
    lines = ax.contour(X, Y, X * Y, levels=[-4.0, -2.0, 2.0, 4.0], colors="k")
    ax.clabel(lines, fmt="%.0f m/s", fontsize=9)
    ax.savefig("flow.svg")
```

- `levels`, an array or a list, picks some of `lines.levels`; every line is labelled without it.
- `fmt` is a format of Python's `%`, or a function from the level to its text:
  `ax.clabel(lines, fmt=percent)`. Without it a label has the decimals that tell the levels apart.
- A line takes its labels from one call: a second `clabel` on the same line writes over it without a
  break. Name other `levels` in each call.
- A label goes on the straightest stretch of a line, not too near another. A line too short for its
  label has none.
- `inline=False` leaves the line whole, and `inline_spacing` is the room on each side of a label,
  in hundredths of an inch.

## Cells

`pcolormesh` is for cells that are not all of one size, or whose middles are known; `imshow` is for a
picture. `X` and `Y` are the edges of the cells, one more than there are columns and rows, or their
middles, as many, and then an edge is halfway between two middles. A NaN cell is left clear.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    hours = Array([0.0, 1.0, 3.0, 7.0])  # the edges of three columns
    depth = Array([0.0, 10.0, 50.0])  # the edges of two rows
    temperature = Array([[14.0, 15.5, 17.0], [9.0, 9.2, 9.1]])
    ax = plt.axes()
    ax.pcolormesh(hours, depth, temperature, cmap="plasma")
    ax.colorbar(label="temperature (C)")
    ax.savefig("depth.svg")
```

The cells are drawn as an image with sharp edges, so a mesh takes little of a file. Cells that come
out unequal on the page, because they are or because an axis is logarithmic, are laid out on 1,200
places across or up, finer than the pixels of a default figure.

## Arrows

An arrow starts at `(X, Y)` and points along `(U, V)` **on the page**: `U == V` is 45 degrees
whatever the axes show. Its length is measured against the longest arrows, so they do not run into
each other. For vectors in the units of the axes, from `(x, y)` to `(x + u, y + v)`, say so:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.quiver(0.0, 0.0, 3.0, 1.0, angles="xy", scale_units="xy", scale=1.0, color="C0")
    ax.quiver(0.0, 0.0, 1.0, 2.0, angles="xy", scale_units="xy", scale=1.0, color="C1")
    ax.set_xlim(0.0, 4.0)
    ax.set_ylim(0.0, 3.0)
    ax.savefig("vectors.svg")
```

- `scale` is how much of `U` and `V` one unit of length holds, so a **larger** one makes **shorter**
  arrows. The unit is the width of the axes, or `scale_units`: `"height"`, `"inches"`, `"dots"`,
  `"x"`, `"y"` or `"xy"`.
- `width` is the shaft's, as a part of the axes' width, about 0.003.
- `pivot` is the part of the arrow at its point: `"tail"`, `"middle"` or `"tip"`.
- `C`, a value for each arrow, colors them through `cmap`: `ax.quiver(X, Y, U, V, hypot(U, V))`.
- An arrow with a NaN part is left out. The range shown holds the points, not the tips, as
  matplotlib's does; `set_xlim` makes room.

## Logarithmic colors

Counts in an image of the sky run from a few to many thousands, and evenly spread colors show only
the brightest. `norm="log"` spreads the colors over the logarithms, as matplotlib's `LogNorm` does, in
`imshow`, `pcolormesh`, `hist2d` and `scatter` with `c`. The colorbar shows the values themselves,
with a tick at each power of ten:

```python
import byplot as plt
from math import exp


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(-3.0, 3.0, 61)
    counts = Array([[5.0 + 2000.0 * exp(-3.0 * (a * a + b * b) ** 0.5) for a in x] for b in x])
    ax = plt.axes()
    ax.imshow(counts, norm="log", vmin=5, vmax=2000, origin="lower", cmap="inferno")
    ax.colorbar(label="counts")
    ax.savefig("galaxy.png")
```

`vmin` and `vmax` are values, not logarithms, and default to the smallest and largest above 0. A
value at or below 0 has no logarithm and is left clear. For the stretches astronomers use, `asinh`
and square root among them, draw with
[`imshow_norm`](astrobaryon-visualization.md#normalizing-and-drawing), whose colorbar shows the values too.

## What differs from matplotlib

- `contour` returns its lines, for `clabel`; the others return nothing:
  `cs = ax.contourf(...)` then `fig.colorbar(cs, ax=ax)` is `ax.contourf(...)` then `ax.colorbar()`.
- `clabel` places its labels when the figure is written, so limits and sizes set after it count too.
  Its `fmt` is not a dictionary, since a number with a fraction cannot be a key: give a function.
  Where several stretches of a line are equally straight, it can pick another than matplotlib.
- `pcolormesh` draws straight rows and columns. A slanted or polar grid panics; `contourf` draws it.
- `ax.colorbar()` shows what was drawn last when it is called, and goes on showing it.
- `norm` is `"linear"` or `"log"`; `SymLogNorm`, `PowerNorm` and `BoundaryNorm` are not built yet.
- `shading="gouraud"`, `streamplot`, `quiverkey`, and `quiver`'s
  `units` and head sizes are not built yet.
