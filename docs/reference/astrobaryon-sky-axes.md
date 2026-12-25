# Plots with sky axes: `astrobaryon.visualization.wcsaxes`

`WCSAxes` is a plot of a sky image with its axes marked in the sky's own coordinates, as AstroPy's
`WCSAxes` is (roadmap 4.2.10.3). The image's [world coordinate system](astrobaryon-wcs.md) says
which position each pixel looks at; from it `WCSAxes` works out where right ascension and
declination take round values along the edges, writes them there, and draws their grid over the
image.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.visualization.wcsaxes import WCSAxes
from astrobaryon.wcs import WCS
from math import exp


def main() -> Raises[None, OSError | ValueError]:
    wcs = WCS(naxis=2)
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    wcs.wcs.crval = Array([202.47, 47.195])
    wcs.wcs.crpix = Array([150.5, 100.5])
    wcs.wcs.cdelt = Array([-0.0005, 0.0005])
    wcs.wcs.pc = Array([[0.966, -0.259], [0.259, 0.966]])
    image: Array[f64, 2] = Array.zeros((200, 300))
    for i in range(200):
        for j in range(300):
            image[i, j] = exp(-(float(i - 110) ** 2.0 + float(j - 140) ** 2.0) / 3000.0)
    stars = SkyCoord(
        Array([202.45, 202.50, 202.42]) * u.deg, Array([47.20, 47.18, 47.17]) * u.deg
    )
    ax = WCSAxes(wcs)
    ax.imshow(image)
    ax.grid(color="w", linestyle="dotted")
    ax.scatter_coord(stars, color="r")
    ax.coords[0].set_axislabel("Right ascension")
    ax.coords[1].set_axislabel("Declination")
    ax.savefig("field.svg")
```

The figure is a glow on a field turned by 15 degrees. Below it stand `13ʰ30ᵐ00ˢ`, `29ᵐ45ˢ` and
`30ˢ`, and beside it `47°12'`, `10'` and `08'`: a label leaves out what it repeats from the one
before. The grid lines slant with the field, and each of the three stars lies on its pixel.

A `WCSAxes` has every method of byplot's [`Axes`](plotting.md), which draw in 0-based pixels:
`plot`, `scatter`, `contour`, `text`, `colorbar`, `set_xlim`, `set_title` and the rest. These are
its own:

| Method | What it does |
| --- | --- |
| `WCSAxes(wcs)` | An empty plot marked in `wcs`, which it takes over. `ValueError` for a system without a longitude and a latitude |
| `ax.imshow(X, cmap, vmin, vmax, aspect, alpha, origin="lower", norm="linear")` | Draws `X` with row 0 at the bottom, so `X[i, j]` lies on the pixel `(j, i)` that `wcs` measures from |
| `ax.scatter_coord(coordinates, s, color, marker, label)` | Marks the positions of a `SkyCoord` holding many, in whatever frame they are; `edgecolors="r", facecolors="none"` draws a ring round each, as a finder chart has |
| `ax.plot_coord(coordinates, color, linewidth, linestyle, ...)` | Joins them with lines, straight on the page |
| `ax.grid(draw_grid, *, color, linestyle, linewidth)` | Draws the grid of both coordinates, over images and markers and under lines |
| `ax.savefig(fname, dpi=100.0)` | Writes the plot, as `Axes.savefig`. `ValueError` when no pixel shown is on the sky |
| `ax.finished()` | The plot as plain `Axes`, for a figure of several |

## The two coordinates

`ax.coords[0]` is the system's first axis, usually the right ascension, and `ax.coords[1]` the
second. Each decides how it is ticked, labelled and gridded:

| Method | What it does |
| --- | --- |
| `set_ticks(number=5)` | About so many ticks, at a round step: 1, 2, 5, 10, 15 or 30 of a degree, arcminute or arcsecond, the like of an hour for right ascension, and 1, 2 or 5 times a power of ten below a second. 0 for none |
| `set_ticks(spacing=2.0 * u.arcmin)` | A tick at every whole multiple of the step |
| `set_major_formatter(formatter)` | How labels are written, from the table below. `ValueError` for anything else |
| `set_axislabel(text)` | What the edge is called; `pos.eq.ra` and the like, AstroPy's names, unless set |
| `grid(draw_grid, *, color, linestyle, linewidth)` | The lines on which this coordinate takes each tick's value |

| Formatter | A label |
| --- | --- |
| none | As many fields as the step needs, in hours for right ascension and degrees for the rest |
| `"hh:mm:ss.s"`, `"hh:mm:ss"`, `"hh:mm"`, `"hh"` | `13ʰ29ᵐ55.0ˢ`, `13ʰ29ᵐ55ˢ`, `13ʰ29ᵐ`, `13ʰ` |
| `"dd:mm:ss.s"`, `"dd:mm:ss"`, `"dd:mm"`, `"dd"` | `47°12'00.0"`, `47°12'00"`, `47°12'`, `47°` |
| `"d.ddd"` | Degrees, `202.475°` |
| `"m.m"` | Arcminutes, `2832.0'` |
| `"s"` | Arcseconds, `728880"` |

A `+` in front, `"+dd:mm"`, writes the sign of a positive value too. A step the format cannot write
is changed to the nearest one that it can, 1 arcminute instead of 10 arcseconds for `"dd:mm"`.

Of the two ways to share out the edges, right ascension below or at the left, the plot takes the
one that shows more labels. Ticks and labels the program sets itself, with `set_xticks`,
`set_ylabel` and the like, stay as they are.

## A figure of several plots

A byplot `Figure` holds plain `Axes`. Finish a sky plot and hand it over:

```python
fig = plt.subplots(1, 2)
ax = WCSAxes(wcs)
ax.imshow(image)
fig.axes[0] = ax.finished()
fig.axes[1].plot(radius, brightness)
fig.savefig("pair.svg")
```

`finished` fixes the ticks, labels, grid and limits as they are at that moment, and uses up the
`WCSAxes`.

## Cost

The ticks are worked out each time the plot is written, not when it is changed. That converts
about 4,600 pixels to positions, and with the grid 1,000 positions to pixels and back a line,
whatever the image's size: about 10 ms for the example's seven lines in a release build. Only the
part of a grid line that the plot shows goes into the file, about 10 kB a line in an SVG.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `plt.subplot(projection=wcs)`, `fig.add_subplot(projection=wcs)` | `WCSAxes(wcs)`, then `finished()` for a figure of several | The plot is made from the class ([decision 0046](../decisions/0046-plotting.md)) |
| `ax.coords.grid(...)` or `ax.grid(...)` | `ax.grid(...)` | `coords` is a list of the two coordinates |
| `ax.coords["ra"]`, `lon, lat = ax.coords` | `ax.coords[0]` | By number only |
| `ax.imshow(X, origin="lower")` | The same, or `ax.imshow(X)` | Row 0 is always at the bottom; `"upper"` stops the program, where AstroPy raises `ValueError` |
| Ticks and labels on any side, by `set_ticks_position` | Below and at the left | byplot's axes have no others |
| Ticks that slant with the grid | Upright ticks | The labels stand where the grid meets the edge in both |
| Minor ticks, `set_ticks(values)` | Not built | |
| `ax.plot(..., transform=ax.get_transform("fk5"))` | `ax.plot_coord(coordinates)` | A position is a `SkyCoord` in its own frame |
| `scatter_coord` of one position | A `SkyCoord` of an array of one | |
| `EllipticalFrame`, `ax.get_coords_overlay`, image cubes, `Quadrangle`, `SphericalCircle`, `add_beam`, `add_scalebar` | Not built | |
| `from astropy.visualization.wcsaxes.utils import select_step_degree`, `select_step_hour`, `select_step_scalar` | The same names in `astrobaryon.visualization.wcsaxes.utils` | The step is in degrees or hours, where AstroPy gives it in its own unit, `15 arcmin`; one wider than the sky stops the program, where AstroPy raises `IndexError` |
| A plain axis beside a sky axis | `ValueError` | |
| Helioprojective axes in arcseconds from -180 to 180 | In degrees from 0 to 360 | `set_major_formatter("s")` writes arcseconds |

## Validation

`crates/driver/tests/build/astrobaryon_sky_axes.rs` checks fifteen images that
`tests/fixtures/astrobaryon_sky_axes/record.py` recorded with AstroPy 8.0.3 and matplotlib 3.10.8:
from a fifth of an arcsecond of sky to all of it, turned, across the pole and across 0ʰ, in Galactic
coordinates, with the declination first, and with chosen formats, counts and steps. Every label is
AstroPy's, on the edge AstroPy puts it when it may choose between these two. Every tick and grid
line lies within 1e-7 pixels of AstroPy's (1e-8 seen).
