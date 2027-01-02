# Patches

Shapes drawn on a `byplot` axes in data coordinates. This page continues
[Plotting](plotting.md), which covers the `byplot` module that draws the plots
([decision 0046](../decisions/0046-plotting.md)).

A patch is a shape drawn in data coordinates: `plt.Circle`, `plt.Ellipse`, `plt.Rectangle` and
`plt.Polygon` make one, as `matplotlib.patches` does, and `ax.add_patch` draws it with the bars
and filled areas, under the lines. The axes' range takes it in, with the usual 5% margin.

| Function | Makes | matplotlib |
| --- | --- | --- |
| `plt.Circle(xy, radius=5.0, ...)` | The circle of `radius` about the point `xy` | `patches.Circle` |
| `plt.Ellipse(xy, width, height, angle=0.0, ...)` | The ellipse about `xy`, `width` across along x and `height` along y, turned `angle` degrees counterclockwise | `patches.Ellipse` |
| `plt.Rectangle(xy, width, height, angle=0.0, ...)` | The rectangle with its corner at `xy`, turned `angle` degrees counterclockwise about that corner | `patches.Rectangle` |
| `plt.Polygon(xy, closed=True, ...)` | The polygon through the rows `(x, y)` of the `Array[f64, 2]` `xy` | `patches.Polygon` |

Each also takes `fill=True`, `color=""`, `edgecolor=""`, `facecolor=""`, `linewidth=1.0` and
`alpha=1.0`, with matplotlib's defaults: a filled patch is blue, `"C0"`, with no edge; a patch
with `fill=False` has a black edge; `color` sets both colors, and `facecolor` and `edgecolor`
override it. `alpha` is the fill's opacity; the edge is drawn opaque.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.add_patch(plt.Circle((0.0, 0.0), 1.0, fill=False, edgecolor="r"))
    ax.add_patch(plt.Rectangle((1.0, 1.0), 2.0, 1.0, angle=30.0, alpha=0.5))
    ax.savefig("patches.svg")
```

matplotlib draws a circle or an ellipse with Bézier curves; `byplot` draws it as a polygon of
128 sides, which looks the same at any size a figure is drawn. The range shown takes in the
whole of each patch, where matplotlib takes in a turned ellipse only at eight points of its
outline, so a range matplotlib picks can be a little narrower. A patch
takes no `label`; `plt.Patch(color="r", label="warm")` is an entry for
[a legend of your own](plot-layout.md#legends). `PathPatch`, `Wedge` and `Arrow` are not offered.

## Patterns

`hatch` lays a pattern over the inside of a patch, of the bars of `bar`, `barh` and `hist`, and of
the areas of `fill_between`, `fill_betweenx`, `fill`, `axvspan` and `axhspan`, for a figure that is
printed without colors or an area that marks where a result is not significant. Its signs are
matplotlib's:

| Sign | Pattern |
| --- | --- |
| `/`, `\` | Lines that rise, or fall, to the right; a backslash in a string is written `"\\"` |
| `-`, `\|` | Level lines, upright lines |
| `+`, `x`, `X` | Both of the first kind, both of the second; `x` and `X` are the same |
| `o`, `O`, `.` | Small circles, large circles, dots |
| `*` | Stars |

A sign given again makes its pattern closer, so `"//"` has twice the lines of `"/"`, and signs
together draw their patterns over one another, as `"x-"` does. Another sign stops the program.

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array([0.0, 1.0, 2.0, 3.0])
    trend = Array([1.0, 2.0, 1.5, 3.0])
    ax = plt.axes()
    ax.bar(x, trend, color="w", edgecolor="C0", hatch="//", label="observed")
    ax.fill_between(x, 3.5, 4.0, facecolor="none", edgecolor="C3", hatch="..", label="uncertain")
    ax.axvspan(1.5, 2.5, alpha=0.2, hatch="x")
    ax.add_patch(plt.Circle((0.0, 2.5), 0.4, fill=False, hatch="*"))
    ax.legend()
    ax.savefig("patterns.svg")
```

The pattern has the color of the edge and the opacity of the shape. Where there is no edge it has
the `color` given to an area, and black otherwise, which is opaque over bars, bands and patches
whatever their `alpha`. An area takes `facecolor` and `edgecolor` for this, and `linewidth` for its
edge; `facecolor="none"` leaves only the pattern. The lines are a point wide, and run on from one
bar to the next, as they do in matplotlib.

`hatch` is one pattern for all the bars of a call, where matplotlib takes a list too: draw each bar
with a call of its own. `contourf` takes [a pattern for each
band](plot-fields.md#patterns-over-the-bands), `pie` and `stackplot` a list of them that the wedges
and the areas take in turn, `hatch=["//", "", "x"]`, and `grouped_bar` none yet.
