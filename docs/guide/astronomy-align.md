# Line up and stack a night's frames

A telescope drifts between exposures, and one on a German mount turns its camera half round when it
crosses the meridian. Before a night's frames can be added, each must be moved onto the first. This
page draws 13 frames, some half a turn apart, one of another field and one that a satellite crosses,
and then does the whole chain: it finds the stars, matches them, moves each frame once and stacks
them without the satellite. It takes about ten
minutes, and [Photometry with Photutils-Baryon](astronomy-photometry.md) is a good page to read
first.

## The program

File `align/main.byn`:

```python
from math import exp

from astrobaryon.stats import SigmaClip, mad_std
from images.stacking import stack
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
    frames = [first.copy()]
    for number in range(2, 14):
        # The mount turns the camera half round after frame 7. Frame 4 shows another field, by
        # mistake, and a satellite crosses frame 9.
        turn = 0.1 * f64(number) + (178.0 if number > 7 else 0.0)
        shift = Transform.shift(12.0 * draw.uniform() - 6.0, 12.0 * draw.uniform() - 6.0)
        drift = Transform.rotation(turn, center=(299.5, 199.5)).then(shift)
        sky = drift.apply(elsewhere) if number == 4 else drift.apply(places)
        frame = drawn(sky, heights, number)
        if number == 9:
            frame[220:223, :] = frame[220:223, :] + 600.0
        others = found(frame)
        try:
            match = match_stars(others, ones, Motion.RIGID)
            x, y = drift.then(match.transform).apply(299.5, 199.5)
            print(f"frame {number}: {len(match.old)} stars, the middle is at {x:.2f}, {y:.2f}")
            frames.append(
                resample(frame, match.transform, kernel=Kernel.LANCZOS, clamp=Clamp.BELOW)
            )
        except ValueError as error:
            print(f"frame {number} is left out: {error.message}")

    plain = stack(frames)
    clean = stack(frames, clip=SigmaClip(3.0))
    print(f"frames at the middle and in the corner: {plain.used[200, 300]}, {plain.used[0, 0]}")
    print(f"noise: {mad_std(first):.2f} in one frame, {mad_std(clean.image):.2f} in the stack")
    trail = f"{plain.image[177:180, :].mean():.1f}"
    print(f"sky on the trail: {trail} in a plain mean, {clean.image[177:180, :].mean():.1f} here")
```

```text
$ baryon run align
frame 2: 40 stars, the middle is at 299.51, 199.50
frame 3: 40 stars, the middle is at 299.51, 199.50
frame 4 is left out: the frames do not match: at best 5 of 39 stars agree, which chance explains
frame 5: 40 stars, the middle is at 299.50, 199.50
frame 6: 40 stars, the middle is at 299.51, 199.50
frame 7: 40 stars, the middle is at 299.50, 199.50
frame 8: 40 stars, the middle is at 299.51, 199.49
frame 9: 40 stars, the middle is at 299.51, 199.49
frame 10: 40 stars, the middle is at 299.51, 199.50
frame 11: 40 stars, the middle is at 299.51, 199.50
frame 12: 40 stars, the middle is at 299.50, 199.51
frame 13: 40 stars, the middle is at 299.51, 199.50
frames at the middle and in the corner: 12, 1
noise: 4.03 in one frame, 1.07 in the stack
sky on the trail: 113.6 in a plain mean, 100.1 here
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
4. **Stacks** them with `stack`. A place a frame does not reach is NaN there and does not count, so the
   frames that do reach a pixel make it, and `used` says how many they are. The corners have fewer
   frames than the middle, and more noise.
5. **Throws the satellite out** with `clip=SigmaClip(3.0)`: at each pixel, the values more than 3 standard
   deviations from the others go, until none is left. A plain mean keeps a twelfth of the trail.
   **With fewer than 10 frames use `SigmaClip(5.0, stdfunc="mad_std")`:**
   [so few cannot show what is far off](../reference/images-stacking.md#throwing-out-what-is-far-off)
   by their standard deviation.

**Frames that do not match raise `ValueError`**, and the program leaves such a frame out and says so.
That happens when they show different fields. It can also happen to good frames with only 3 stars in
common: three stars of two unrelated fields often lie alike by accident, and a match that chance could
explain is refused. Lower the finder's threshold to have more stars.
[Stars without a first guess](../reference/images-transforms.md#stars-without-a-first-guess) tells
what to change when frames that do overlap are refused.

**Twelve frames have a quarter of the noise,** a little less than one over the square root of 12,
because moving a frame smooths its noise too.

**A night of large frames does not fit in memory.** Save each moved frame with `moved.save(path)` as a
`.npy` file and give `stack` the list of paths. It reads some rows of every file at a time:
[Frames from files](../reference/images-stacking.md#frames-from-files) has what that costs.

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
- [Stacking frames](../reference/images-stacking.md) has frames of other exposures or another sky,
  weights and medians.
- [Calibrated frames, crowded stars and spectra](astronomy-calibration.md) turns a raw frame into
  light first, which should be done before moving it.
