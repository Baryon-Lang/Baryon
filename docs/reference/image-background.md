# The sky under a picture: gradients and the first stretch

A stack of frames is not yet a picture. Towns, the Moon and a lens leave the sky brighter on one
side than on the other, and nearly all its values lie so close to the dark end that a screen shows
black. [`images.stacking`](image-stacking.md) has a tool for each.

| Name | What it is |
| --- | --- |
| [`fit_background(image, degree=2, *, box=32, sigma_lower=3.0, sigma_upper=2.0)`](#a-surface-without-help) | The sky under a frame as a polynomial surface, from samples it chooses itself |
| [`fit_background(image, points, *, box=32, smoothing=0.0)`](#through-your-own-points) | The same as a smooth surface through the sky at points you choose |
| [`Background`](#what-you-get) | The surface, its mean and its samples |
| [`auto_midtones(image, *, target=0.25, clip=2.8)`](#a-first-look) | A stretch for a first look, of one frame or of a list of channels |
| [`Midtones(shadows, midtones, highlights)`](#a-stretch-of-your-own) | A stretch with your own numbers; call it on a frame |

[From raw frames to a picture](../guide/astronomy-picture.md) is the whole way, from the frames of a
camera to a PNG.

## A surface without help

```python
from images.stacking import fit_background


def main() -> Raises[None, ValueError]:
    frame: Array[f64, 2] = Array.zeros((400, 600))
    for row in range(400):
        for column in range(600):
            frame[row, column] = 200.0 + 0.1 * f64(column) + f64((7 * row + 3 * column) % 5)
    frame[100:110, 200:210] = frame[100:110, 200:210] + 5000.0  # a star
    sky = fit_background(frame, 1)
    flat = frame - sky.image
    print(f"the sky goes from {sky.image[0, 0]:.1f} to {sky.image[0, 599]:.1f}")
    left = flat[0, :50].mean()
    print(f"without it: {left:.2f} at the left, {flat[0, 550:].mean():.2f} at the right")
    print(f"the star is still {flat[105, 205]:.0f} high")
```

```text
the sky goes from 202.0 to 261.9
without it: 0.00 at the left, 0.00 at the right
the star is still 4998 high
```

The frame is cut into boxes of about `box` by `box` pixels. Each gives one sample: the median of its
values, once those far from it, its stars, are thrown out. A polynomial in x and y is fitted to the
samples. Then those more than `sigma_upper` spreads above the surface or `sigma_lower` below it go
and it is fitted again, until none goes. The bound above is the nearer one, since what is not sky is
nearly always brighter than the sky.

**Subtract or divide.** Subtract what was added to the light, as by a town, the Moon or a warm
camera: `frame - sky.image`, or `frame - sky.image + sky.level` to keep the sky where it was. Divide
by what was taken from it, as in the corners of a lens when there was no flat field: `frame /
sky.image * sky.level`.

**Choose the degree as low as you can.** 1 is a slope, and 2, the default, fits most gradients.
Each step up, to 6 at most, follows the sky more closely and nebulae too.

**Set a large nebula to NaN first.** A surface cannot know whether the middle of a frame is bright
from a nebula or from a gradient. On a made frame of 1200 by 800 pixels with a sky of 120 units of
gradient and noise of 5, a surface of degree 3 was off by 0.06 with no nebula or one whose standard
deviation is 60 pixels, and by 2.5 with one of 150 pixels. Pixels that are NaN do not count, and the
surface goes on beneath them. This nebula is 50 high:

```python
from images.stacking import fit_background
from math import exp, nan


def main() -> Raises[None, ValueError]:
    frame: Array[f64, 2] = Array.zeros((400, 600))
    for row in range(400):
        for column in range(600):
            away = (f64(row) - 200.0) ** 2 + (f64(column) - 300.0) ** 2
            frame[row, column] = 100.0 + 0.1 * f64(column) + 50.0 * exp(-away / 20000.0)
    masked = frame.copy()
    masked[20:380, 80:520] = nan
    for name, sky in [("all", fit_background(frame)), ("masked", fit_background(masked))]:
        print(f"{name}: the nebula is {frame[200, 300] - sky.image[200, 300]:.1f} high")
```

```text
all: the nebula is 34.6 high
masked: the nebula is 44.4 high
```

## Through your own points

Where a nebula leaves only some of the sky free, say where that is: `points` holds a column and a
row in each of its rows. The median around each point, without its stars, is a sample, and a
thin-plate spline goes through the samples. It takes the shape of a thin sheet of metal held at
those places.

```python
from images.stacking import fit_background


def main() -> Raises[None, ValueError]:
    frame: Array[f64, 2] = Array.zeros((400, 600))
    for row in range(400):
        for column in range(600):
            x = f64(column) / 600.0
            frame[row, column] = 200.0 + 60.0 * x * x + f64((7 * row + 3 * column) % 5)
    points = Array([
        [20.0, 20.0], [300.0, 20.0], [580.0, 20.0], [150.0, 200.0], [450.0, 200.0],
        [20.0, 380.0], [300.0, 380.0], [580.0, 380.0],
    ])
    sky = fit_background(frame, points)
    left = frame - sky.image
    print(f"left over: {left.min():.1f} to {left.max():.1f}, with noise from -2 to 2")
```

```text
left over: -3.8 to 4.2, with noise from -2 to 2
```

What is left beyond the noise is the part of the curve that eight points miss. Spread the points
over the whole frame: between them the surface is well held, beyond the last one it is a guess.
`smoothing` above 0 lets it pass near the samples instead of through them, which takes their noise
out: try 0.01, and 1 leaves hardly more than a plane.

## What you get

| Field of `Background` | What it is |
| --- | --- |
| `image` | The surface, as large as the frame, without gaps |
| `level` | Its mean |
| `x`, `y` | The middle of each sample, in pixels |
| `values` | The sky each sample shows, NaN where half its pixels or more are missing |
| `used` | Whether the surface was fitted to it |

Plot `x` and `y` where `used` is `True` over the frame to see whether the samples lie on sky.

## A first look

`auto_midtones` finds a stretch that makes the sky dark grey, `target`, and what rises a little
above it visible. Black lies `clip` spreads of the noise below the sky. The result is for looking
and for a picture: do not measure on it.

```python
from images.stacking import auto_midtones


def main() -> Raises[None, ValueError]:
    frame: Array[f64, 2] = Array.zeros((100, 100))
    for row in range(100):
        for column in range(100):
            frame[row, column] = 500.0 + f64((7 * row + 3 * column) % 5)
    frame[50, 50] = 60000.0  # a star
    frame[20:30, 20:30] = frame[20:30, 20:30] + 10.0  # a faint cloud
    stretch = auto_midtones(frame)
    shown = stretch(frame)
    print(f"black is {stretch.shadows:.1f} and white {stretch.highlights:.1f}")
    cloud = shown[20:30, 20:30].mean()
    print(f"sky {shown[90, :].mean():.2f}, cloud {cloud:.2f}, star {shown[50, 50]}")
```

```text
black is 500.0 and white 60000.0
sky 0.23, cloud 0.66, star 1.0
```

**A picture in color** needs one stretch for its three channels, or the colors shift. Bring their
skies to one level first, by subtracting the surface of each, then give a list: `auto_midtones([red,
green, blue])`. It uses the means of their medians and spreads.

## A stretch of your own

`Midtones(shadows, midtones, highlights)` takes `shadows` to 0, `highlights` to 1 and the value that
lies `midtones` of the way between them to a half: 0.5 keeps all in line, and a smaller number
brightens. The curve between is `(m - 1) x / ((2 m - 1) x - m)`, the midtones transfer function of
the [XISF 1.0 specification](https://pixinsight.com/doc/docs/XISF-1.0-spec/XISF-1.0-spec.html).
Values beyond the ends are cut off, and NaN becomes 0.

```python
from images.stacking import Midtones


def main() -> Raises[None, ValueError]:
    stretch = Midtones(100.0, 0.2, 1100.0)
    print(stretch(Array([[90.0, 100.0, 300.0, 1100.0]])))
```

```text
[[0.  0.  0.5 1. ]]
```

## Errors

Each of these raises `ValueError`: a `degree` that is not from 0 to 6, a `box` below 1, bounds that
are not above 0, a `smoothing` below 0, a point outside the frame, and too few samples for the
surface. So do a `target` or `midtones` that does not lie between 0 and 1, black that does not lie
below white, and an image with one value only.

## Cost

A frame of 6000 by 4000 pixels on 4 cores: 0.2 s for a polynomial of degree 2 or 4, 2.7 s for a
surface through 40 points, whose time grows with their number, 0.4 s for `auto_midtones` and 0.04 s
for the stretch itself.

## How it is checked

`crates/driver/tests/build/image_background.rs` fits surfaces of five degrees with two sizes of
boxes to a made frame with stars, a nebula and a corner without values. Each has the numbers of
AstroPy 8.0.3's `FittingWithOutlierRemoval` with `LinearLSQFitter` and `sigma_clip`, to 1 part in
10^8, and the same samples thrown out. The surfaces through points are those of SciPy's
`RBFInterpolator`, and `auto_midtones` is compared with the same rule written in NumPy.

The methods are published: clipping around the median by Bertin and Arnouts (*SExtractor: Software
for source extraction*, 1996), the spread by Rousseeuw and Croux (*Alternatives to the Median
Absolute Deviation*, 1993), and the thin-plate spline by Duchon (1977) and Meinguet (1979). That a
surface takes faint, wide light with it was measured on survey images by Kelvin and others (arXiv
2301.05793, 2023).
