# Text with an arrow or a box

Labels that point at something and labels in a box, as matplotlib's `annotate` and `text` draw them.
This page continues [Plotting](plotting.md), which covers the `byplot` module that draws the plots
([decision 0046](../decisions/0046-plotting.md)).

```python
import byplot as plt
from math import exp


def main() -> Raises[None, OSError | ValueError]:
    wave = Array.linspace(640.0, 672.0, 200)
    flux = 1.0 + 0.8 * exp(-0.5 * ((wave - 656.3) / 1.5) ** 2)
    ax = plt.axes()
    ax.plot(wave, flux)
    ax.set_ylim(0.9, 2.1)
    arrow = plt.FancyArrowPatch(arrowstyle="->", connectionstyle="arc3,rad=0.2")
    ax.annotate("Hα", xy=(656.3, 1.8), xytext=(645.0, 1.95), arrowprops=arrow)
    box = plt.FancyBboxPatch(boxstyle="round", facecolor="wheat", alpha=0.5)
    ax.annotate("R = 2000\nS/N = 80", (0.95, 0.95), xycoords="axes fraction", ha="right",
                va="top", bbox=box)
    ax.savefig("spectrum.svg")
```

| Method | Does | matplotlib |
| --- | --- | --- |
| `ax.annotate(text, xy, xytext=None, xycoords="data", textcoords=None, arrowprops=None, annotation_clip=None, *, fontsize=10.0, ha="left", va="baseline", color="k", bbox=None, rotation=0.0)` | Writes `text` at `xytext`, or at `xy` without it, about the point `xy`, with an arrow from one to the other when `arrowprops` is given | `Axes.annotate` |
| `ax.text(x, y, s, ..., *, bbox=plt.FancyBboxPatch(...))` | Writes `s` in a box | `Axes.text` with `bbox` |
| `ax.text(x, y, s, ..., *, transform=ax.transAxes)` | Writes `s` at a [part of the axes](#where-a-place-is), in a box with `bbox` too | `Axes.text` with `transform` |
| `fig.text(x, y, s, fontsize=10.0, ha="left", va="baseline", color="k", *, rotation=0.0)` | Writes `s` at a part of the figure | `Figure.text` |

In matplotlib `arrowprops` and `bbox` are dicts. The values of a Baryon `dict` have one type, so
here they are the structs matplotlib builds from those dicts, whose arguments are the dict's keys.
The error for a dict writes your own keys in this form:

| matplotlib | Baryon |
| --- | --- |
| `arrowprops=dict(arrowstyle="->", color="r", lw=1.5)` | `arrowprops=plt.FancyArrowPatch(arrowstyle="->", color="r", linewidth=1.5)` |
| `bbox=dict(boxstyle="round", fc="w")` | `bbox=plt.FancyBboxPatch(boxstyle="round", facecolor="w")` |

Text and arrow do not change the range shown, and text that reaches past the axes is drawn, all as
in matplotlib. An arrow whose point lies outside the axes is left out together with its text;
`annotation_clip=False` draws both. A `"\n"` in any text of `text` or `annotate` starts a new line,
and `rotation` turns the text, `90` to read upwards, `45` or `-30` to slant it, by degrees
anticlockwise. `ha` and `va` then place the upright rectangle around the turned text.

## Where a place is

`xycoords` says what `xy` is measured in, and `textcoords`, the same unless given, what `xytext` is.

| Name | Measured in |
| --- | --- |
| `"data"` | The values on the axes |
| `"axes fraction"` | From 0 at the left and bottom edge of the axes to 1 at the right and top |
| `"axes points"`, `"axes pixels"` | Points, or dots of 1/100 inch, from the axes' lower left corner |
| `"offset points"`, `"offset pixels"`, `"offset fontsize"` | The same, or font sizes, from `xy`; for `textcoords` alone |

`text` says the same with `transform=`, and `plot` and `fill_between` take it too:

| `transform=` | `x` | `y` |
| --- | --- | --- |
| `ax.transAxes` | 0 at the left edge to 1 at the right | 0 at the bottom edge to 1 at the top |
| `ax.get_xaxis_transform()` | A value on the x axis | 0 to 1, as above |
| `ax.get_yaxis_transform()` | 0 to 1, as above | A value on the y axis |
| `ax.transData` | A value on the x axis, as without `transform=` | A value on the y axis |

What is a part of the axes leaves the range shown alone:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    hours = Array.linspace(0.0, 48.0, 97)
    flux = 100.0 + 0.02 * hours**2
    ax = plt.axes()
    ax.plot(hours, flux)
    night = (hours % 24.0 < 6.0) | (hours % 24.0 > 20.0)
    ax.fill_between(hours, 0, 1, where=night, color="0.9", transform=ax.get_xaxis_transform())
    ax.text(25.0, 0.05, "night", ha="center", transform=ax.get_xaxis_transform())
    ax.plot([0, 1], [0, 1], "k--", linewidth=0.8, transform=ax.transAxes)
    ax.text(0.03, 0.95, "(a)", va="top", fontsize=14, transform=ax.transAxes)
    ax.savefig("nights.svg")
```

`fig.text(0.5, 0.02, "data of May 2026", ha="center")` writes at a place in the whole figure, from
its lower left corner at `(0, 0)` to its upper right one at `(1, 1)`.

## Arrows

`plt.FancyArrowPatch` takes these. Lengths are in points unless the table says otherwise.

| Argument | Sets |
| --- | --- |
| `arrowstyle=""` | `"-"`, `"->"`, `"<-"`, `"<->"`, `"-\|>"`, `"<\|-"`, `"<\|-\|>"`, `"\|-\|"` or `"simple"`; empty for the solid arrow below. Sizes follow commas, in font sizes: `"->,head_length=0.8,head_width=0.4"` |
| `connectionstyle="arc3"` | A straight arrow, or one bent by part of its length: `"arc3,rad=0.2"` |
| `color=""`, `edgecolor="k"`, `facecolor="C0"` | One color for all, or the line's and the filling's |
| `linewidth=1.0`, `alpha=1.0` | The line's width and the opacity |
| `relpos=(0.5, 0.5)` | The part of the text it starts from: `(0, 0)` is the lower left corner, `(1, 1)` the upper right |
| `shrinkA=2.0`, `shrinkB=2.0` | The gaps left at the text and at the point |
| `mutation_scale=None` | The size heads are measured in; the font size unless given |
| `width=4.0`, `headwidth=12.0`, `headlength=12.0`, `shrink=0.0` | The solid arrow's shape, and the part of its length left out at each end |

Without an `arrowstyle` the arrow is matplotlib's solid one,
`plt.FancyArrowPatch(facecolor="black", shrink=0.05)`. A double-headed arrow with no text marks a
distance: `ax.annotate("", (3, 2), (6, 2), arrowprops=plt.FancyArrowPatch("<->", shrinkA=0,
shrinkB=0))`.

## Boxes

`plt.FancyBboxPatch` takes `boxstyle`, `color`, `facecolor="C0"`, `edgecolor="k"`,
`linewidth=1.0`, `alpha=1.0` and `pad`. The box is square and 4 points around the text without a
`boxstyle`; `"square"` and `"round"` leave 0.3 font sizes, or what follows a comma:
`"round,pad=0.5,rounding_size=0.2"`. `facecolor="none"` draws the edge alone and
`edgecolor="none"` the filling alone.

## Differences from matplotlib

- The other styles, `"fancy"`, `"wedge"`, `"]-["`, `"angle3"`, `"larrow"` and the rest are not built;
  naming one panics with the styles that are. `"figure fraction"`, a pair of names
  and a transform as `xycoords` are not built either.
- A `transform=` is one of the four above. They cannot be added or joined to others, and shapes such
  as `plt.Rectangle`, `vlines` and `imshow` do not take one. `plot` with one takes no `markevery`
  and no `drawstyle`.
- In an SVG file the viewer draws the text, so its width is estimated: a box can be a few points
  wider or narrower than its text, and an arrow start as far off. PNG and PDF files measure it.
- `tight_layout` does not make room for a label outside the axes.

The solid arrow, the heads, the bend and the lines' spacing follow matplotlib's code
([Third-party notices](../../THIRD-PARTY-NOTICES.md#matplotlib)).
