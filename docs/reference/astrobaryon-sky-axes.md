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
| `WCSAxes(wcs, frame_class)` | An empty plot marked in `wcs`, which it takes over. `frame_class=EllipticalFrame` puts it in an oval, for [a map of the whole sky](#maps-of-the-whole-sky). A system of one axis makes [a spectrum's plot](#a-spectrum). `ValueError` for a system of more axes without a longitude and a latitude |
| `ax.imshow(X, cmap, vmin, vmax, aspect, alpha, origin="lower", norm="linear")` | Draws `X` with row 0 at the bottom, so `X[i, j]` lies on the pixel `(j, i)` that `wcs` measures from; [a scale of colors](plot-fields.md#other-scales-of-color) goes to `ax.axes.imshow` |
| `ax.scatter_coord(coordinates, s, color, marker, label)` | Marks the positions of a `SkyCoord` holding many, in whatever frame they are; `edgecolors="r", facecolors="none"` draws a ring round each, as a finder chart has |
| `ax.plot_coord(coordinates, color, linewidth, linestyle, ...)` | Joins them with lines, straight on the page |
| `ax.grid(draw_grid, *, color, linestyle, linewidth)` | Draws the grid of both coordinates, over images and markers and under lines |
| `ax.get_coords_overlay(frame)` | Marks [a second system of coordinates](#a-second-system-of-coordinates) along the top and the right, as `ax.overlays[-1]` |
| `ax.savefig(fname, dpi=100.0, *, bbox_inches=None, pad_inches=0.1, transparent=False)` | Writes the plot, as [`Axes.savefig`](plotting.md). `ValueError` when no pixel shown is on the sky |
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

## Circles, fields, the beam and a scale bar

`SphericalCircle` is every point a given angle away from a position, which most projections
squeeze or shear, and `Quadrangle` the field between two right ascensions and two declinations,
whose sides bend with the grid. `add_beam` draws the beam of a radio telescope in a corner, and
`add_scalebar` a bar of a known angle:

```python
from astrobaryon import units as u
from astrobaryon.visualization.wcsaxes import (
    Quadrangle, SphericalCircle, WCSAxes, add_beam, add_scalebar,
)
from astrobaryon.wcs import WCS


def main() -> Raises[None, OSError | ValueError]:
    wcs = WCS(naxis=2)
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    wcs.wcs.crval = Array([266.4, -28.9])
    wcs.wcs.crpix = Array([150.5, 100.5])
    wcs.wcs.cdelt = Array([-0.01, 0.01])
    ax = WCSAxes(wcs)
    ax.imshow(Array.zeros((200, 300)))
    circle = SphericalCircle(
        (266.4 * u.deg, -29.1 * u.deg), 9.0 * u.arcmin, edgecolor="yellow", facecolor="none",
        transform=ax.get_transform("fk5"),
    )
    ax.add_patch(circle)
    field = Quadrangle(
        (266.6 * u.deg, -28.6 * u.deg), 0.5 * u.deg, 0.25 * u.deg, edgecolor="w",
        facecolor="none", transform=ax.get_transform("icrs"),
    )
    ax.add_patch(field)
    add_beam(ax, major=0.2 * u.deg, minor=6.0 * u.arcmin, angle=30.0, frame=True)
    add_scalebar(ax, 0.5 * u.deg, label="30 arcmin", color="w")
    ax.savefig("center.svg")
```

| Name | What it does |
| --- | --- |
| `SphericalCircle(center, radius, resolution=100, *, transform, ...)` | The circle of `radius` about `center`, a pair of angles or a `SkyCoord`, as a polygon of `resolution` sides for `ax.add_patch` |
| `Quadrangle(anchor, width, height, resolution=100, *, transform, ...)` | The field from the corner `anchor`, `width` in longitude and `height` in latitude, with `resolution` points a side |
| `ax.get_transform(frame)` | What `transform` takes: the way from positions in `"icrs"`, `"fk5"`, `"galactic"` or any other frame `SkyCoord` knows by name to the plot's pixels, or from the system's own coordinates with `"world"`. `ValueError` for another name |
| `add_beam(ax, *, major, minor, angle, corner="bottom left", frame=False, borderpad=0.4, pad=0.5, ...)` | An ellipse `major` by `minor`, turned `angle` from north through east, as quantities or as numbers of degrees |
| `add_beam(ax, header, ...)` | The same from a header's `BMAJ`, `BMIN` and `BPA`; `KeyError` without one of them |
| `add_scalebar(ax, length, label="", corner="bottom right", frame=False, borderpad=0.4, pad=0.5, *, color="black", size_vertical=0.0, label_top=False)` | A bar as long as the angle `length`, a quantity or a number of degrees, with `label` under it or, with `label_top`, over it |
| `WCSWorld2PixelTransform(wcs)`, `WCSPixel2WorldTransform(wcs)` | The two ways between a system's coordinates and its pixels: `transform` takes and gives an array of two columns, `inverted()` the other way |

The `...` of the first five are byplot's for any patch: `fill`, `color`, `edgecolor`, `facecolor`,
`linewidth` and `alpha`, with `"none"` for no edge or no face. `corner` is `"top"`, `"bottom"`,
`"left"`, `"right"`, or two of them, such as `"top left"`; another name stops the program.
`frame=True` puts a white box behind. `borderpad` and `pad` are the spaces outside and inside that
box, in font sizes of 10 points. The beam and the bar keep to their corners when the limits or
the figure change, and grow and shrink with the image. Both take the size of a pixel at the
system's reference position, as AstroPy's do, so they are a little wrong on an image whose scale
changes, and on one with pixels that are not square.

A `SkyCoord` as a `center` is taken as it stands, as AstroPy takes it: give `transform` the frame
the coordinate is in, or move it there first with `transform_to`.

## Maps of the whole sky

A map of all the sky, drawn as an ellipse by the Mollweide (`MOL`) or Hammer-Aitoff (`AIT`)
projection, takes an oval frame: `frame_class=EllipticalFrame`, from
`astrobaryon.visualization.wcsaxes.frame` as in AstroPy.

```python
from astrobaryon.visualization.wcsaxes import WCSAxes
from astrobaryon.visualization.wcsaxes.frame import EllipticalFrame
from astrobaryon.wcs import WCS
from math import exp


def main() -> Raises[None, OSError | ValueError]:
    wcs = WCS(naxis=2)
    wcs.wcs.ctype = ["GLON-MOL", "GLAT-MOL"]
    wcs.wcs.crpix = Array([180.5, 90.5])
    wcs.wcs.cdelt = Array([-0.9, 0.9])
    image: Array[f64, 2] = Array.zeros((180, 360))
    for i in range(180):
        for j in range(360):
            image[i, j] = exp(-abs(float(i) - 89.5) / 12.0)
    ax = WCSAxes(wcs, frame_class=EllipticalFrame)
    ax.imshow(image, cmap="Blues")
    ax.grid(color="gray", linestyle="dotted")
    ax.coords[0].set_axislabel("Galactic longitude")
    ax.coords[1].set_axislabel("Galactic latitude")
    ax.savefig("sky.svg")
```

The figure is the glow of the Milky Way along the middle of an oval, and the page is white outside
it. Longitudes 90°, 0° and 270° are written under the line across the middle, and latitudes from
-60° to 60° around the oval, at the left and at the right. The oval touches the four edges of the
part of the image that is shown, so an image whose sky ends well inside its edges needs
`set_xlim` and `set_ylim` to bring the frame to the sky.

The longitude is marked on the line across and the latitude on the oval, whichever of the two comes
first in the system. A label that would touch one already written is left out, as in AstroPy. The
labels are black, as every byplot label is, so the ones inside the oval need a color map that is
light there; AstroPy's `set_ticklabel(color="white")` is not built. The lines, shapes and markers of
a plot end at the oval; a legend or a colour bar stands where it does on any plot.
`RectangularFrame` is the frame a plot has without the argument.

## A second system of coordinates

`ax.get_coords_overlay("galactic")` lays the coordinates of another frame over the plot: its
longitude is marked along the top edge and its latitude at the right. The overlay is then the last
of `ax.overlays`, where its grid is drawn and its two coordinates are named, ticked and written like
the plot's own:

```python
from astrobaryon.visualization.wcsaxes import WCSAxes
from astrobaryon.wcs import WCS


def main() -> Raises[None, OSError | ValueError]:
    wcs = WCS(naxis=2)
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    wcs.wcs.crval = Array([202.47, 47.2])
    wcs.wcs.crpix = Array([100.5, 50.5])
    wcs.wcs.cdelt = Array([-0.01, 0.01])
    ax = WCSAxes(wcs)
    ax.imshow(Array.zeros((100, 200)))
    ax.grid(color="w")
    ax.get_coords_overlay("galactic")
    ax.overlays[-1].grid(color="w", linestyle="dotted")
    ax.overlays[-1][0].set_axislabel("Galactic longitude")
    ax.overlays[-1][1].set_axislabel("Galactic latitude")
    ax.savefig("both.svg")
```

The figure is a dark field of two degrees by one. Right ascension and declination stand below and at
the left with a grid of full lines; `104°` to `107°` stand along the top and `68°40'` to `69°20'` at
the right, with a dotted grid that slants across the first.

- `frame` is a name that `SkyCoord` takes, in any case of letters: `"icrs"`, `"fk5"`, `"fk4"`,
  `"galactic"`, `"supergalactic"`, `"barycentricmeanecliptic"` and the others, each at its usual
  equinox. `"galactocentric"`, which has no angles, another word and a spectrum's plot raise
  `ValueError`.
- `overlay[0]` is the longitude and `overlay[1]` the latitude, each with the methods of
  [the plot's own two](#the-two-coordinates). Both are written in degrees, a right ascension too;
  `set_major_formatter("hh:mm:ss")` writes hours. They are called `ra` and `dec`, `l` and `b`, or
  `lon` and `lat` until `set_axislabel`, and an edge that no tick reaches has no name.
- There is no grid until `grid()` asks for one, and `ax.grid()` draws the plot's own alone.
- A map in an oval shows an overlay's grid and no labels, as AstroPy does.
- A second overlay is written over the first at the same two edges.
- The name of the latitude reaches past the page at the right, as in AstroPy:
  `ax.savefig("both.png", bbox_inches="tight")` widens the page for it.

In AstroPy the call returns the overlay, and the program goes on drawing on it. In Baryon a value
has one owner, here the plot, so the program reaches it there, like the axes of a figure.

## A spectrum

A system of one axis, a spectrum's wavelength, frequency or velocity, makes a plot whose lower edge
is marked in that coordinate. What is plotted stands at the left, as on any plot:

```python
from astrobaryon.visualization.wcsaxes import WCSAxes
from astrobaryon.wcs import WCS
from math import exp


def main() -> Raises[None, OSError | ValueError]:
    wcs = WCS(naxis=1)
    wcs.wcs.ctype = ["WAVE"]
    wcs.wcs.cunit = ["Angstrom"]
    wcs.wcs.crpix = Array([1.0])
    wcs.wcs.crval = Array([6450.0])
    wcs.wcs.cdelt = Array([1.0])
    pixels = Array.linspace(0.0, 199.0, 200)
    flux = Array([1.0 + 3.0 * exp(-((pixel - 112.8) / 4.0) ** 2.0) for pixel in pixels])
    ax = WCSAxes(wcs)
    ax.plot(pixels, flux)
    ax.coords[0].set_format_unit("Angstrom")
    ax.coords[0].set_axislabel("Wavelength (Å)")
    ax.set_ylabel("Flux")
    ax.grid()
    ax.savefig("spectrum.svg")
```

The figure is the hydrogen line Hα on a flat spectrum, with 6450, 6500, 6550, 6600 and 6650 written
below it. `ax.coords` holds the one coordinate:

| Method | What it does |
| --- | --- |
| `set_format_unit(unit)` | The unit the labels count, as text: `"Angstrom"`, `"GHz"`, `"km/s"`. A system [holds its spectral axis in SI units](astrobaryon-wcs.md#spectra-and-the-points-of-a-cube), so without this a wavelength is written in metres, `0.00000065`. `ValueError` for text that is no unit and for a unit of another kind |
| `set_ticks(number=5)` | About so many ticks, 1, 2 or 5 times a power of ten of that unit apart |
| `set_ticks(spacing=100.0 * u.AA)` | A tick at every whole multiple of a wavelength, a frequency or a velocity; the program stops for a step of another kind than the axis |
| `set_major_formatter("x.xx")` | So many digits after the point; as many as the step needs unless set |
| `set_axislabel(text)` | What the axis is called: AstroPy's name for what it measures or the header's `CNAME`, and the unit, `em.wl [Å]`, unless set |
| `grid(...)` | Upright lines at the ticks |

The lines are at the pixels where the coordinate takes each value, so a grating's wavelengths that
run backwards, or steps that are not even, are marked where they are.
`frame_class=RectangularFrame1D`, AstroPy's name for this frame, may be given and changes nothing.

For an angle too, `set_format_unit("deg")` writes a right ascension in degrees, and `"hourangle"`
in hours.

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
| `Quadrangle((266.0, -28.9) * u.deg, ...)` | `Quadrangle((266.0 * u.deg, -28.9 * u.deg), ...)` | A pair of quantities, each with its unit; `SphericalCircle` too |
| `SphericalCircle(...)` without `transform`, `vertex_unit=` | `transform` is needed | The shape is made in pixels; angles are in degrees |
| `ax.get_transform(other_wcs)`, `ax.get_transform("pixel")` | Not built | Draw in pixels with `Circle`, `Rectangle` and the rest of byplot |
| `add_beam(ax, header=header)` | The same, or `add_beam(ax, header)` | `fontproperties` and `fill_bar` of `add_scalebar` are not built |
| `EllipticalFrame` with ticks on its upright line, or chosen with `set_ticks_position` | Not built | The longitude is on the line across, the latitude on the oval: AstroPy's own choice |
| A frame of one's own, from `BaseFrame` | Not built | `frame_class` is `RectangularFrame`, `EllipticalFrame` or `RectangularFrame1D` |
| `set_format_unit(u.AA)`, `decimal=`, `show_decimal_unit=` | `set_format_unit("Angstrom")` | Text, which AstroPy takes too; an angle takes `"deg"` and `"hourangle"` alone |
| Labels of a spectrum in another unit | As many digits as the step needs in that unit | AstroPy counts the digits in the system's own unit: `5000.00000000` Å, and `1` for each of 1.405, 1.41 and 1.415 GHz. With `set_major_formatter` both write the same |
| Energies in joules, `ENER` | Ticks as for any axis | AstroPy draws none: it takes values that differ by less than 1e-13 for equal |
| `set_major_formatter("%.3f")` | `"x.xxx"` | |
| `spacing=` with `set_format_unit` and a formatter that cannot write it | The nearest step that it can | The same, with a warning |
| `overlay = ax.get_coords_overlay("fk5")`, then `overlay.grid()` | `ax.get_coords_overlay("fk5")`, then `ax.overlays[-1].grid()` | The plot keeps [the overlay](#a-second-system-of-coordinates). Where the system has the declination first, AstroPy takes it for the longitude and marks another part of the sky; here the overlay is right |
| `ax.get_coords_overlay(other_wcs)`, or a frame such as `FK5(equinox="J1975")` | Not built | The frame is a name |
| Ticks of an overlay on all four edges | At the top and the right, where its labels are | |
| Image cubes | Not built | |
| `from astropy.visualization.wcsaxes.utils import select_step_degree`, `select_step_hour`, `select_step_scalar` | The same names in `astrobaryon.visualization.wcsaxes.utils` | The step is in degrees or hours, where AstroPy gives it in its own unit, `15 arcmin`; one wider than the sky stops the program, where AstroPy raises `IndexError` |
| A plain axis beside a sky axis | `ValueError` | |
| Helioprojective axes in arcseconds from -180 to 180 | In degrees from 0 to 360 | `set_major_formatter("s")` writes arcseconds |

## Validation

`crates/driver/tests/build/astrobaryon_sky_axes.rs` checks fifteen images that
`tests/fixtures/astrobaryon_sky_axes/record.py` recorded with AstroPy 8.0.3 and matplotlib 3.10.8:
from a fifth of an arcsecond of sky to all of it, turned, across the pole and across 0ʰ, in Galactic
coordinates, with the declination first, and with chosen formats, counts and steps. Every label is
AstroPy's, on the edge AstroPy puts it when it may choose between these two. Every tick and grid
line lies within 1e-7 pixels of AstroPy's (1e-8 seen). `record_shapes.py` recorded the outlines of
three circles and a field, which agree to 1e-11 pixels, and the boxes of three beams and four scale
bars, which lie where matplotlib's do within 0.005 points, or 0.33 with a label. `record_ovals.py`
recorded three maps in an oval frame, one of them off centre: they have AstroPy's ticks, within
0.01 points, and its labels and no others, within half a point. `record_spectra.py` recorded
fifteen plots over one axis, forward, backward and in other units: they have AstroPy's names, ticks
and labels, within 1e-7 pixels. `record_overlays.py` recorded ten overlays with matplotlib
3.11.2, in six frames, from a field of two degrees to all the sky, over a pole and over 0°: they
have AstroPy's names and labels at the top and the right, and its ticks and grid lines within 1e-7
pixels (1e-11 seen).
