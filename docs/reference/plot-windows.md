# Figures in windows

A figure in a window on the screen, which the mouse moves and enlarges, as matplotlib's `show` and
the toolbar under it. This page continues [Plotting](plotting.md), which covers the `byplot` module
that draws the plots ([decision 0046](../decisions/0046-plotting.md)).

| Call | Does | matplotlib |
| --- | --- | --- |
| `ax.show()` | Shows a figure holding one set of axes | `plt.show()` |
| `fig.show()` | Shows a figure of `plt.subplots` | `plt.show()` |
| `plt.show([first, second])` | Shows several figures, each in its own window | `plt.show()` |

Each returns once the person has closed the window, or all of them. A noisy signal to look into:

```python
from math import sin
from random import default_rng
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    rng = default_rng(1)
    time = Array.linspace(0.0, 60.0, 1_000_000)
    signal = sin(time) + rng.normal(0.0, 0.2, 1_000_000)
    ax = plt.axes()
    ax.plot(time, signal)
    ax.set_xlabel("time (s)")
    ax.show()
    left, right = ax.get_xlim()
    print(f"closed at {left:.3f} to {right:.3f} s")
```

matplotlib's `plt.show()` shows every figure the script has made, because `pyplot` remembers them.
In Baryon a figure is a value with a name, so the last line of a script changes by one word,
`ax.show()`. A bare `plt.show()` is an error that says which line to write.

After the window is closed the axes keep the limits, the scales and the grid they were left with. So
a `savefig` after `show` writes what was seen last, and `ax.get_xlim()` gives the range that was
chosen. To keep the whole plot, save it first or show a copy.

## The mouse and the keys

The toolbar has matplotlib's buttons, and beside them the place of the mouse in the units of the
axes, with the value of the image there in brackets. The keys are matplotlib's too.

| Button | Keys | Does |
| --- | --- | --- |
| Home | `h`, `r`, `home` | Shows what the program asked for |
| Back | `left`, `c`, `backspace` | Undoes a change of what is shown |
| Forward | `right`, `v` | Does it again |
| Pan | `p` | Then the left button moves the plot, and the right one enlarges it about the place it went down at |
| Zoom | `o` | Then the left button draws a box, which fills the axes, and the right one a box that the axes shrink into |
| Save | `s`, `Ctrl+S` | Writes `Figure_1.png`, or the next free number, into the folder the program runs in |
| | the wheel | Enlarges the plot at the mouse, or shows more of it |
| | `x`, `y`, held down | Keep a movement, a box or the wheel to one axis |
| | `g` | Goes through no grid, the lines of x, of both, and of y |
| | `l`, `k` or `L` | Make the y axis, or the x axis, logarithmic or even again |
| | `q`, `Ctrl+W` | Closes the window |

Axes that share a range with `sharex` or `sharey` move together, and a [second
axis](plot-second-axes.md) moves with the axes it is attached to. A window made larger draws the
figure larger, with letters of the same size, and the figure keeps that size for `savefig`. On a
screen with fine pixels the figure is drawn with as many as the screen has.

## Without a screen

On a server, in a container or in a test there is no screen, and `show` raises an `OSError`:

```text
OSError: no window: there is no screen to open one on; `savefig("plot.png")` writes the figure to a file instead
```

A program that runs in both places catches it:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot([0.0, 1.0, 2.0], [0.0, 1.0, 4.0])
    try:
        ax.show()
    except OSError:
        ax.savefig("plot.png")
```

[Windows, the mouse and the keyboard](window.md) says which systems have windows and what they need.

## Large data

The figure is drawn again for each step of the mouse, and a figure that takes long falls behind by
one picture, never by a queue of them. On four cores a noisy line of a million points takes about 35
milliseconds a picture and an image of 4096 × 4096 about 32, so both move at some 30 pictures a
second. Points past the edges of the axes cost a look at each, and no drawing.

## The cost in a build

A program that never calls `show` compiles to the same code as before, without any of the window's.
A script that calls it in place of `savefig` builds in the same time. One that calls both builds 8
to 12% slower with `baryon build`. With `--release` it is about 11% for `fig.show()` and 30%, one
second, for `ax.show()`, which shows a copy of the axes.

## Not there yet

- Redrawing while the program computes, matplotlib's `ion`, `draw` and `pause`, and `mpl_connect`,
  which calls a function for the mouse: see [`window`](window.md) for a program's own windows.
- `WCSAxes`, the sky axes of AstroBaryon, have no `show`.
- The wheel is ours: matplotlib's windows do nothing with it.
