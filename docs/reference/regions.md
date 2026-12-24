# Region files

`regions` reads and writes the region files of SAOImage DS9, the astronomer's image viewer: circles,
ellipses, boxes, rings and polygons drawn on an image, saved as text. It is named as AstroPy's
`regions` package, whose 0.13 it follows (roadmap 4.7.35). Each region holds one of
[Photutils-Baryon's apertures](photutils-aperture.md), ready to measure with.

```python
from photutils.aperture import CircularAperture, aperture_photometry
from photutils.datasets import make_4gaussians_image
from regions import Region, Regions

FILE: Final = """# Region file format: DS9 version 4.1
global color=green
image
circle(31,41,5) # text={star 1} tag={bright}
-circle(62,18,4) # color=red
line(10,10,40,40)
"""


def main() -> Raises[None, ValueError]:
    regions = Regions.parse(FILE)
    for region in regions:
        match region.aperture:
            case CircularAperture() as circle:
                print(circle.positions, circle.r, region.text, region.include, region.settings)
            case _:
                print("another shape")
    for missed in regions.skipped:
        print(missed.reason)
    image = make_4gaussians_image(noise=False)
    flux = aperture_photometry(image, regions[0].to_pixel()).aperture_sum[0]
    print(f"{flux:.3f}")
    regions.append(Region(CircularAperture([(5.0, 6.0), (7.0, 8.0)], r=2.0), tags=["pair"]))
    print(regions.serialize(precision=2))
```

It prints:

```text
[[30. 40.]] 5.0 star 1 True {'color': 'green'}
[[61. 17.]] 4.0  False {'color': 'red'}
a line has no area
2539.875
# Region file format: DS9 Baryon regions
image
circle(31.00,41.00,5.00) # color=green text={star 1} tag={bright}
-circle(62.00,18.00,4.00) # color=red
circle(6.00,7.00,2.00) # tag={pair}
circle(8.00,9.00,2.00) # tag={pair}
```

and warns that the line was left out. DS9 counts pixels from 1 and Baryon from 0, so the circle at
`31,41` is read as `(30.0, 40.0)`, and written as `31,41` again.

## Reading and writing

| Form | Gives |
| --- | --- |
| `Regions.read(path)` | The regions of a file. Raises `OSError` when it cannot be read |
| `Regions.parse(text)` | The regions of a file's contents |
| `regions.write(path, *, precision=8, overwrite=False)` | Writes the file. Raises `OSError` when it is there already, unless `overwrite` |
| `regions.serialize(*, precision=8)` | The contents that `write` writes |
| `Regions(list)`, `regions.append(region)` | A list of one's own, and one more in it |
| `len(regions)`, `regions[0]`, `regions[-1]`, `for region in regions` | As a list. An index gives the region itself, not a copy |
| `regions.regions`, `regions.skipped` | The list of regions, and the list of what no aperture can hold |

`precision` is the number of decimals, 0 to 12: of a pixel, of a degree for a position on the sky,
and of an arcsecond for a size there. Both calls take time in proportion to the file: 100,000
circles take 2.9 s to read and 0.8 s to write in a `--release` build.

## The outlines of detected sources

`segm.to_regions()` of a [segmentation image](photutils-segmentation.md) is a polygon round each
source, with its label as the text, so a detection can be looked at in DS9, corrected there and
read back as apertures:

```python
segm.to_regions(settings={"color": "red"}).write("sources.reg")
```

Where two pixels of a source touch only at a corner, its outline meets itself there. Such a polygon
is read and written as it is, although `PolygonAperture.from_vertices` refuses one and Photutils
leaves it out: the pixels inside are clear.

## A region

`Region(aperture, *, include=True, text="", tags=[], settings={})` is an aperture and what the file
says about it.

| Field or method | Gives |
| --- | --- |
| `region.aperture` | The aperture, one of the seven shapes in pixels or the seven on the sky; its type is `AnyAperture`, the union of the fourteen, which a function that takes any of them can name. `match` takes it apart, as above |
| `region.is_sky` | Whether it is one of those on the sky |
| `region.to_pixel(wcs=None)` | The aperture in pixels, which a [`WCS`](astrobaryon-wcs.md) places when it is on the sky. Raises `ValueError` for such a one without `wcs` |
| `region.include` | `False` for a region with DS9's `-` sign, an area to leave out |
| `region.text`, `region.tags` | Its label, and the names of the groups it is in |
| `region.settings` | DS9's other settings as text, such as `region.settings["color"]`, a `global` line's among them |

An aperture of many positions is written as a region at each of them.

## What a file may hold

| DS9 | Read as |
| --- | --- |
| `circle`, `ellipse`, `box`, `polygon` | `CircularAperture`, `EllipticalAperture`, `RectangularAperture`, `PolygonAperture`, or the `Sky` form of each |
| `annulus`, and `ellipse` or `box` with several sizes | `CircularAnnulus`, `EllipticalAnnulus`, `RectangularAnnulus`: one region for each ring, all with the same settings |
| `image` | Pixels |
| `fk5`, `j2000`, `fk4`, `b1950`, `icrs`, `galactic`, `ecliptic` | The sky |
| `composite(...)` | The shapes in it, each on its own with the composite's settings |

Positions on the sky are in degrees, in radians with an `r`, or in hours or degrees, minutes and
seconds; sizes are in degrees, minutes (`'`), seconds (`"`) or radians.

A shape that no aperture can hold is never dropped in silence. It gives an `AstropyUserWarning`,
and it is in `regions.skipped`, a `list[SkippedRegion]`. The `line` of a `SkippedRegion` is the text
of the file, and its `reason` says why:

| In the file | Reason |
| --- | --- |
| `line`, `vector`, `text`, `point`, `ruler`, `compass`, `projection` | It has no area |
| `panda`, `epanda`, `bpanda` | No aperture has the shape |
| A shape in `physical`, `detector`, `amplifier`, `linear` or a second WCS | The frame is not supported |
| A radius of 0, a ring from a radius of 0, a polygon with sides that cross | The aperture's own error |
| A pixel size in arcseconds, a sky size with a unit DS9 does not have | The value cannot be read |

A line that is not DS9's at all raises `ValueError` with the line in its message: one that starts
with no name, or a shape with too few or too many values, or with a size that is not a number.

## Writing

The file gives sizes on the sky in arcseconds, an excluded region its `-` sign, and the frame once at
the top when every region shares it. `ValueError` is raised for what DS9's format cannot hold: a
position in a frame it does not have, FK5 or FK4 at another equinox than J2000 or B1950, a label of
several lines, or one with braces and both kinds of quote.

## For `regions` users

| `regions` | Baryon | Differences |
| --- | --- | --- |
| `Regions.read(path, format="ds9")` | `Regions.read(path)` | DS9 files only: no CRTF, FITS regions or STC-S |
| `CirclePixelRegion(PixCoord(30, 40), radius=5)` | `Region(CircularAperture((30.0, 40.0), r=5.0))` | One class with an aperture in it, not a class for each shape |
| `region_to_aperture(region)` of Photutils | `region.aperture` | The aperture is there already |
| `aperture_to_region(aperture)` of Photutils | `Region(aperture)` | One region for all the positions |
| `region.meta["text"]`, `region.meta["tag"]`, `region.meta["include"]` | `region.text`, `region.tags`, `region.include` | Fields |
| `region.meta`, `region.visual` | `region.settings` | One dictionary, with DS9's names and values as text, not matplotlib's |
| Lines, points and text | In `regions.skipped` | `regions` has a class for each; an aperture needs an area |
| A ring from a radius of 0 | In `regions.skipped`, with the file's other rings read | `regions` refuses the whole file |
| `include=0` for an excluded region | The `-` sign before the shape | The form DS9 itself writes |
| `text="a label"` that ends in a quote | Kept whole | `regions` drops the last quote |
| `regions.write(path, format="ds9", overwrite=True)` | `regions.write(path, overwrite=True)` | Sizes on the sky in arcseconds, not degrees |
| `region.contains`, `rotate`, `to_mask`, `region1 & region2` | Not built | An aperture's `to_mask` gives its pixels |

## Validation

`crates/driver/tests/build/ds9_regions.rs` reads a file with every shape, frame and way of writing
an angle that `regions` reads, and compares each aperture with the one that `regions` 0.13 and
Photutils 3.1.1 make of it, `tests/fixtures/ds9_regions/record.py`: names, positions, sizes, angles,
labels, tags and settings agree to all ten digits recorded. It then writes them, reads that file
again and compares once more; the recorder has read the written file with `regions` too, with the same
apertures. The tests also check the reason of each of 10 shapes left out, and 11 errors.
