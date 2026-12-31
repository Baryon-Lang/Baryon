# Photutils' pill apertures

A pill is a rectangle with round ends: every point within `width / 2` of a straight line. It fits
the trail of a satellite or an asteroid, or a star in an exposure whose tracking slipped.
`PillAperture` and `PillAnnulus`, the ring around one, are Photutils-Baryon's port of the classes
that Photutils 3.2.0 added to `photutils.aperture` (roadmap 4.7.79). What they share with every
aperture, positions, masks, drawing and photometry, is on [Photutils' aperture
photometry](photutils-aperture.md).

## `PillAperture` and `PillAnnulus`

| Form | Gives |
| --- | --- |
| `PillAperture(positions, length, width, *, theta=0.0)` | Pills `length` pixels from tip to tip (along `x` before turning) and `width` across, turned `theta` radians counterclockwise about each position |
| `PillAnnulus(positions, length_in, length_out, width_in, *, theta=0.0)` | Rings from the pill `length_in` by `width_in` to the pill `length_out` by `width_out` |
| `.length`, `.width`, `.length_in`, `.length_out`, `.width_in`, `.theta` | The sizes, and the angle as a `Quantity` in `rad` |
| `.width_out` | `width_in + (length_out - length_in)`: the ring is as thick at its sides as at its ends, so it is not an argument |
| `.area` | The exact area in square pixels |

`positions` is `(x, y)` for one, a list of them or an array. `theta` is a number of radians, or an
angle with a unit, such as `theta=30.0 * u.deg`, and is given by name. They raise `ValueError`
with Photutils' messages for a size that is not above zero, a `length_out` not above `length_in`,
a pill wider than it is long, or a bad position. A pill as long as it is wide is a circle.

This measures a star smeared over 30 pixels, with the sky from a ring around it:

```python
from math import cos, exp, sin

from photutils.aperture import PillAnnulus, PillAperture, aperture_photometry


def trailed_star() -> Array[f64, 2]:
    """A star smeared over 30 pixels at 0.5 radians about (40, 30), on a sky of 5."""
    image: Array[f64, 2] = Array.zeros((60, 80))
    for row in range(60):
        for column in range(80):
            x = float(column) - 40.0
            y = float(row) - 30.0
            along = max(abs(x * cos(0.5) + y * sin(0.5)) - 15.0, 0.0)
            across = y * cos(0.5) - x * sin(0.5)
            image[row, column] = 5.0 + 50.0 * exp(-(along**2 + across**2) / 4.5)
    return image


def main() -> Raises[None, ValueError]:
    image = trailed_star()
    trail = PillAperture((40.0, 30.0), length=42.0, width=12.0, theta=0.5)
    ring = PillAnnulus((40.0, 30.0), length_in=46.0, length_out=58.0, width_in=16.0, theta=0.5)
    sky = aperture_photometry(image, ring).aperture_sum[0] / ring.area
    flux = aperture_photometry(image, trail).aperture_sum[0] - sky * trail.area
    print(f"sky {sky:.3f}, trail {flux:.2f}")
    print(trail)
    print(f"{ring!r}")
```

It prints

```text
sky 5.000, trail 6345.97
<photutils.aperture.PillAperture>
positions: [[40., 30.]]
length: 42.0
width: 12.0
theta: 0.5 rad
PillAnnulus([[40., 30.]], length_in=46.0, length_out=58.0, width_in=16.0, theta=0.5 rad)
```

The star's whole flux is 6346.78: a pill 6 pixels to each side of a trail 1.5 pixels wide holds
all but 0.01% of it.

## On the sky

`SkyPillAperture(positions, length, width, *, theta=0.0 * u.deg)` and `SkyPillAnnulus(positions,
length_in, length_out, width_in, *, theta=0.0 * u.deg)` are placed at `SkyCoord`s and sized in
angles, as the other [sky apertures](photutils-sky-apertures.md) are: `theta` is the position
angle of the length, east of north. `to_pixel(wcs)` and `to_sky(wcs)` carry a pill through the
system's stretch and turn at the first position. An annulus carries its inner pill, and scales its
thickness as that pill's width is scaled. Where a sheared system makes a nearly round pill wider
than long, it becomes a circle of that width.

## Accuracy

A pixel's fraction is exact with `method="exact"`. Beside the straight part the pixel is clipped
as for a rectangle; at an end it is cut by the end's circle; across the line where the two meet,
the rectangle's share and each half disc's are added up.

`crates/driver/tests/build/photutils_pills.rs` checks 300 random pills and rings, long, tiny,
thinner than a pixel and round, off the image and on its edges, with and without errors and a
mask, by all three methods: the areas, the boxes, the sums and their errors are those of Photutils
3.2.0 to the last bit, and so is every weight of 40 masks. Through the 40 systems of the sky
apertures' tests, positions agree within 1e-8 pixels (seen 4e-10), sizes and sums within 1e-8 of
themselves (seen 7e-10) and angles within 1e-6 degrees (seen 3e-8); the angle of a circle, which
turns nothing, is not compared.

On one core, summing 5,000 pills or rings takes 0.5 to 0.9 of Photutils' time with `"center"` and
`"subpixel"`. With `"exact"` it takes as long for trails 30 pixels long, to within 10%, and 1.1 to
1.2 times as long for pills of 4 by 3 pixels, nearly all of whose pixels cross an edge: that time
is spread over the arcs, the clipping and the rounded arctangents and arcsines. More cores share
the pills among them.

## For Photutils users

| Photutils 3.2.0 | Photutils-Baryon | Differences |
| --- | --- | --- |
| `PillAperture((30, 40), length=20, width=6, theta=Angle(30, "deg"))` | `PillAperture((30.0, 40.0), length=20, width=6, theta=30.0 * u.deg)` | Positions are floats |
| `PillAnnulus((30, 40), length_in=20, length_out=30, width_in=6)` | `PillAnnulus((30.0, 40.0), length_in=20, length_out=30, width_in=6)` | Positions are floats |
| `SkyPillAperture`, `SkyPillAnnulus` | The same | Sizes are held in arcseconds and `theta` in degrees |
