# From raw frames to a picture

One exposure of a nebula is a dark rectangle with noise in it. This page takes 24 raw frames, eight
through each of a red, a green and a blue filter, to a finished picture in color: it calibrates
them, lays them on each other, stacks them, takes the glow of a town out of the sky, brings the sky
of the three colors to one level and stretches the result. The program draws the frames itself, so
there is nothing to download. It takes about ten minutes to read, and [Line up and stack a night's
frames](astronomy-align.md) is a good page to read first.

![Left, the stack stretched as it is: the sky is brown at the left and nearly black at the right.
Right, the same stack with the gradient taken away: an even dark grey sky, colored stars and a pink
nebula.](images/raw-to-picture.jpg)

Left is the stack without step 4, right is what the program saves.

## The program

File `picture/main.byn`:

```python
"""From the raw frames of a camera to a finished picture in color."""

from astrobaryon.stats import SigmaClip
from images import Image
from images.stacking import auto_midtones, fit_background, stack
from images.transforms import Clamp, Kernel, Motion, Transform, match_stars, resample
from math import exp
from photutils.datasets import make_noise_image
from photutils.detection import DAOStarFinder
from random import Philox

HEIGHT: Final = 400
WIDTH: Final = 600


class Star(Struct, Copy):
    """A star: its place and its peak through the red, the green and the blue filter."""

    x: f64
    y: f64
    light: tuple[f64, f64, f64]


def response() -> Array[f64, 2]:
    """The part of the light that the lens brings to each pixel: two thirds in the corners."""
    out: Array[f64, 2] = Array.zeros((HEIGHT, WIDTH))
    for row in range(HEIGHT):
        for column in range(WIDTH):
            x = f64(column) / 299.5 - 1.0
            y = f64(row) / 199.5 - 1.0
            out[row, column] = 1.0 - 0.17 * (x * x + y * y)
    return out


def sky(stars: list[Star], drift: Transform, color: int) -> Array[f64, 2]:
    """What comes through one filter: the glow of a town at the left, a nebula and the stars."""
    town = [90.0, 60.0, 30.0][color]
    nebula = [60.0, 12.0, 35.0][color]
    back = drift.inverse()
    out: Array[f64, 2] = Array.zeros((HEIGHT, WIDTH))
    for row in range(HEIGHT):
        for column in range(WIDTH):
            x, y = back.apply(f64(column), f64(row))
            away = ((x - 330.0) / 45.0) ** 2 + ((y - 190.0) / 28.0) ** 2
            out[row, column] = 120.0 + nebula * exp(-away / 2.0)
            out[row, column] += town * (1.0 - f64(column) / 599.0) ** 2
    for star in stars:
        x, y = drift.apply(star.x, star.y)
        peak = [star.light[0], star.light[1], star.light[2]][color]
        for row in range(max(int(y) - 9, 0), min(int(y) + 10, HEIGHT)):
            for column in range(max(int(x) - 9, 0), min(int(x) + 10, WIDTH)):
                away = (f64(column) - x) ** 2 + (f64(row) - y) ** 2
                out[row, column] += peak * exp(-away / 3.2)
    return out


def noise(level: f64, seed: int) -> Raises[Array[f64, 2], ValueError]:
    """What the camera adds to each pixel of one exposure: `level` and its noise."""
    return make_noise_image((HEIGHT, WIDTH), mean=level, stddev=4.0, seed=seed)


def found(frame: Array[f64, 2]) -> Raises[Array[f64, 2], RuntimeError | ValueError]:
    """The places of the stars in `frame`, the brightest first."""
    stars = DAOStarFinder(50.0, 3.0)(frame - fit_background(frame).image)
    if stars is None:
        raise ValueError("no stars")
    order = (-stars.flux).argsort()
    out: Array[f64, 2] = Array.zeros((len(order), 2))
    for i in range(len(order)):
        out[i, 0] = stars.x_centroid[order[i]]
        out[i, 1] = stars.y_centroid[order[i]]
    return out


def slope(frame: Array[f64, 2]) -> f64:
    """How much the sky at the left of `frame` differs from that at the right."""
    return abs(frame[20:60, 20:60].mean() - frame[340:380, 540:580].mean())


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    draw = Philox(4)
    stars: list[Star] = []
    for _ in range(150):
        peak = 60.0 + 3000.0 * draw.uniform() ** 8
        warm = 0.6 + 0.8 * draw.uniform()
        x = 15.0 + 570.0 * draw.uniform()
        stars.append(Star(x, 15.0 + 370.0 * draw.uniform(), (peak * warm, peak, peak / warm)))
    lens = response()
    hot: Array[f64, 2] = Array.zeros((HEIGHT, WIDTH))
    for _ in range(300):  # pixels that fill up by themselves
        hot[int(draw.uniform() * 400.0), int(draw.uniform() * 600.0)] = 500.0

    # 1. Masters: the camera with its cover on, and an evenly lit screen through the lens.
    darks = [hot + noise(300.0, seed) for seed in range(100, 120)]
    dark = stack(darks, clip=SigmaClip(3.0)).image
    flats = [20000.0 * lens + hot + noise(300.0, seed) for seed in range(200, 210)]
    flat = stack(flats, clip=SigmaClip(3.0)).image - dark
    flat /= flat.mean()

    pictures: list[Array[f64, 2]] = []
    first: Array[f64, 2] = Array.zeros((0, 2))  # the stars that every frame is laid on
    for color, name in enumerate(["red", "green", "blue"]):
        # 2. Calibrate each frame and lay it on the first.
        frames: list[Array[f64, 2]] = []
        for number in range(8):
            drift = Transform.shift(0.7 * f64(number), 1.3 * f64(color) - 0.4 * f64(number))
            seed = 300 + 10 * color + number
            raw = sky(stars, drift, color) * lens + hot + noise(300.0, seed)
            frame = (raw - dark) / flat
            places = found(frame)
            if len(first) == 0:
                first = places.copy()
            match = match_stars(places, first, Motion.RIGID)
            frames.append(
                resample(frame, match.transform, kernel=Kernel.LANCZOS, clamp=Clamp.BELOW)
            )
        # 3. Stack them, and 4. take the gradient away, which leaves the sky of every color at 0.
        deep = stack(frames, clip=SigmaClip(5.0, stdfunc="mad_std")).image
        flat_sky = deep - fit_background(deep).image
        print(f"{name}: the sky differs by {slope(deep):.0f}, then by {slope(flat_sky):.1f}")
        pictures.append(flat_sky)

    # 5. One stretch for the three, so that the colors keep their balance, and 6. the picture.
    stretch = auto_midtones(pictures)
    print(f"black is {stretch.shadows:.1f}, the midtones are {stretch.midtones:.4f}")
    samples: Array[u8, 3] = Array.zeros((HEIGHT, WIDTH, 3))
    for color in range(3):
        shown = stretch(pictures[color])
        for row in range(HEIGHT):
            for column in range(WIDTH):
                samples[row, column, color] = u8(255.0 * shown[row, column] + 0.5)
    Image.fromarray(samples).save("nebula.png")
```

```text
$ baryon run picture
red: the sky differs by 68, then by 0.5
green: the sky differs by 46, then by 0.1
blue: the sky differs by 22, then by 0.4
black is -4.2, the midtones are 0.0043
```

## What it does

1. **Makes the masters.** A camera adds to every pixel: a level of its own, and in some, the hot
   pixels, much more. Frames taken with the cover on show just that, and their stack is `dark`.
   Frames of an evenly lit screen show how much light the lens brings to each pixel. Their stack,
   without the dark and divided by its mean, is `flat`.
2. **Calibrates each frame**, `(raw - dark) / flat`, which takes the hot pixels away and makes the
   corners as bright as the middle, **and lays it on the first.** `found` takes the sky away
   before it looks for stars, since a threshold above a slanted sky would find more of them on one
   side. Every color is laid on the first red frame, so the three fit each other too.
3. **Stacks the eight frames of each color.** So few need `SigmaClip(5.0, stdfunc="mad_std")`:
   [Throwing out what is far off](../reference/image-stacking.md#throwing-out-what-is-far-off)
   says why. It throws out what crosses one frame only, a satellite or a cosmic ray.
4. **Takes the gradient away.** `fit_background` finds the sky under the stack, stars left out, as
   a smooth surface, and what is left has a sky of 0. In each color, so this is also the step that
   **neutralises the background**: a sky that is 0 in red, green and blue is grey.
5. **Stretches.** `auto_midtones` takes the three colors at once and gives one stretch for them.
   With one for each, a red nebula would lose its color.
6. **Saves the picture** with 8 bits for each color, as a screen shows them.

## With your own frames

- **Read a frame** with `fits.getdata("light-01.fits")`, which gives the numbers of its image:
  [FITS files](../reference/data-files.md#fits-files).
- **Take the darks with the exposure time and the temperature of the lights.** The flats here have
  hot pixels as strong as the lights, which is why one `dark` serves both. Yours need darks of
  their own exposure.
- **Large frames by the dozen do not fit in memory.** `stack` takes paths of files too: [Frames
  from files](../reference/image-stacking.md#frames-from-files).
- **A color camera** has its filters on the pixels. [Drizzle](../reference/image-drizzle.md) puts
  its raw frames together color by color.
- **A nebula that fills much of the frame** looks like a gradient to step 4, which would take part
  of it away. Set it to NaN in a copy and fit the surface to that, or give `fit_background` places
  where you see only sky: [The sky under a picture](../reference/image-background.md).
- **Keep the stack before step 5** for measurements. A stretched picture is only for looking at.

## Where to go next

- [The sky under a picture](../reference/image-background.md) is the reference of steps 4 and 5.
- [Calibrated frames, crowded stars and spectra](astronomy-calibration.md) calibrates a frame with
  an error for each pixel.
- [Pictures and windows](pictures-and-windows.md) goes on from the PNG: words, cuts and sizes.
