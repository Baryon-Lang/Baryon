# Plotting values over a plane

Contours, colored cells, arrows and streamlines: how to draw a potential, a spectrogram or a flow. This page
continues [Plotting](plotting.md), which covers the `byplot` module that draws the plots
([decision 0046](../decisions/0046-plotting.md)). Names, defaults and results are matplotlib's.

| Method | Does | matplotlib |
| --- | --- | --- |
| `ax.contour(x, y, Z, levels=Array.zeros(0), colors="", cmap="viridis", linewidths=1.5, *, norm="linear", vmin=None, vmax=None, linestyles="", alpha=1.0)` | Draws a line wherever `Z` crosses each level, colored as `contourf` colors its bands or all in `colors` | `Axes.contour` |
| `ax.clabel(CS, levels=Array.zeros(0), *, fontsize=10.0, inline=True, inline_spacing=5.0, colors="", fmt="")` | Writes the levels on the lines `CS`, what `contour` returned | `Axes.clabel` |
| `ax.contourf(x, y, Z, levels=Array.zeros(0), cmap="viridis", alpha=1.0, *, extend="neither", norm="linear", vmin=None, vmax=None, hatches=None, colors="")` | Fills the bands between neighbouring levels, and with `extend` what lies past them, with [patterns](#patterns-over-the-bands) if asked, in [colors by logarithms](#logarithmic-colors) or [another scale](#other-scales-of-color) | `Axes.contourf` |
| `ax.pcolormesh(X, Y, C, cmap="viridis", vmin=None, vmax=None, alpha=1.0)` | Draws a colored cell for each element of `C`; with `X` and `Y` of two dimensions the cells may be [slanted](#slanted-cells) | `Axes.pcolormesh` |
| `ax.hexbin(x, y, C=None, gridsize=100, bins=None, *, xscale="linear", yscale="linear", extent=None, cmap="viridis", norm="linear", vmin=None, vmax=None, alpha=1.0, linewidths=1.0, edgecolors="face", reduce_C_function=mean, mincnt=None)` | Counts points in the cells of [a honeycomb](#points-in-a-honeycomb) | `Axes.hexbin` |
| `ax.quiver(X, Y, U, V, C=None, *, angles="uv", scale=None, scale_units="width", width=None, pivot="tail", color="k", cmap="viridis", alpha=1.0, headwidth=3.0, headlength=5.0, headaxislength=4.5)` | Draws an arrow at each point | `Axes.quiver` |
| `ax.quiverkey(Q, X, Y, U, label, *, angle=0.0, coordinates="axes", color="", labelsep=0.1, labelpos="N", labelcolor="k")` | Draws an arrow that says how long `U` is on `Q`, what `quiver` returned | `Axes.quiverkey` |
| `ax.streamplot(x, y, u, v, density=1.0, linewidth=1.5, color="", cmap="viridis", *, arrowsize=1.0, arrowstyle="-\|>", minlength=0.1, start_points=Array.zeros((0, 2)), maxlength=4.0, integration_direction="both", broken_streamlines=True, num_arrows=1)` | Draws the lines a flow follows | `Axes.streamplot` |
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

A band has the color of the value in the middle between its levels, from the first level to the
last, or from `vmin` to `vmax` where you give them, so that two plots with different levels can
have the same colors.

A line of `contour` has the color of its level on the same scale. With `colors="k"` all are of one
color, and those at negative levels are dashed; `linestyles="solid"`, `"--"`, `":"` or `"-."` draws
every line that way, whatever its level or color. `alpha` lets what is below show through.

`extend` colors what lies past the levels too: `"min"` what is at or below the first in the
colormap's first color, `"max"` what is above the last in its last, and `"both"` the two. The
colorbar then has a pointed end there. `ax.colorbar(extend="max")` gives one to the colors of an
image whose `vmax` cuts some values off.

## Patterns over the bands

`hatches` lays [a pattern](plot-patches.md#patterns) over each band of `contourf`, from the lowest
up and in turn when there are fewer patterns than bands. `colors="none"` leaves only the patterns,
so that dots can mark where the field under them is significant:

```python
from math import cos, exp, sin

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 6.0, 80)
    y = Array.linspace(0.0, 4.0, 60)
    X, Y = Array.meshgrid(x, y)
    change = sin(X) * cos(Y)
    p = exp(-4.0 * abs(change))
    ax = plt.axes()
    ax.contourf(x, y, change, 10, cmap="RdBu_r")
    ax.colorbar(label="change (K)")
    ax.contourf(x, y, p, [0.0, 0.05], colors="none", hatches=[".."])
    ax.savefig("significant.svg")
```

`""` leaves a band plain, where matplotlib also takes `None`. The patterns are black and as opaque
as the bands, and a colorbar shows them too. What `extend` adds counts as a band of its own.

`colors` is one color for every band, where matplotlib also takes a list with one for each; a
colormap is then not used.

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

### Slanted cells

With `X` and `Y` of two dimensions, `(X[i, j], Y[i, j])` is a corner of a cell, one more each way
than `C` has rows and columns, or the middle of cell `(i, j)`, as many. The cells may then have four
sides of any slant. A disk around a star, known by radius and angle:

```python
import byplot as plt
from math import cos, pi, sin


def main() -> Raises[None, OSError | ValueError]:
    radius, angle = Array.meshgrid(Array.linspace(0.5, 3.0, 26), Array.linspace(0.0, 2.0 * pi, 121))
    speed = -sin(angle) / radius ** 0.5  # towards us or away, for a disk seen from its side
    ax = plt.axes()
    ax.pcolormesh(radius * cos(angle), radius * sin(angle), speed, cmap="RdBu_r")
    ax.colorbar(label="speed")
    ax.set_aspect("equal")
    ax.savefig("disk.png")
```

Where cells lie over each other, the later row shows. A cell with a corner that is NaN or infinite
is left out.

## Points in a honeycomb

A catalog has more stars than markers can show. `hexbin` lays a honeycomb over the points,
`gridsize` cells wide, and colors each cell by how many points it holds. The middle of a hexagon is
about as far from all of its points, so the pattern shows less of the grid than squares do:

```python
import byplot as plt
from random import default_rng


def main() -> Raises[None, OSError | ValueError]:
    rng = default_rng(7)
    color = rng.normal(0.9, 0.25, 50_000)
    magnitude = 4.0 * color + rng.normal(3.0, 0.8, 50_000)
    speed = 30.0 * color + rng.normal(0.0, 12.0, 50_000)
    fig = plt.subplots(1, 2, figsize=(11.0, 4.5))
    fig.axes[0].hexbin(color, magnitude, gridsize=40, bins="log", cmap="inferno")
    fig.axes[0].colorbar(label="stars")
    fig.axes[1].hexbin(color, magnitude, speed, 40, mincnt=5)
    fig.axes[1].colorbar(label="mean speed (km/s)")
    for k in range(2):
        fig.axes[k].set_xlabel("color (mag)")
        fig.axes[k].set_ylabel("magnitude")
        fig.axes[k].invert_yaxis()
    fig.savefig("stars.png")
```

- `bins="log"` spreads the colors over the logarithms of the counts, as `norm="log"` does, and
  leaves empty cells clear. `mincnt` leaves cells with fewer points clear.
- With `C`, a value for each point, a cell shows the mean of its values. `reduce_C_function` is a
  function of your own that makes one number of them: `def total(values: Array[f64, 1]) -> f64`.
- `gridsize=(across, up)` sets both directions. `extent=(left, right, bottom, top)` counts only what
  is inside.
- Points, bars and lines lie on top of the cells, whichever was drawn first; `zorder` changes that.
- `xscale="log"` and `yscale="log"` set logarithmic axes, on which the honeycomb is even; `extent`
  then holds logarithms.

Counting costs one pass over the points: 5 million take 0.2 s, where matplotlib takes 0.5.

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
- `width` is the shaft's, as a part of the axes' width, about 0.003. `headwidth`, `headlength` and
  `headaxislength`, where the shaft meets the head, count in widths of the shaft. All three 0 leave
  the heads out, as for a polarization, which has a direction but no sense.
- `pivot` is the part of the arrow at its point: `"tail"`, `"middle"` or `"tip"`.
- `C`, a value for each arrow, colors them through `cmap`: `ax.quiver(X, Y, U, V, hypot(U, V))`.
- An arrow with a NaN part is left out. The range shown holds the points, not the tips, as
  matplotlib's does; `set_xlim` makes room.

`quiverkey` says how long an arrow is. Give it what `quiver` returned, a place, a length and a
label:

```python
import byplot as plt
from math import cos, pi, sin


def main() -> Raises[None, OSError | ValueError]:
    X, Y = Array.meshgrid(Array.arange(0, 2 * pi, 0.4), Array.arange(0, 2 * pi, 0.4))
    ax = plt.axes()
    Q = ax.quiver(X, Y, cos(X), sin(Y))
    ax.quiverkey(Q, 0.9, 1.05, 2, "2 m/s", labelpos="E")
    ax.savefig("key.svg")
```

- The place is a part of the axes' width and height from the lower left corner, and may lie outside,
  as 1.05 does here. `coordinates="figure"` takes parts of the whole figure, `"data"` the units of
  the axes, and `"inches"` inches from the figure's lower left corner.
- `labelpos` is the side the label is on: `"N"` above, `"S"` below, `"E"` right or `"W"` left.
- `angle` turns the arrow, and `color`, `labelcolor` and `labelsep`, in inches, style it.

## Streamlines

`streamplot` draws the lines that something carried by the flow would follow, evenly spread over the
plot, each with an arrow for the way it goes. Arrows show how fast a flow is at each point; lines
show where it leads, so they suit magnetic fields, winds and orbits in phase space:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(-3.0, 3.0, 100)
    X, Y = Array.meshgrid(x, x)
    U = -1.0 - X * X + Y
    V = 1.0 + X - Y * Y
    speed = (U * U + V * V) ** 0.5
    fig = plt.subplots(1, 2, figsize=(11.0, 4.5))
    fig.axes[0].streamplot(X, Y, U, V, density=(0.5, 1.0))
    fig.axes[1].streamplot(X, Y, U, V, color=speed, linewidth=3.0 * speed / speed.max())
    fig.axes[1].colorbar(label="speed")
    fig.savefig("streams.png")
```

- `x` and `y` are where the columns and rows of `u` and `v` are, as arrays of one dimension or as
  `Array.meshgrid` makes them. Both rise in equal steps, or the call panics.
- `density` is how close the lines come: 1 for about 30 across and 30 up, more for more lines, or a
  pair, `density=(0.5, 1.0)`, for each direction. The time to draw grows with its square.
- `linewidth` and `color` are one for all lines, or an array like `u` that changes along them. The
  values of `color` go through `cmap`, from their least to their largest, and `ax.colorbar()` shows
  them. A file then holds each piece of a line on its own, about 100 bytes a piece.
- `start_points=Array([[0.0, 1.0], [2.0, 0.5]])` draws only the lines through these points.
- `integration_direction` is `"both"`, `"forward"` or `"backward"` from where a line starts;
  `maxlength` is the longest a line gets and `minlength` the shortest kept, in widths of the axes.
- Lines end where they would run into each other; `broken_streamlines=False` lets them go on.
- `arrowstyle` is one of [an annotation's](plot-annotations.md), `arrowsize` a factor on its
  size, and `num_arrows` how many a line gets, 0 for none.
- A line ends where the velocity is NaN, infinite or 0.

## Logarithmic colors

Counts in an image of the sky run from a few to many thousands, and evenly spread colors show only
the brightest. `norm="log"` spreads the colors over the logarithms, as matplotlib's `LogNorm` does,
in `imshow`, `pcolormesh`, `hist2d`, `hexbin`, `contour`, `contourf` and `scatter` with `c`. The
colorbar shows the values themselves, with a tick at each power of ten:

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
value at or below 0 has no logarithm and is left clear.

`contour` and `contourf` have their levels at powers of ten, or where you put them, which must be
above 0. The colorbar of `contourf` goes by logarithms as well, with a tick at each level:

```python
import byplot as plt
from math import exp


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(-3.0, 3.0, 61)
    density = Array([[1e4 * exp(-1.5 * (a * a + b * b)) for a in x] for b in x])
    fig = plt.subplots(1, 2, figsize=(11.0, 4.5))
    fig.axes[0].contourf(x, x, density, norm="log")
    fig.axes[0].colorbar(label="density")
    steps = [1.0, 3, 10, 30, 100, 300, 1000, 3000]
    fig.axes[1].contourf(x, x, density, steps, norm="log", extend="both", cmap="magma")
    fig.axes[1].colorbar(label="density")
    fig.savefig("decades.png")
```

For the stretches astronomers use, `asinh` and square root among them, draw with
[`imshow_norm`](astrobaryon-visualization.md#normalizing-and-drawing), whose colorbar shows the values too.

## Other scales of color

`norm` also takes a scale of its own, which holds `vmin` and `vmax`. They default to the smallest
and largest value:

| Scale | Shows | matplotlib |
| --- | --- | --- |
| `plt.PowerNorm(gamma, vmin=None, vmax=None)` | More of the small values with a `gamma` below 1, as `0.5`, the square root, and more of the large ones above 1 | `colors.PowerNorm` |
| `plt.SymLogNorm(linthresh, linscale=1.0, vmin=None, vmax=None, *, base=10)` | Values of both signs over many powers of ten: even steps from `-linthresh` to `linthresh`, and logarithms beyond. Each half of the even part takes as much of the scale as `linscale` powers of ten | `colors.SymLogNorm` |
| `plt.TwoSlopeNorm(vcenter, vmin=None, vmax=None)` | `vcenter` in the middle color, where the values reach further on one side of it | `colors.TwoSlopeNorm` |
| `plt.CenteredNorm(vcenter=0.0, halfrange=None)` | `vcenter` in the middle color and the same steps on both sides, `halfrange` far, or as far as the value furthest from it. It has no `vmin` and `vmax` | `colors.CenteredNorm` |
| `plt.BoundaryNorm(boundaries, ncolors, *, extend="neither")` | One color for all values from each boundary up to the next. `ncolors` is how many colors the colormap has, 256 for one with a name; `extend`, `"min"`, `"max"` or `"both"`, gives the values past the ends colors of their own | `colors.BoundaryNorm` |

Heights and depths reach unequally far from sea level, and a charge changes sign near strong peaks:

```python
import byplot as plt
from math import exp


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(-3.0, 3.0, 61)
    height = Array([[4000.0 * exp(-a * a - b * b) - 300.0 for a in x] for b in x])
    charge = Array([[a * 100.0 * exp(-3.0 * (a * a + b * b)) for a in x] for b in x])
    fig = plt.subplots(1, 2, figsize=(11.0, 4.5))
    fig.axes[0].pcolormesh(x, x, height, cmap="RdBu_r", norm=plt.TwoSlopeNorm(vcenter=0))
    fig.axes[0].colorbar(label="height (m)")
    scale = plt.SymLogNorm(linthresh=0.01, vmin=-50, vmax=50)
    fig.axes[1].pcolormesh(x, x, charge, cmap="RdBu_r", norm=scale)
    fig.axes[1].colorbar(label="charge")
    fig.savefig("scales.png")
```

`imshow`, `pcolormesh`, `hist2d`, `hexbin`, `contour`, `contourf` and `scatter` with `c` take them.
The colorbar shows the values, with ticks at round ones, for `SymLogNorm` at 0 and at powers of ten,
and for `BoundaryNorm` at the boundaries, with classes of one height. In `contour` and `contourf`
the scale colors the lines and the bands and its ends are those of the levels, and the colorbar of
`contourf` has its ticks at the levels.

What a fit leaves over is as likely above 0 as below, and the quality of a measurement comes in
classes:

```python
import byplot as plt
from math import cos, sin


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 6.0, 61)
    left = Array([[sin(a) * cos(b) + 0.3 * a - 0.9 for a in x] for b in x])
    noise = Array([[1.0 + 4.0 * abs(cos(0.5 * a) * sin(0.4 * b)) for a in x] for b in x])
    fig = plt.subplots(1, 2, figsize=(11.0, 4.5))
    fig.axes[0].pcolormesh(x, x, left, cmap="RdBu_r", norm=plt.CenteredNorm())
    fig.axes[0].colorbar(label="data - model")
    grades = plt.BoundaryNorm([1, 1.5, 2, 3, 4], 256, extend="max")
    fig.axes[1].pcolormesh(x, x, noise, cmap="viridis", norm=grades)
    fig.axes[1].colorbar(label="noise (mJy)")
    fig.savefig("classes.png")
```

## What differs from matplotlib

- `contour` returns its lines, for `clabel`, and `quiver` its arrows, for `quiverkey`; the others
  return nothing:
  `cs = ax.contourf(...)` then `fig.colorbar(cs, ax=ax)` is `ax.contourf(...)` then `ax.colorbar()`.
- `clabel` places its labels when the figure is written, so limits and sizes set after it count too.
  Its `fmt` is not a dictionary, since a number with a fraction cannot be a key: give a function.
  Where several stretches of a line are equally straight, it can pick another than matplotlib.
- `pcolormesh` has no `shading="gouraud"` and no `edgecolors`. Slanted cells are painted on 1,200 by
  1,200 pixels in every format, where matplotlib writes a path a cell to SVG and PDF files.
- `hexbin` has no `marginals`, its `bins` is `"log"` alone and not a number of classes, for which
  `plt.BoundaryNorm` serves, and a scale of colors goes with one number as `gridsize`.
- `ax.colorbar()` shows what was drawn last when it is called, and goes on showing it.
- `norm` is `"linear"`, `"log"` for `LogNorm`, or one of the scales
  [above](#other-scales-of-color), without their `clip`; `SymLogNorm` goes by powers of 10 alone.
  In `scatter` a scale of these goes with one size `s` and
  arrays of numbers, and not with edges of their own, and in `pcolormesh` not with dates;
  `quiver` and `streamplot` take none.
- `contourf(..., norm="log")` is `contourf(..., norm=LogNorm())`, with levels at powers of ten, and
  so is `contour`'s; matplotlib takes levels evenly apart where `norm` is the text `"log"`.
- The labels of `clabel` stay opaque on lines with an `alpha`, where matplotlib fades them too, and
  `contour` takes one color, width and style for all its lines.
- `streamplot`'s lines are drawn below those of `plot`, whichever was drawn first. Its `norm`,
  `transform` and the two `integration_max_..._scale` are not built. The range shown
  holds the lines and not the heads of the arrows, which matters on a grid far narrower than 1, and
  `legend(loc="best")` does not steer clear of the lines.
- `shading="gouraud"`, `quiverkey`'s `fontproperties`, and `quiver`'s `units` and head sizes are not
  built yet.
