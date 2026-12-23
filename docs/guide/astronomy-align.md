# Line up two frames of the same stars

A telescope drifts between exposures, so the second frame of a field is shifted and turned a little.
Before the two can be added or compared, the second must be moved onto the first. This page draws
two such frames, finds their stars, works out the move and makes it once. It takes about ten
minutes, and [Photometry with Photutils-Baryon](astronomy-photometry.md) is a good page to read
first.

## The program

File `align/main.byn`:

```python
from math import exp, isnan, sqrt

from images.transforms import Clamp, Kernel, Motion, Transform, resample
from photutils.datasets import make_noise_image
from photutils.detection import DAOStarFinder
from random import Philox


def drawn(
    places: Array[f64, 2], heights: Array[f64, 1], seed: int
) -> Raises[Array[f64, 2], ValueError]:
    """A frame with a star at each of `places`, a sky of 100 and its noise."""
    frame = make_noise_image((400, 600), mean=100.0, stddev=4.0, seed=seed)
    for i in range(len(heights)):
        x = places[i, 0]
        y = places[i, 1]
        for row in range(max(int(y) - 9, 0), min(int(y) + 10, 400)):
            for column in range(max(int(x) - 9, 0), min(int(x) + 10, 600)):
                away = (f64(column) - x) ** 2 + (f64(row) - y) ** 2
                frame[row, column] += heights[i] * exp(-away / 3.2)
    return frame


def found(frame: Array[f64, 2]) -> Raises[Array[f64, 2], RuntimeError | ValueError]:
    """The places of the stars in `frame`, the brightest first."""
    stars = DAOStarFinder(40.0, 3.0)(frame - 100.0)
    if stars is None:
        raise ValueError("no stars")
    order = (-stars.flux).argsort()
    out: Array[f64, 2] = Array.zeros((len(order), 2))
    for i in range(len(order)):
        out[i, 0] = stars.x_centroid[order[i]]
        out[i, 1] = stars.y_centroid[order[i]]
    return out


def paired(first: Array[f64, 2], second: Array[f64, 2]) -> tuple[Array[f64, 2], Array[f64, 2]]:
    """The stars that are in both lists. The brightest star says how far the frame moved, and then
    each star is paired with the one within 5 pixels of where it should be."""
    right = second[0, 0] - first[0, 0]
    down = second[0, 1] - first[0, 1]
    ones: list[tuple[int, int]] = []
    for i in range(first.shape[0]):
        for j in range(second.shape[0]):
            x = second[j, 0] - first[i, 0] - right
            y = second[j, 1] - first[i, 1] - down
            if x * x + y * y < 25.0:
                ones.append((i, j))
    old: Array[f64, 2] = Array.zeros((len(ones), 2))
    new: Array[f64, 2] = Array.zeros((len(ones), 2))
    for k, (i, j) in enumerate(ones):
        old[k, :] = second[j, :]
        new[k, :] = first[i, :]
    return (old, new)


def main() -> Raises[None, RuntimeError | ValueError]:
    draw = Philox(4)
    places: Array[f64, 2] = Array.zeros((40, 2))
    heights: Array[f64, 1] = Array.zeros(40)
    for i in range(40):
        places[i, 0] = 20.0 + 560.0 * draw.uniform()
        places[i, 1] = 20.0 + 360.0 * draw.uniform()
        heights[i] = 100.0 + 2000.0 * draw.uniform() ** 4
    drift = Transform.rotation(0.4, center=(299.5, 199.5)).then(Transform.shift(7.3, -4.6))
    first = drawn(places, heights, 1)
    second = drawn(drift.apply(places), heights, 2)

    old, new = paired(found(first), found(second))
    move = Transform.from_points(old, new, Motion.RIGID)
    left = move.apply(old) - new
    print(f"{old.shape[0]} stars in both frames")
    print(f"left over: {sqrt((left**2).sum() / f64(old.shape[0])):.3f} pixels")
    x, y = drift.then(move).apply(299.5, 199.5)
    print(f"the middle comes back to {x:.3f}, {y:.3f}")

    aligned = resample(second, move, kernel=Kernel.LANCZOS, clamp=Clamp.BELOW)
    stack = 0.5 * (first + aligned)
    empty = 0
    for value in aligned[200, :]:
        empty += int(isnan(value))
    print(f"the second frame does not reach {empty} pixels of row 200")
    brightest = heights.argmax()
    column = int(round(places[brightest, 0]))
    row = int(round(places[brightest, 1]))
    one = first[row, column]
    print(f"the brightest star: {one:.0f} in one frame, {stack[row, column]:.0f} in the stack")
```

```text
$ baryon run align
39 stars in both frames
left over: 0.067 pixels
the middle comes back to 299.501, 199.503
the second frame does not reach 7 pixels of row 200
the brightest star: 2036 in one frame, 2039 in the stack
```

## What it does

1. **Finds the stars** in each frame with `DAOStarFinder`, brightest first.
2. **Pairs them.** The brightest star of both lists gives the shift to within a few pixels, and each
   other star is then the nearest one to where the shift puts it. That is enough for frames of one
   night. It fails when the frame turned by several degrees, or when the brightest star is in one
   frame only.
3. **Finds the move** with `Transform.from_points`. `Motion.RIGID` is a shift and a turn, all that a
   drift does. Every star helps: each is measured to about 0.05 pixels, and the middle of the frame
   comes back to within 0.003.
4. **Moves the second frame once**, with `Kernel.LANCZOS`, which keeps stars sharp, and
   `Clamp.BELOW`, which removes the dark ring it leaves round bright ones.
   [Which kernel](../reference/images-transforms.md#which-kernel) has the measurements behind that
   choice.

**Look at what is left over.** `move.apply(old) - new` is how far each star ends from its partner.
One far larger than the others is a wrong pair: leave it out and fit again, since every pair counts
the same.

**A place the second frame does not reach is NaN**, and stays NaN in the sum, so a stack never holds
half a measurement without saying so.

**Measure brightness on the frames as they were taken** when you need the error: a moved frame's
noise is smoother than it was, and looks smaller than it is.

## Other moves

| The two frames | `Motion` |
| --- | --- |
| Differ by a shift only | `SHIFT` |
| Come from one camera | `RIGID` |
| Come from two telescopes | `SIMILAR`, and `conserve_flux=True` in `resample` to keep the stars' sums |
| Come from optics that stretch one way | `AFFINE` |

When a frame has a [world coordinate system](../reference/astrobaryon-wcs.md), its header already says
where each pixel is on the sky, and stars can be paired by that.

## Where to go next

- [Moving pictures](../reference/images-transforms.md) is the reference: every transform and kernel,
  and what they do to NaN, flux and noise.
- [Calibrated frames, crowded stars and spectra](astronomy-calibration.md) turns a raw frame into
  light first, which should be done before moving it.
