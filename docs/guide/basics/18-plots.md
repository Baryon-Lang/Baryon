# 18. Drawing plots

A page of numbers hides what a picture shows at a glance. The module `byplot` draws plots and saves
them as image files.

## A line

File `cooling/main.byn`:

```python
from math import exp
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    minutes = Array.linspace(0.0, 60.0, 121)
    celsius = 20.0 + 70.0 * exp(-0.05 * minutes)
    ax = plt.axes()
    ax.plot(minutes, celsius)
    ax.set_xlabel("time (minutes)")
    ax.set_ylabel("temperature (degrees C)")
    ax.set_title("A cup of tea on the table")
    ax.savefig("cooling.svg")
    print("saved cooling.svg")
```

```text
$ baryon run cooling
saved cooling.svg
```

Open the file `cooling.svg` in a web browser:

![The temperature of a cup of tea falls quickly at first and then ever more slowly toward 20 degrees](images/cooling.svg)

`import byplot as plt` brings in the module under a shorter name. `plt.axes()` makes an empty plot,
an area with an axis below it and one at its left. `ax.plot(x, y)` draws a line through points: the
first array holds how far to the right each one is, and the second how far up. Then come the labels,
and `savefig` writes the file.

Always label the axes, and put the unit in the label. A plot without units is a drawing.

The ending of the file's name decides its kind. `.svg` and `.pdf` stay sharp at any size and are
right for documents. `.png` is a picture made of dots, right for a web page or a message.

> **In Python**
>
> Python draws with a library called Matplotlib. `byplot` uses its names and draws the same picture.
> Two lines differ:
>
> ```python
> import matplotlib
>
> matplotlib.use("svg")
> import matplotlib.pyplot as plt
>
> fig, ax = plt.subplots()
> ax.plot([0.0, 1.0, 2.0], [0.0, 1.0, 4.0])
> ax.set_xlabel("time (s)")
> fig.savefig("fall.svg")
> print("saved fall.svg")
> ```
>
> ```text
> saved fall.svg
> ```
>
> In Baryon you write `ax = plt.axes()` and `ax.savefig(...)`. In Matplotlib the figure and its axes
> refer to each other. In Baryon every value has one owner, so one value does both jobs.

## Points, and several things in one plot

Measurements are usually drawn as points, and a theory as a line. Give each a `label`, and a legend
explains them:

File `spring/main.byn`:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    weight = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    stretch = Array([1.9, 4.3, 5.8, 8.4, 9.7, 12.3])
    error = Array.fill(6, 0.4)

    line = Array.linspace(0.0, 6.5, 2)
    ax = plt.axes()
    ax.errorbar(weight, stretch, yerr=error, fmt="o", capsize=3.0, label="measured")
    ax.plot(line, 2.02 * line, linestyle="--", label="2.02 cm per newton")
    ax.set_xlabel("weight (N)")
    ax.set_ylabel("stretch (cm)")
    ax.legend()
    ax.savefig("spring.svg")
```

```text
$ baryon run spring
```

![Six measured points with error bars lie close to a dashed straight line through the origin](images/spring.svg)

`errorbar` draws points with a bar that shows how uncertain each one is. If you have no
uncertainties, `scatter(x, y)` draws plain points. `linestyle` is `"-"`, `"--"`, `":"` or `"-."`,
and `color` takes names such as `"red"` and `"tab:green"`.

## Which kind of plot?

| You want to show | Use |
| --- | --- |
| how something changes | `plot` |
| how two measured things go together | `scatter`, or `errorbar` |
| how values are spread | `hist` |
| amounts of a few separate things | `bar` |
| a table of numbers as a picture | `imshow` |

## Histograms

`hist` does the counting of chapter 17 and draws the result:

File `bell/main.byn`:

```python
from random import Philox
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    generator = Philox(3)
    totals = Array.zeros(5000)
    for i in range(len(totals)):
        for throw in range(12):
            totals[i] += generator.uniform()
    ax = plt.axes()
    counts, edges = ax.hist(totals, bins=30)
    ax.set_xlabel("sum of twelve random numbers")
    ax.set_ylabel("how often")
    ax.savefig("bell.svg")
    print("the fullest bin has", int(counts.max()), "values")
```

```text
$ baryon run bell
the fullest bin has 511 values
```

![A bell-shaped histogram centered on 6](images/bell.svg)

Try 5 bins, and then 300. With too few, the shape disappears. With too many, you see mostly chance.

## Pictures from tables

`imshow` turns every number of a table into a colored cell. This program draws the waves from two
stones thrown into a pond:

File `pond/main.byn`:

```python
from math import sin, sqrt
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    size = 120
    height = Array.zeros((size, size))
    for row in range(size):
        for column in range(size):
            x = 0.1 * column
            y = 0.1 * row
            left = sqrt((x - 4.0) ** 2 + (y - 6.0) ** 2)
            right = sqrt((x - 8.0) ** 2 + (y - 6.0) ** 2)
            height[row, column] = sin(4.0 * left) + sin(4.0 * right)
    ax = plt.axes()
    ax.imshow(height, cmap="viridis", origin="lower", extent=(0.0, 12.0, 0.0, 12.0))
    ax.colorbar(label="height of the water")
    ax.set_xlabel("x (m)")
    ax.set_ylabel("y (m)")
    ax.savefig("pond.png")
```

```text
$ baryon run pond
```

![Rings spread from two points, and between them the waves cancel along curved lines](images/pond.png)

Where the rings meet, they add up in some places and cancel in others. `origin="lower"` puts the
first row at the bottom, as on a map, and `extent` says which distances the edges stand for. `cmap`
chooses the colors. `"viridis"` is a good default, because it goes evenly from dark to light, and so
it can still be read when printed in gray or by someone who cannot tell red from green.

## How do I put several plots into one picture?

**Problem.** Position and speed belong together, but they have different units.

**Solution.** Ask for a grid, here two rows and one column:

File `panels/main.byn`:

```python
from math import cos, exp, sin
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    time = Array.linspace(0.0, 10.0, 300)
    fig = plt.subplots(2, 1)
    fig.axes[0].plot(time, exp(-0.2 * time) * cos(3.0 * time))
    fig.axes[0].set_ylabel("position (m)")
    speed = -exp(-0.2 * time) * (0.2 * cos(3.0 * time) + 3.0 * sin(3.0 * time))
    fig.axes[1].plot(time, speed, color="tab:red")
    fig.axes[1].set_ylabel("speed (m/s)")
    fig.axes[1].set_xlabel("time (s)")
    fig.savefig("panels.svg")
```

```text
$ baryon run panels
```

![Two plots, one above the other, of a swinging that dies away](images/panels.svg)

**Discussion.** `fig.axes` is the list of the plots, row by row. In a grid of two rows and two
columns, number 2 is the one at the lower left.

## How do I show values that differ a thousandfold?

**Problem.** The planets' distances and years run from 0.24 to 165. On an ordinary axis the small
ones are squeezed into a corner.

**Solution.** Use a *logarithmic* axis, where every step to the right multiplies by the same factor:

File `planets/main.byn`:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    names = ["Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune"]
    distance = Array([0.387, 0.723, 1.0, 1.524, 5.203, 9.537, 19.19, 30.07])
    year = Array([0.241, 0.615, 1.0, 1.881, 11.86, 29.45, 84.02, 164.8])
    ax = plt.axes()
    ax.scatter(distance, year)
    for i, name in enumerate(names):
        ax.text(1.15 * distance[i], 0.8 * year[i], name, fontsize=8.0)
    ax.set_xscale("log")
    ax.set_yscale("log")
    ax.set_xlim(0.3, 70.0)
    ax.set_xlabel("distance from the Sun (Earth = 1)")
    ax.set_ylabel("length of the year (Earth = 1)")
    ax.savefig("planets.svg")
```

```text
$ baryon run planets
```

![The eight planets lie on a straight line when both axes are logarithmic](images/planets.svg)

**Discussion.** The points lie on a straight line. On two logarithmic axes, a straight line means
that one quantity is a power of the other. Its slope here is 1.5, which is Kepler's third law: the
square of the year grows as the cube of the distance. Kepler needed years to see it. In chapter 21
the same law comes out of a simulation.

## What you learned

- `plt.axes()` makes a plot; `plot`, `scatter`, `errorbar`, `bar`, `hist` and `imshow` draw in it;
  `savefig` writes the file.
- Label the axes, with units, and use a legend when there is more than one thing to see.
- `plt.subplots(rows, columns)` makes a grid of plots.
- Logarithmic axes show values of very different size, and turn powers into straight lines.

## Exercises

1. Draw one full turn of `sin` and `cos` in one plot, with a legend.
2. Draw the commute times of chapter 17 as a histogram with 6 bins.
3. A ball thrown upward at 20 m/s is at `20 * t - 4.9 * t * t` meters after `t` seconds. Draw its
   height until it lands.
4. Fill a table with `x * x - y * y` for `x` and `y` from -1 to 1 and show it with `imshow`. What
   does the shape remind you of?

The answers are in [Answers to the exercises](answers-4.md).
