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
outline, so a range matplotlib picks can be a little narrower. Patches do not appear in a
legend yet, and `PathPatch`, `Wedge`, `Arrow` and hatching are not offered.
