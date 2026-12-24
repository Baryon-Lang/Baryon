# Second axes

A second x axis along the top of a plot, or a second y axis along its right edge, as matplotlib's
`twiny` and `twinx`. This page continues [Plotting](plotting.md), which covers the `byplot` module
that draws the plots ([decision 0046](../decisions/0046-plotting.md)).

| Method | Does | matplotlib |
| --- | --- | --- |
| `ax.twiny(top)` | Draws the axes `top` over `ax`, with their x axis along the top edge and `ax`'s y axis | `top = ax.twiny()` |
| `ax.twinx(right)` | Draws the axes `right` over `ax`, with their y axis along the right edge and `ax`'s x axis | `right = ax.twinx()` |

Draw the second axes first, then attach them. A spectrum against its wavelength, with the frequency
above it:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    wave = Array([400.0, 450.0, 500.0, 550.0, 600.0])
    flux = Array([1.0, 2.6, 3.0, 2.2, 1.4])
    ax = plt.axes()
    ax.plot(wave, flux)
    ax.set_xlabel("Wavelength (nm)")
    ax.set_ylabel("Flux")
    top = plt.axes()
    top.plot(299792.458 / wave, flux, color="C1")
    top.set_xlabel("Frequency (THz)")
    ax.twiny(top)
    ax.savefig("spectrum.svg")
```

A temperature and a pressure over the same hours, each with its own scale:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    hours = Array([0.0, 3.0, 6.0, 9.0, 12.0])
    ax = plt.axes()
    ax.plot(hours, Array([12.0, 11.0, 14.0, 19.0, 22.0]))
    ax.set_xlabel("time (h)")
    ax.set_ylabel("temperature (°C)")
    right = plt.axes()
    right.plot(hours, Array([1013.0, 1012.0, 1009.0, 1005.0, 1004.0]), color="C1")
    right.set_ylabel("pressure (hPa)")
    ax.twinx(right)
    ax.savefig("weather.svg")
```

matplotlib makes the second axes from the first and returns them, so that the figure and the
program both hold them. A value in Baryon has one owner, so the program draws them and then gives
them away: using `top` after `ax.twiny(top)` is a compile error, and so is matplotlib's `top =
ax.twiny()`, whose message writes the form above.

## What the two share

- **The shared range holds the data of both.** `ax.twiny(top)` shares y and `ax.twinx(right)`
  shares x. A range fixed with `set_ylim` or `set_xlim` on either holds for both, and so do a
  logarithmic scale and ticks chosen with `set_yticks` or `set_xticks`. When both set one, the
  last call wins, and attaching counts as a call: what the second axes set replaces what the first
  had.
- **Names along x** are shared by `twinx` when both have the same ones in the same order.
- **Everything else is each one's own:** the other axis's range, scale and ticks, the grid, the
  legend, the title and the colors. The second axes start the color cycle again, as in matplotlib,
  so give `color="C1"` to tell the lines apart.
- **They are drawn on top,** with no background, in the order attached. Their label for the shared
  axis is not drawn.

A plot can have both a top and a right axis, or several of one kind, which then lie over each other,
as in matplotlib. In a [grid of plots](plotting.md#grids-of-plots), attach to one of `fig.axes`:
`fig.axes[0].twiny(top)`. A title moves above a top axis's labels, and `fig.tight_layout()` leaves
room for both; without it a title over a labelled top axis can leave the figure, as in matplotlib.

## What differs from matplotlib

- An image with `aspect="equal"` keeps its shape and is shown whole, the axes narrowing around it.
  matplotlib keeps the box of twinned axes instead, and cuts the image or leaves room around it.
- `twinx` with different names along x on the two axes panics. matplotlib adds the second's new
  names after the first's.
- Attaching axes that have axes attached to them, or a colorbar, panics. Attach every second axis
  to the first axes, and draw the image with the colorbar there.
