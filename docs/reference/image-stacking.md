# Stacking frames: `images.stacking`

`images.stacking` makes one deep frame of many of the same field, and leaves out the satellites,
aeroplanes and cosmic rays that cross some of them.

| Name | What it is |
| --- | --- |
| [`stack(frames, method=Method.MEAN, *, clip=None, weights=None, scales=None, offsets=None)`](#stacking) | One frame of many, and how many values each pixel has |
| [`stack(paths, ..., memory=268435456)`](#frames-from-files) | The same for files, a part at a time |
| [`match_levels(frames, stars=None, *, radius=12.0, saturated=inf, reference=0)`](#frames-that-differ) | The scales, offsets and weights of the frames, worked out from them |
| [`drizzle(frames, transforms, *, scale=2.0, pixfrac=1.0, ...)`](image-drizzle.md) | One frame of many on a finer grid, on [a page of its own](image-drizzle.md) |
| [`Method`](#mean-or-median) | `MEAN` or `MEDIAN` |
| [`WinsorizedClip(sigma=4.0, *, sigma_lower=None, sigma_upper=None)`](#throwing-out-what-is-far-off) | Throws out values far from a centre that they hardly change |
| [`DriftClip(sigma=4.0, *, sigma_lower=None, sigma_upper=None)`](#a-sky-that-changes) | Throws out values far from a line through the night |
| [`LinearFitClip(sigma_lower=5.0, sigma_upper=4.0)`](#how-the-rules-work) | Throws out values far from a line through the sorted values |
| [`fit_background(image, ...)`, `auto_midtones(image, ...)`, `Midtones`](image-background.md) | The sky under a frame, to take its gradient away, and the stretch that makes a picture of it, on [a page of their own](image-background.md) |
| `Clip` | Any of the rules: `SigmaClip`, `WinsorizedClip`, `DriftClip` or `LinearFitClip`. A function that gives a rule or none returns `Clip \| None` |

## Stacking

Line the frames up first, with [`images.transforms`](image-transforms.md). `stack` then takes a list
of arrays of `f64` or `f32`, all of one shape. This one stacks 15 frames of noise, one of which a
satellite crosses, with and without [`SigmaClip`](astrobaryon-stats.md):

```python
from astrobaryon.stats import SigmaClip, mad_std
from images.stacking import stack
from photutils.datasets import make_noise_image


def main() -> Raises[None, ValueError]:
    frames: list[Array[f64, 2]] = []
    for i in range(15):
        frames.append(make_noise_image((60, 80), mean=100.0, stddev=4.0, seed=i))
    frames[4][30, :] = 900.0

    plain = stack(frames)
    clipped = stack(frames, clip=SigmaClip(3.0))
    print(f"on the trail: {plain.image[30, :].mean():.1f} and {clipped.image[30, :].mean():.1f}")
    print(f"values used there: {clipped.used[30, 40]} of {len(frames)}")
    print(f"noise: {mad_std(frames[0]):.2f} in a frame, {mad_std(clipped.image):.2f} in the stack")
```

It prints:

```text
on the trail: 153.3 and 99.9
values used there: 14 of 15
noise: 4.05 in a frame, 1.07 in the stack
```

The result has two fields:

| Field | What it is |
| --- | --- |
| `image` | The stack, an `Array[f64, 2]`, NaN where no frame has a value |
| `used` | How many frames' values each pixel was made from, an `Array[i32, 2]` |

**A value that is not finite does not count.** `resample` gives NaN where a moved frame does not
reach, so the frames that do reach a pixel make it, and `used` says how many they are. The noise of a
pixel falls with the square root of that number. To leave out a bad pixel of the camera, set it to NaN
before moving the frame.

## Frames from files

A hundred frames of 4096 by 4096 take 13 GB as `f64`. Given a list of paths, `stack` reads some rows of
every file, stacks them, and goes on with the next rows. This program writes its frames first:

```python
from astrobaryon.stats import SigmaClip
from images.stacking import stack
from photutils.datasets import make_noise_image


def main() -> Raises[None, OSError | ValueError]:
    paths: list[str] = []
    for i in range(12):
        frame = make_noise_image((60, 80), mean=100.0, stddev=4.0, seed=i)
        Array.save(f"frame{i}.npy", frame)
        paths.append(f"frame{i}.npy")
    found = stack(paths, clip=SigmaClip(3.0), memory=100_000)
    print(f"{found.image.mean():.2f} from {found.used[0, 0]} frames")
```

It prints:

```text
100.00 from 12 frames
```

- **`memory` is how many bytes of the frames are held at once,** 256 MiB unless given. The stack itself
  takes 12 bytes a pixel more. The result has the same bits whatever `memory` is.
- **A `.npy` file** may hold any whole numbers or floats of 8 to 64 bits, in rows, as `Array.save` and
  `numpy.save` write them.
- **Of a FITS file** `stack` takes the first image, applies `BSCALE` and `BZERO` in `f64`, and takes `BLANK`
  as missing.
- **A tile-compressed FITS file,** as survey archives serve (`.fits.fz`), is decoded some tiles at a time,
  with any codec that [`fits.getdata`](fits-compressed.md) reads: `RICE_1`, `GZIP_1`, `GZIP_2`, `PLIO_1`,
  `HCOMPRESS_1` and `NOCOMPRESS`. Tiles are one row tall unless the file's maker chose otherwise. Where
  they are taller than the rows that fit in `memory`, each is decoded several times: give more `memory`.
- **Files must hold aligned frames.** Save what `resample` gives, and give `stack` those paths.

## Throwing out what is far off

`clip` is a rule for which of a pixel's values are too far from the rest. **With no `clip`, nothing is
thrown out.**

| Rule | How far a value is measured from | Use it for |
| --- | --- | --- |
| `WinsorizedClip()` | A mean and a spread that values far off hardly change | 8 frames or more |
| `SigmaClip(5.0, stdfunc="mad_std")` | The median, by the median absolute deviation | 3 to 7 frames |
| `DriftClip()` | A straight line through the values in the order of the frames | 8 frames or more, in the order they were taken, under a sky that changes |
| `SigmaClip(3.0)` | The median, by the standard deviation | The numbers of AstroPy and ccdproc, 12 frames or more |
| `LinearFitClip()` | A straight line through the values sorted by size | Doing as another program's linear-fit clipping does |

Each takes `sigma_lower` and `sigma_upper` for a bound of its own on one side. `SigmaClip` is that of
[`astrobaryon.stats`](astrobaryon-stats.md), without its `grow`: that clips the values beside a
clipped one too, which here would be those of other frames, so `stack` raises `ValueError` for it.
The others are of `images.stacking` and raise `ValueError` for a bound that is not above 0. Theirs is
4 spreads unless given, and 5 below the line for `LinearFitClip`.

**A few frames need another spread than the standard deviation.** One value far off widens the standard
deviation it is measured by. Among n values one that is far off lies n / √(n - 1) standard deviations from
their median, however far off it is, so `SigmaClip(3.0)` removes no trail from 7 frames or fewer.

This was measured on frames of noise. A bright trail, 200 times the noise, crosses one of them, or two
at the same place. A faint one, 10 times the noise, crosses one, and the table says how much of it stays
in the stack. The last two columns are of the pixels without a trail: how many good values go, and how
much noise is left against the plain mean.

| Frames | `clip` | Bright trail | Two bright trails | Faint trail left | Good values lost | Noise left |
| --- | --- | --- | --- | --- | --- | --- |
| 5 | `SigmaClip(5.0, stdfunc="mad_std")` | removed | removed | 15% | 3.6% | 1.07 |
| 5 | `WinsorizedClip()` | removed | stays | 65% | 0.1% | 1.00 |
| 5 | `DriftClip()` | removed | stays | 24% | 7.6% | 1.09 |
| 5 | `LinearFitClip()` | stays | stays | 100% | none | 1.00 |
| 5 | `SigmaClip(3.0)` | stays | stays | 100% | none | 1.00 |
| 8 | `SigmaClip(5.0, stdfunc="mad_std")` | removed | removed | 4% | 1.0% | 1.03 |
| 8 | `WinsorizedClip()` | removed | removed | 2% | 0.2% | 1.01 |
| 8 | `DriftClip()` | removed | removed | 2% | 2.0% | 1.04 |
| 8 | `LinearFitClip()` | removed | stays | none | 0.5% | 1.02 |
| 8 | `SigmaClip(3.0)` | removed | stays | 95% | none | 1.00 |
| 15 | `SigmaClip(5.0, stdfunc="mad_std")` | removed | removed | 1% | 0.3% | 1.01 |
| 15 | `WinsorizedClip()` | removed | removed | none | 0.1% | 1.00 |
| 15 | `DriftClip()` | removed | removed | none | 0.8% | 1.02 |
| 15 | `LinearFitClip()` | removed | removed | none | 1.3% | 1.04 |
| 15 | `SigmaClip(3.0)` | removed | stays | none | 0.1% | 1.01 |
| 30 | `WinsorizedClip()` | removed | removed | none | under 0.1% | 1.00 |
| 30 | `DriftClip()` | removed | removed | none | 0.2% | 1.01 |
| 30 | `LinearFitClip()` | removed | removed | none | 2.5% | 1.08 |
| 30 | `SigmaClip(3.0)` | removed | removed | none | 0.2% | 1.01 |

- **With 3 or 4 frames** only `SigmaClip(5.0, stdfunc="mad_std")` is of use. It loses 7% and 3% of the
  good values. `DriftClip` and `LinearFitClip` throw out nothing from 3 values or fewer.
- **With 2** nothing can say which of the two is wrong.
- **With 100** `LinearFitClip()` loses 5.6% of the good values and leaves 1.19 times the noise. Sorted values
  of plain noise lie on a curve that bends away from a line at both ends, more so the more there are.
- **In a dark sky of whole numbers,** where most frames hold the same number at a pixel, the spread is
  0 or shrinks to it, and the rules that values far off hardly change may keep that number alone.

### A sky that changes

Moonlight, or a town's glow as the field sinks towards it, brightens one side of the frames through
the night. A faint trail then hides among the values of brighter and darker frames. `DriftClip`
follows the change:

```python
from images.stacking import DriftClip, WinsorizedClip, stack
from photutils.datasets import make_noise_image


def main() -> Raises[None, ValueError]:
    frames: list[Array[f64, 2]] = []
    for i in range(15):
        # The sky brightens by 3 from each frame to the next, against a noise of 4.
        frames.append(make_noise_image((60, 80), mean=100.0 + 3.0 * f64(i), stddev=4.0, seed=i))
    frames[7][30, :] += 40.0

    one = stack(frames, clip=WinsorizedClip())
    drift = stack(frames, clip=DriftClip())
    print(f"sky: {one.image[:30, :].mean():.1f}")
    print(f"on the trail: {one.image[30, :].mean():.1f} and {drift.image[30, :].mean():.1f}")
```

It prints:

```text
sky: 121.0
on the trail: 123.6 and 120.9
```

- **Give the frames in the order they were taken,** evenly spaced: the line is over their numbers.
- **Level the frames first,** with [`offsets`](#frames-that-differ), as far as one number for each frame
  can. A pixel that loses a value of the first or the last frames has the mean of a slightly other sky
  than its neighbours. Under a sky that changes by 10 times the noise over 15 frames, such a pixel is
  off by a third of the noise of one frame.
- **Under a steady sky** `WinsorizedClip` is better: it loses fewer good values and is faster.

### How the rules work

`WinsorizedClip` starts from the median and the median absolute deviation. It pulls every value
further than 1.5 spreads in to that distance, takes the mean of the result and 1.134 times its standard
deviation as the new centre and spread, and repeats that until the spread changes by less than one part
in 10,000. Then the values further than `sigma` spreads go, once. This is the robust mean of the Royal
Society of Chemistry's Analytical Methods Committee (*Robust statistics: a method of coping with
outliers*, Technical Brief 6, 2001) after Huber (*Robust Statistics*, 1981).

`DriftClip` finds the line with the least sum of absolute deviations (Karst, *Linear Curve Fitting
Using Least Deviations*, 1958; Bloomfield and Steiger, *Least Absolute Deviations*, 1983). As in
Rousseeuw and Leroy's reweighted fit (*Robust Regression and Outlier Detection*, 1987), the values
within 2.5 robust spreads of it make a least-squares line, whose standard error is the spread. Then the
values further than `sigma` spreads from that line go.

`LinearFitClip` sorts the values, finds the line of the same kind through them, one place apart, and
throws out those too far from it. Then it fits the rest again, until all stay. The spread is the mean
absolute deviation times √(π / 2), its ratio to the standard deviation in normal noise (Geary, *The
Ratio of the Mean Deviation to the Standard Deviation as a Test of Normality*, 1935).

Other programs have rules named Winsorized and linear-fit clipping. [One manual](https://www.deepskycolors.com/astro/docs/tools/DSPX/dscp/Integration/Integration.html)
says that linear-fit clipping fits a line to the sorted stack, with bounds of 5 and 4, and this one does. None
of those read says how the spread is found, so expect other numbers than theirs.

## Mean or median

`Method.MEAN` has the least noise. `Method.MEDIAN` needs no `clip`, and has 10 to
23% more noise, as if up to a third of the frames were missing. So clip and take the mean when there are frames
enough.

## Frames that differ

Values are compared across frames, so frames must agree on the sky before anything is thrown out.
`match_levels` works out how they differ. Here cloud takes two thirds of the light of half the frames,
and the sky brightens:

```python
from images.stacking import WinsorizedClip, match_levels, stack
from photutils.datasets import make_noise_image


def main() -> Raises[None, ValueError]:
    stars = Array([[40.0, 45.0], [110.0, 60.0], [160.0, 40.0], [60.0, 120.0], [150.0, 130.0]])
    frames: list[Array[f64, 2]] = []
    for k in range(12):
        # Cloud takes up to two thirds of the light, and the sky brightens towards dawn.
        clear = 1.0 if k < 6 else 0.33
        frame = make_noise_image((180, 200), mean=100.0 + 10.0 * f64(k), stddev=5.0, seed=k)
        for i in range(5):
            for row in range(180):
                for column in range(200):
                    across = f64(column) - stars[i, 0]
                    along = f64(row) - stars[i, 1]
                    far = 1.0 + (across * across + along * along) / 9.0
                    frame[row, column] += clear * 800.0 * f64(i + 1) / (far * far * far)
        frames.append(frame)

    found = match_levels(frames, stars)
    for k in [0, 5, 6, 11]:
        print(
            f"frame {k}: scale {found.scales[k]:.2f}, offset {found.offsets[k]:.0f}, "
            f"weight {found.weights[k]:.2f}"
        )

    plain = stack(frames)
    good = stack(
        frames, clip=WinsorizedClip(), scales=found.scales, offsets=found.offsets,
        weights=found.weights,
    )
    for name, image in [("plain", plain.image.copy()), ("levelled", good.image.copy())]:
        noise = image[80:100, :60].std()
        light = image[40, 160] - image[80:100, :60].mean()
        print(f"{name}: a star's peak is {light / noise:.0f} times the noise")
```

It prints:

```text
frame 0: scale 1.00, offset 0, weight 0.73
frame 5: scale 1.01, offset -51, weight 0.78
frame 6: scale 3.05, offset -388, weight 0.11
frame 11: scale 3.04, offset -537, weight 0.10
plain: a star's peak is 1122 times the noise
levelled: a star's peak is 1241 times the noise
```

**`stars`** has the x and the y of some tens of bright stars, the same for all frames, since they are
aligned: those that [`DAOStarFinder`](photutils-detection.md) found in the reference will do. Without them every
scale is 1, which is right only for frames of one exposure under a clear sky.

| Field | What it is |
| --- | --- |
| `scales` | What each frame is multiplied by, to have stars as bright as those of frame `reference` |
| `offsets` | What is then added, to have the same sky |
| `weights` | One over the square of the noise, the best frame's as 1 |
| `noise` | The noise of a pixel once scaled. A frame with several times the others' can be left out |

- **`radius`** is that of the circle whose light is a star's, in pixels. Make it 3 times the width of
  the stars at half their height, in the worst frame. With seeing from 3 to 6 pixels, a radius of 8 gave
  scales up to 13% off, 12 up to 4%, and 18 up to 3%. The sky around, up to twice as far, must be in the
  frame.
- **`saturated`** leaves out stars with a pixel that high in either frame. Give the level where the
  camera stops counting. A few variable or saturated stars do no harm: the scale is a median.
- **Of a sky that differs from side to side** only the middle is matched. See
  [`DriftClip`](#a-sky-that-changes).
- **The noise is that of the frame before it was moved.** Moving a frame smooths the noise of its pixels,
  so `mad_std` makes a frame moved by half a pixel look better than it is. `match_levels` measures blocks of 8 by 8
  pixels, which moving hardly changes. On 512 by 512 pixels with 40 stars it was 5% too low to 16% too high.
- **For faint stars** the best weight also falls with the square of their width: divide the weights by it when the
  seeing changed much.
- **Paths** can be given instead of arrays. One frame is in memory at a time. Ten frames of 4096 by 4096 take
  1.2 s from files and 0.5 s from arrays, on 4 cores.

The scale is the median of the stars' ratios of light, as in differential photometry (Honeycutt, *CCD
Ensemble Photometry on an Inhomogeneous Set of Exposures*, 1992), weighted by the square root of the light. The
offset is the median of the differences of the pixels. The noise is measured as DER_SNR does (Stoehr and
others, 2008), from how far a value is from the mean of its neighbours.

The numbers can also be worked out by hand. Each
frame's values are multiplied by its number in `scales`, and its number in `offsets` is then added:

- **Another exposure time or a thinner cloud:** `scales`, one over how bright the same stars are.
- **A brighter sky:** `offsets`, the first frame's sky less this frame's, after its scale.
- **Worse frames:** `weights`, for the mean only. One over the square of the noise, after the
  scale, gives the least noise in the stack. Weights do not change what is thrown out, and a frame
  of weight 0 is not counted in `used`.

## Errors

`ValueError` says what is wrong: no frames, frames of two shapes, `weights`, `scales` or `offsets` of
another length or not finite, a weight below 0 or none above it, weights for the median, and `memory`
of 0 or less. `match_levels` raises it for a frame that shares no star that can be measured, or no
pixel, with the reference, for one without noise, and for stars, a radius or a reference that make
no sense. A stack of files also raises `OSError`: for a file that is missing or cut short, and for
one that does not hold one frame that can be read by rows.

## Coming from ccdproc

| ccdproc | Here |
| --- | --- |
| `Combiner(frames).average_combine()` | `stack(frames)` |
| `Combiner(frames).median_combine()` | `stack(frames, Method.MEDIAN)` |
| `combiner.sigma_clipping(low_thresh=3, high_thresh=3, func="median")` | `clip=SigmaClip(3.0, maxiters=1)`; ccdproc makes one pass, and `SigmaClip` 5 unless told |
| `combine(paths, mem_limit=...)` | `stack(paths, memory=...)` |
| `combiner.weights`, `combiner.scaling` | `weights`, `scales`, which `match_levels` works out |

ccdproc ignores weights in a median, where `stack` raises an error. ccdproc's own functions, for
frames with units, uncertainties and masks, are in [`ccdproc`](ccdproc.md#combining-frames).

## Cost

The rows are shared out between the cores. For 15 frames of 1024 by 1024 `f32` numbers:

| Stack | 4 cores | 1 core | Reference, on one core |
| --- | --- | --- | --- |
| Mean | 0.02 s | 0.12 s | 0.4 s, ccdproc |
| Median | 0.10 s | 0.41 s | 2.4 to 2.9 s, ccdproc |
| `SigmaClip(3.0)`, weighted mean | 0.17 s | 0.62 s | 0.8 s, AstroPy and NumPy |
| `SigmaClip(3.0, stdfunc="mad_std")`, median | 0.34 s | 1.2 s | 2.1 s, AstroPy and NumPy |
| `WinsorizedClip()`, mean | 0.29 s | 1.1 s | |
| `DriftClip()`, mean | 0.54 s | 2.0 s | |
| `LinearFitClip()`, mean | 0.63 s | 2.8 s | |

For 100 such frames on 4 cores `SigmaClip(3.0)` takes 0.9 s, `WinsorizedClip()` 1.5 s,
`DriftClip()` 3.8 s and `LinearFitClip()` 9.6 s.

From FITS files of 4096 by 4096 16-bit numbers, already in the computer's file cache, with 256 MiB for the
frames:

| Stack | 4 cores | 1 core | Most memory | Reference |
| --- | --- | --- | --- | --- |
| Mean of 10 | 0.6 s | 1.5 s | 457 MiB | 12.4 s and 535 MiB, ccdproc's `combine` |
| Mean of 100, 3.4 GB | 4.1 s | | 451 MiB | |
| Mean of 100 with `SigmaClip(3.0)` | 15 s | | | |
| Mean of 10, `RICE_1` | 1.2 s | 3.1 s | 524 MiB | 2.1 s for AstroPy to read them, one core |
| Mean of 100, `RICE_1`, 1.5 GB | 8.8 s | | 456 MiB | |
| Mean of 100 with `SigmaClip(3.0)`, `RICE_1` | 16 s | | | |

A disk that is slower than that decides the time instead.

## How it is checked

`crates/driver/tests/build/image_stacking.rs` makes 60 stacks of 13 frames with outliers and holes, by
five ways of clipping, of `f64` and `f32`, with and without weights, scales and offsets. Every pixel has
the bits of AstroPy's `sigma_clip(axis=0)` followed by the mean or median that ccdproc 2.5.1 takes.
The same stack from files has the bits of the stack from arrays with room for one row, a few or all.
Files of each kind of number and of each codec, written by AstroPy and NumPy, are read as those two read them.
`WinsorizedClip`, `DriftClip` and `LinearFitClip` keep the values that the same methods written in NumPy keep, in 16
stacks each of 1 to 40 frames, and `WinsorizedClip` gives the Technical Brief's worked example.
`match_levels` gives the numbers of the same methods written in NumPy to 1 part in 10^11, on frames with a
variable star, a saturated one and missing pixels.
That one value of a few can only be so many standard deviations off was shown by Thompson (*On a
Criterion for the Rejection of Observations*, 1935).
