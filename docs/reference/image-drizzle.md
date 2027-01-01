# Drizzle: many shifted frames on a finer grid

`drizzle` of [`images.stacking`](image-stacking.md) makes one frame of many on a grid with smaller
pixels. The frames must each be shifted by another part of a pixel, which guiding errors or dithering
between exposures give. It is the method of Fruchter and Hook (2002), made for the Hubble telescope.

| Name | What it is |
| --- | --- |
| [`drizzle(frames, transforms, *, scale=2.0, pixfrac=1.0, shape=None, weights=None, scales=None, offsets=None, color=None, mosaic="RGGB")`](#one-frame-of-many) | A `Drizzled`: the new frame, `image`, and how much fell on each of its pixels, `weight` |
| `drizzle(paths, transforms, ...)` | The same for files, one in memory at a time |

## When to use it

- **Frames straight from a colour camera.** Its pixels each see one colour, and the usual way fills in the
  others from their neighbours, which widens the stars. `drizzle` puts every pixel where it belongs and
  fills in nothing.
- **Frames with bad pixels.** A missing pixel leaves no ring around it, as resampling does.
- **Not for sharpness alone.** On ordinary frames without bad pixels,
  [`resample`](image-transforms.md) to a grid twice as fine and then [`stack`](image-stacking.md) give
  stars as sharp with less noise, and can throw out satellites on the way.

This was measured on 60 drawn frames with random shifts of a few pixels and turns of a degree. The
noise is that of one pixel of the finer grid, times the square root of the number of frames, where a
pixel of a frame has 1:

| Frames | Method | Width of a star, in pixels of a frame | Noise |
| --- | --- | --- | --- |
| Grey, stars of 1.46 pixels | `resample`, then the mean | 1.60 | 0.88 |
| | `drizzle`, `pixfrac=1.0` | 1.66 | 0.84 |
| | `drizzle`, `pixfrac=0.7` | 1.58 | 1.09 |
| | `drizzle`, `pixfrac=0.5` | 1.55 | 1.33 |
| Colour camera, red, stars of 2.11 pixels | Colours filled in, `resample`, then the mean | 2.76 | 0.71 |
| | `drizzle`, `pixfrac=1.0` | 2.23 | 1.65 |
| Colour camera, green | Colours filled in, `resample`, then the mean | 2.44 | 0.73 |
| | `drizzle`, `pixfrac=1.0` | 2.25 | 1.18 |

Filling in and resampling spread the noise over neighbouring pixels, so it looks lower than it is.
Over a square of 4 pixels a side, all of the grey rows have the same noise within 6%, and the
drizzled colours have 8% to 14% more than the filled-in ones.

## One frame of many

`transforms` has one [`Transform`](image-transforms.md) for each frame, which takes it onto the field of
the first, as [`match_stars`](image-transforms.md) and `match_frames` find it. The frames themselves are
not moved first. This program draws a star narrower than two pixels, in 16 frames that each lie a
little elsewhere:

```python
from math import exp, isfinite

from images.stacking import drizzle
from images.transforms import Transform
from random import Philox


def main() -> Raises[None, ValueError]:
    draw = Philox(3)
    frames: list[Array[f64, 2]] = []
    transforms: list[Transform] = []
    for _ in range(16):
        x, y = 2.0 * draw.uniform(), 2.0 * draw.uniform()
        frame: Array[f64, 2] = Array.zeros((24, 32))
        for row in range(24):
            for column in range(32):
                apart = (f64(column) - 15.0 - x) ** 2 + (f64(row) - 11.0 - y) ** 2
                frame[row, column] = 1000.0 * exp(-apart / 0.8)
        frames.append(frame)
        transforms.append(Transform.shift(-x, -y))

    made = drizzle(frames, transforms, pixfrac=0.6)
    print(f"{made.image.shape}, all filled: {isfinite(made.image[4:40, 4:56]).all()}")
    print(f"weights from {made.weight[4:40, 4:56].min():.1f} to {made.weight.max():.1f}")
    print(f"the star's light: {made.image[4:40, 4:56].sum() / 4.0:.0f}")
    print(f"in the first frame: {frames[0].sum():.0f}")
```

It prints:

```text
(48, 64), all filled: True
weights from 12.3 to 20.2
the star's light: 2514
in the first frame: 2516
```

- **`scale`** is how many new pixels lie along one of a frame, 0.1 to 10. The picture has 4 times as many
  pixels at the 2 it is unless given.
- **`pixfrac`** shrinks each pixel before it is laid down. Take 1.0 for few frames, and 0.6 to 0.8 for 15
  or more at `scale=2.0`. Too small a value leaves holes, which are NaN, and uneven weights. Look at the
  smallest `weight` before going lower.
- **`weight`** is 1 on average for a frame of weight 1. It falls to 0 where nothing fell, and
  `image` is NaN there.
- **The values stay brightness for one pixel of a frame,** as with `resample`. Divide by `scale` squared
  for sums over the new pixels, as the program does.
- **`weights`, `scales` and `offsets`** are those of `stack`, and
  [`match_levels`](image-stacking.md#frames-that-differ) works them out.
- **`shape`** is the rows and columns of the picture. Unless given it covers the first frame.
- **Neighbouring pixels share drops,** so the noise of a sum over several is more than their own noise
  says.

## Leaving out satellites and bad pixels

`drizzle` takes no `clip`: hardly two frames have a drop at quite the same place, so there is nothing to
compare. Find what is far off on the frames' own grid instead, and set it to NaN. Stack the aligned
frames with a rule, take the clean stack back to where each frame lies, and compare:

```python
from math import nan

from astrobaryon.stats import SigmaClip
from images.stacking import drizzle, stack
from images.transforms import Transform, resample
from photutils.datasets import make_noise_image


def main() -> Raises[None, ValueError]:
    frames: list[Array[f64, 2]] = []
    aligned: list[Array[f64, 2]] = []
    transforms: list[Transform] = []
    for i in range(12):
        frame = make_noise_image((60, 80), mean=100.0, stddev=4.0, seed=i)
        if i == 5:
            frame[30, :] = 900.0
        transform = Transform.shift(0.37 * f64(i % 4), 0.29 * f64(i % 5))
        aligned.append(resample(frame, transform))
        frames.append(frame.copy())
        transforms.append(transform)

    clean = stack(aligned, clip=SigmaClip(5.0, stdfunc="mad_std")).image
    left_out = 0
    for i in range(12):
        expected = resample(clean, transforms[i].inverse())
        for row in range(60):
            for column in range(80):
                if abs(frames[i][row, column] - expected[row, column]) > 5.0 * 4.0:
                    frames[i][row, column] = nan
                    left_out += 1
    made = drizzle(frames, transforms, pixfrac=0.8)
    print(f"{left_out} pixels left out")
    print(f"on the trail: {made.image[60:63, 10:150].mean():.1f}")
```

It prints:

```text
80 pixels left out
on the trail: 99.9
```

Known bad pixels of the camera are set to NaN in every frame in the same way.

## Frames from a colour camera

Give the raw frames, one number for each pixel, and the `color` to make, `"R"`, `"G"` or `"B"`. Only the
pixels of that colour are dropped, so three calls make a colour picture. `mosaic` says how the colours
lie: the first two pixels of the first row, then of the second, such as `"RGGB"` or `"GRBG"`. A camera's
manual or the `BAYERPAT` card of its FITS files has it.

```python
from images.stacking import drizzle
from images.transforms import Transform


def main() -> Raises[None, ValueError]:
    # A flat red field: 80 where the filter is red, 30 and 10 behind green and blue.
    raw: Array[f64, 2] = Array.zeros((40, 60))
    for row in range(40):
        for column in range(60):
            red = row % 2 == 0 and column % 2 == 0
            blue = row % 2 == 1 and column % 2 == 1
            raw[row, column] = 80.0 if red else 10.0 if blue else 30.0
    frames: list[Array[f64, 2]] = []
    transforms: list[Transform] = []
    for i in range(16):
        frames.append(raw.copy())
        transforms.append(Transform.shift(f64(i % 4) * 0.55, f64(i // 4) * 0.55))

    for color in ["R", "G", "B"]:
        made = drizzle(frames, transforms, color=color)
        inside = made.image[10:70, 10:110].copy()
        print(color, f"{inside.min():.1f} {inside.max():.1f} {made.weight[10:70, 10:110].mean():.1f}")
```

It prints:

```text
R 80.0 80.0 4.0
G 30.0 30.0 8.0
B 10.0 10.0 4.0
```

Red and blue have a quarter of the pixels each, so they need four times as many frames as grey ones to
leave no holes, and each picture's `weight` is a quarter, or for green a half, of the number of frames.
Shifts must reach over 2 pixels to fill the places between those of one colour.

## Errors

`ValueError` when there are no frames or not one transform for each, when `scale` is not from 0.1 to 10,
when `pixfrac` is not above 0 and at most 1, for a side of `shape` below 1, for a `color` or `mosaic` of
other letters, and for `weights`, `scales` and `offsets` as in `stack`. Given paths, also `OSError` when a
file cannot be read or is no frame.

## Coming from STScI's drizzle

| `drizzle.resample.Drizzle` | Here |
| --- | --- |
| `add_image(data, exptime, pixmap, ...)` for each frame | One call with all frames |
| `pixmap`, the place of every pixel | A `Transform` for each frame |
| `kernel="square"` | The only kernel |
| `out_img`, `out_wht` | `image`, and `weight`, which is `out_wht` times `scale` squared |
| `weight_map` | `weights`, one for each frame, and NaN for a pixel that must not count |
| `fillval` | NaN |

- **The other drops are not here** because they gain nothing: a round drop of `pixfrac=1.0` gives the
  width and the noise of a square one of 0.85, and a Gaussian one of 0.5 those of a square one of 0.7.
- **The edges count.** The package leaves out drops whose middle lies outside the picture and part of those
  at the edge of a frame. Here each adds the part that falls on the picture.
- Camera distortions, which `pixmap` can hold and a `Transform` cannot, are not taken out.

## Cost

Release builds, frames of 4096 by 4096 in `f32`, `scale=2.0`, `pixfrac=0.7`, for each further frame:

| Frame | 4 cores | 1 core | STScI's package, which uses 1 core |
| --- | --- | --- | --- |
| Shifted | 0.9 s | 2.6 to 4.1 s | 2.3 to 3.5 s |
| Turned by half a degree | 1.1 s | 4.2 to 4.5 s | 4.6 s |
| Turned by 45 degrees | 1.7 s | 6.4 s | 4.7 s |

On one core the two are about as fast, and the package is faster for frames turned far. Its times leave
out working out where each pixel goes, which the caller does. The gain here is from using every core.

The new frame of 8192 by 8192 takes 1 GB for its picture and weight, and as much again while it is made.

## How it is checked

`crates/driver/tests/build/image_drizzle.rs` drizzles four small frames, moved, turned and mirrored, one
with a missing pixel, with weights, scales and offsets, in four cases, one of a colour. The pictures and
weights are those of STScI's `drizzle` 3.1.0 to the rounding of its 32-bit numbers. In a perspective
the weights add up to the number of pixels, and a flat frame stays flat to 1 part in 10¹². Files
and `f32` give the same bits. Every program on this page is run.
