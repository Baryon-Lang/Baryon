# Line up and stack a night's frames

A telescope drifts between exposures, and one on a German mount turns its camera half round when it
crosses the meridian. Before a night's frames can be added, each must be moved onto the first. This
page draws five frames, some half a turn apart and one of another field, and then does the whole
chain: it finds the stars, matches them, moves each frame once and stacks them. It takes about ten
minutes, and [Photometry with Photutils-Baryon](astronomy-photometry.md) is a good page to read
first.

## The program

File `align/main.byn`:

```python
from math import exp, isnan

from astrobaryon.stats import mad_std
from images.transforms import Clamp, Kernel, Motion, Transform, match_stars, resample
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


def field(draw: InOut[Philox]) -> Array[f64, 2]:
    """The places of 40 stars."""
    places: Array[f64, 2] = Array.zeros((40, 2))
    for i in range(40):
        places[i, 0] = 20.0 + 560.0 * draw.uniform()
        places[i, 1] = 20.0 + 360.0 * draw.uniform()
    return places


def main() -> Raises[None, RuntimeError | ValueError]:
    draw = Philox(4)
    places = field(draw)
    elsewhere = field(draw)
    heights: Array[f64, 1] = Array.zeros(40)
    for i in range(40):
        heights[i] = 100.0 + 2000.0 * draw.uniform() ** 4

    first = drawn(places, heights, 1)
    ones = found(first)
    total = first.copy()  # the sum of the frames
    frames: Array[f64, 2] = Array.fill((400, 600), 1.0)  # how many of them reach each pixel
    # The turn and the shift of frames 2 to 5. Frame 4 shows another field, by mistake.
    for number, (turn, right) in enumerate([(0.4, 7.3), (178.0, -4.6), (178.1, 1.7), (178.3, 5.1)]):
        drift = Transform.rotation(turn, center=(299.5, 199.5)).then(Transform.shift(right, 2.4))
        sky = drift.apply(elsewhere) if number == 2 else drift.apply(places)
        frame = drawn(sky, heights, number + 2)
        others = found(frame)
        try:
            match = match_stars(others, ones, Motion.RIGID)
            x, y = drift.then(match.transform).apply(299.5, 199.5)
            print(f"frame {number + 2}: {len(match.old)} stars, the middle is at {x:.2f}, {y:.2f}")
            moved = resample(frame, match.transform, kernel=Kernel.LANCZOS, clamp=Clamp.BELOW)
            for row in range(400):
                for column in range(600):
                    if not isnan(moved[row, column]):
                        total[row, column] += moved[row, column]
                        frames[row, column] += 1.0
        except ValueError as error:
            print(f"frame {number + 2} is left out: {error.message}")
    stack = total / frames

    print(f"frames at the middle and at the edge: {frames[200, 300]:.0f}, {frames[200, 0]:.0f}")
    print(f"noise: {mad_std(first):.2f} in one frame, {mad_std(stack):.2f} in the stack")
```

```text
$ baryon run align
frame 2: 40 stars, the middle is at 299.51, 199.50
frame 3: 40 stars, the middle is at 299.51, 199.50
frame 4 is left out: the frames do not match: at best 5 of 39 stars agree, which chance explains
frame 5: 40 stars, the middle is at 299.51, 199.50
frames at the middle and at the edge: 4, 3
noise: 4.03 in one frame, 1.88 in the stack
```

## What it does

1. **Finds the stars** in each frame with `DAOStarFinder`, brightest first.
2. **Matches them** with those of the first frame. `match_stars` is not told how the frames differ. It
   looks for three stars of one frame that lie as three of the other do, and checks the move they
   give on all the stars. The brightest star may be missing from either frame, and some detections
   may be no stars. `Motion.RIGID` allows a shift and a turn, all that one camera on one telescope
   does.
3. **Moves the frame once** by `match.transform`, with `Kernel.LANCZOS`, which keeps stars sharp, and
   `Clamp.BELOW`, which removes the dark ring it leaves round bright ones.
   [Which kernel](../reference/images-transforms.md#which-kernel) has the measurements behind that
   choice. The printed middle shows the match: each star is measured to about 0.05 pixels, and with
   all of them the middle of the frame comes back to within 0.01.
4. **Stacks** what each frame shows. A place a frame does not reach is NaN there, so the program
   counts for each pixel how many frames reach it, and divides by that. The edge has fewer frames
   than the middle, and more noise.

**Frames that do not match raise `ValueError`**, and the program leaves such a frame out and says so.
That happens when they show different fields. It can also happen to good frames with only 3 stars in
common: three stars of two unrelated fields often lie alike by accident, and a match that chance could
explain is refused. Lower the finder's threshold to have more stars.
[Stars without a first guess](../reference/images-transforms.md#stars-without-a-first-guess) tells
what to change when frames that do overlap are refused.

**Four frames halve the noise.** It falls a little more than that here, because moving a frame
smooths its noise too. An average keeps cosmic rays and satellites: where there are many frames, take
the median of each pixel, or clip the values far from it first.

**Measure brightness on the frames as they were taken** when you need the error: a moved frame's
noise is smoother than it was, and looks smaller than it is.

## Other moves

| The two frames | `Motion` |
| --- | --- |
| Differ by a shift only | `SHIFT` |
| Come from one camera | `RIGID` |
| Come from two telescopes | `SIMILAR`, the default of `match_stars`, and `conserve_flux=True` in `resample` to keep the stars' sums |
| Come from optics that stretch one way | `AFFINE` |

Frames of the Moon or a planet have no stars to match. `match_frames(first, frame)` finds their shift
by [all that they show](../reference/images-transforms.md#frames-without-stars).

When a frame has a [world coordinate system](../reference/astrobaryon-wcs.md), its header already says
where each pixel is on the sky, and stars can be paired by that.

## Where to go next

- [Moving pictures](../reference/images-transforms.md) is the reference: every transform and kernel,
  and what they do to NaN, flux and noise.
- [Calibrated frames, crowded stars and spectra](astronomy-calibration.md) turns a raw frame into
  light first, which should be done before moving it.
