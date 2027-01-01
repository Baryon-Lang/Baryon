# Polar plots

A plot over an angle and a radius: the pattern of an antenna, a dipole's field, a wind rose, or the
error of a round mirror. This page continues [Plotting](plotting.md), which covers the `byplot`
module ([decision 0046](../decisions/0046-plotting.md)). Names, defaults and results are
matplotlib's, except that the axes are made from their class:

```python
import byplot as plt
from math import cos, pi, sin


def main() -> Raises[None, OSError | ValueError]:
    angle = Array.linspace(0.01, pi - 0.01, 181)
    half_wave = (cos(0.5 * pi * cos(angle)) / sin(angle)) ** 2
    ax = plt.PolarAxes()
    ax.plot(angle, half_wave, label="half-wave dipole")
    ax.plot(angle, sin(angle) ** 2, "--", label="short dipole")
    ax.set_theta_zero_location("N")
    ax.set_theta_direction("clockwise")
    ax.legend(loc="lower left")
    ax.savefig("dipole.svg")
```

The angle comes first and is in radians. It starts at the right and grows anticlockwise, unless the
program says otherwise, as above.

## What draws on them

A `PolarAxes` has the methods of [`Axes`](plotting.md), which take the angle for `x` and the radius
for `y`: `plot`, `scatter`, `bar`, `hist`, `fill_between`, `errorbar`, `pcolormesh`, `contour`,
`contourf`, `quiver`, `axvline`, `axhline`, `axvspan`, `axhspan`, `text`, `annotate`, `legend`,
`colorbar`, `set_title` and `savefig`. A bar is a piece of a ring, and `width` is its angle.
`axhline` is a circle, and `axvline` a line from the centre.

These methods say how the circle is laid out:

| Method | Does |
| --- | --- |
| `ax.set_theta_zero_location(loc, offset=0.0)` | Puts the angle 0 at `"N"`, `"NE"`, `"E"` and so on, `offset` degrees anticlockwise from there |
| `ax.set_theta_offset(offset)` | Puts the angle 0 at `offset` radians from the right |
| `ax.set_theta_direction(direction)` | Lets the angles grow anticlockwise, `1` or `"counterclockwise"`, or clockwise, `-1` or `"clockwise"` |
| `ax.set_thetagrids(angles, labels=[])` | Rules a line at each of `angles`, in degrees, and writes its number there, or its text of `labels` |
| `ax.set_rlim(bottom, top)`, `ax.set_rmin(rmin)`, `ax.set_rmax(rmax)` | Say which radii are shown |
| `ax.set_rorigin(rorigin)` | Puts the radius `rorigin` at the centre, which leaves a hole up to the least radius shown |
| `ax.set_rticks(ticks, labels=[])` | Rules a circle at each radius of `ticks` and writes it there |
| `ax.set_rgrids(radii, labels=[], angle=None)` | The same, with the radii written along `angle`, in degrees |
| `ax.set_rlabel_position(value)` | Writes the radii along the angle `value`, in degrees, 22.5 at first |
| `ax.grid(visible=True, *, axis="both", color="#b0b0b0", linestyle="-", linewidth=0.8, alpha=1.0)` | Draws the circles, `"y"`, and the lines at the angles, `"x"`, or leaves them out; both are there at first |
| `ax.finished()` | The plot as plain `Axes`, for [a figure of several](#in-a-figure-of-several) |

The radii start at 0 unless the data go below it. Data that lie all below 0, such as decibels, end
at 0. Nothing is written at the centre.

## A wind rose

```python
import byplot as plt
from math import pi, radians


def main() -> Raises[None, OSError | ValueError]:
    names = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]
    degrees = [45.0 * f64(k) for k in range(8)]
    directions = Array([radians(angle) for angle in degrees])
    light = Array([4.0, 6.0, 5.0, 3.0, 7.0, 12.0, 14.0, 8.0])
    strong = Array([1.0, 1.5, 1.0, 0.5, 2.0, 6.0, 8.0, 3.0])
    ax = plt.PolarAxes()
    ax.bar(directions, light, width=pi / 5.0, label="to 5 m/s")
    ax.bar(directions, strong, width=pi / 5.0, bottom=light, label="above")
    ax.set_theta_zero_location("N")
    ax.set_theta_direction(-1)
    ax.set_thetagrids(degrees, names)
    ax.legend(loc="upper left")
    ax.set_title("hours of wind")
    ax.savefig("wind.png")
```

## In a figure of several

`plt.subplots` makes plain `Axes`, and `finished` turns a polar plot into one:

```python
import byplot as plt
from math import cos, pi


def main() -> Raises[None, OSError | ValueError]:
    radius = Array.linspace(0.0, 1.0, 41)
    angle = Array.linspace(0.0, 2.0 * pi, 181)
    turns, radii = Array.meshgrid(angle, radius)
    height = 0.3 * radii**2 * cos(2.0 * turns)
    mirror = plt.PolarAxes()
    mirror.pcolormesh(turns, radii, height, cmap="RdBu_r")
    mirror.colorbar(label="height (µm)")
    mirror.set_rticks([0.5, 1.0])
    mirror.set_title("astigmatism")
    fig = plt.subplots(1, 2, figsize=(10.0, 4.0))
    fig.axes[0].plot(radius, 0.3 * radius**2)
    fig.axes[0].set_title("along the x axis")
    fig.axes[1] = mirror.finished()
    fig.savefig("mirror.png")
```

## What differs from matplotlib

- The axes are made by their class, `ax = plt.PolarAxes()`, in place of
  `plt.axes(projection="polar")`, and given to a figure when they are drawn, in place of
  `subplot_kw={"projection": "polar"}`. A function of Baryon returns one type, so a word in quotes
  cannot choose the kind of axes. `plt.polar(theta, r)` is left out: no axes are kept behind a
  program's back.
- A limit set by `set_rmin` or `set_rmax` stays when more is drawn; matplotlib fits the radii anew.
- A line is straight on the page between two points, as in matplotlib 3.11, so a circle needs many
  points, or `axhline`. The cells of `pcolormesh` have straight sides too.
- Not drawn yet: pictures of `imshow`, `streamplot`, the caps and limits of `errorbar`,
  `hist(histtype="step")`, a second axis, `set_xlabel` and `set_ylabel`, logarithmic radii,
  `tick_params`, and a part of a circle with `set_thetamin` and `set_thetamax`. The program stops
  with a message that says so, or does not compile; it never leaves a mark out.
