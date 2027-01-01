# Reducing camera frames: `ccdproc`

`ccdproc` turns the raw frames of a telescope's camera into frames whose pixels measure light. It
has the names, the arguments and the numbers of the AstroPy project's
[ccdproc](https://ccdproc.readthedocs.io/) 2.5.1 (roadmap 4.2.15.8, [decision
0116](../decisions/0116-ccdproc.md)). For two whole reductions beside their Python versions, read
[Reducing a night of frames](ccd-reduction-guide.md).

| Name | What it does |
| --- | --- |
| [`subtract_overscan`](#one-step-at-a-time) | Subtracts the level that the camera's overscan shows, row by row |
| `trim_image` | Keeps a part of the frame |
| `subtract_bias`, `subtract_dark` | Subtract a combined bias, or a dark scaled to the exposure time |
| `gain_correct` | Turns counts into electrons |
| `flat_correct` | Divides by an evenly lit frame |
| `create_deviation` | Gives each pixel its uncertainty |
| [`ccd_process`](#all-steps-in-one-call) | All of these in one call |
| [`combine`](#combining-frames), `Combiner` | One frame of many, without the values far off |
| [`cosmicray_lacosmic`, `cosmicray_median`](#cosmic-rays) | Mark and replace the cosmic rays in one frame |
| [`ccdmask`](#bad-pixels) | Marks the bad pixels of the camera |

A frame is a [`CCDData`](astrobaryon-nddata.md#nddata-and-ccddata): pixels with a unit, and an
uncertainty, a mask, a world coordinate system and FITS cards if it has them. `ccd[:, 2055:]` names
a part of one ([Slices](astrobaryon-nddata.md#slices)). Every function returns a new frame and
leaves the one it is given alone.

## One step at a time

This frame has 100 columns of light at 500 counts over a bias of 1000, then 10 of overscan. The bias
drifts by a count from row to row:

```python
from astrobaryon import units as u
from astrobaryon.nddata import CCDData
import ccdproc


def main() -> Raises[None, ValueError | KeyError]:
    image: Array[f64, 2] = Array.zeros((50, 110))
    for row in range(50):
        for column in range(110):
            image[row, column] = 1000.0 + float(row) + (500.0 if column < 100 else 0.0)
    raw = CCDData(image, unit="adu")

    ccd = ccdproc.subtract_overscan(raw, overscan=raw[:, 100:], median=True)
    ccd = ccdproc.trim_image(ccd[:, :100])
    ccd = ccdproc.create_deviation(ccd, gain=1.5 * u.electron / u.adu, readnoise=5 * u.electron)
    ccd = ccdproc.gain_correct(ccd, 1.5 * u.electron / u.adu)
    print(ccd.shape, ccd.data[0, 0], ccd.data[49, 99], ccd.unit)
    match ccd.uncertainty:
        case None:
            print("no uncertainty")
        case error:
            print(f"{error.array[0, 0]:.4f}")
    done: str = ccd.meta["GAINCOR"]
    print(done)
```

```text
(50, 100) 750.0 750.0 electron
27.8388
ccd=<CCDData>, gain=1.5 electron / adu
```

- **The overscan** is a part of the frame, `overscan=raw[:, 100:]`, or the text a FITS header gives,
  `fits_section="[101:110, :]"`, which counts from 1 and names the columns first. `overscan_axis=0`
  is for an overscan of rows. `model=Polynomial1D(1)` fits a line, or a curve of a higher degree,
  `Chebyshev1D` or `Legendre1D`, to the rows' levels and subtracts that, which adds less noise.
- **The dark's exposure time** is read from a card of both frames, `exposure_time="exptime"`, or
  given as `dark_exposure=90 * u.second, data_exposure=30 * u.second`. With `scale=True` the dark,
  which must have its bias subtracted, is multiplied by the ratio of the two.
- **The flat** is divided by its mean first, or by `norm_value`. `min_value` raises its darkest
  pixels. A flat with a NaN pixel has a mean of NaN: give `norm_value` for one.
- **Uncertainties and masks** are carried through every step by
  [`CCDData`'s arithmetic](astrobaryon-nddata.md#arithmetic). `create_deviation` starts them: the
  root of the pixel's electrons plus the read noise squared, in the frame's unit. Use it after the
  overscan is subtracted. Under a level of 0 it is NaN, or the read noise alone with
  `disregard_nan=True`.
- **Each step leaves a card**, `GAINCOR` with its arguments, and `HIERARCH GAIN_CORRECT` that names
  it, as ccdproc's do. `add_keyword=False` leaves them out.

## All steps in one call

```python
from astrobaryon import units as u
from astrobaryon.nddata import CCDData
import ccdproc


def main() -> Raises[None, ValueError]:
    raw = CCDData(Array.fill((50, 110), 1500.0), unit="adu")
    for row in range(50):
        for column in range(100, 110):
            raw.data[row, column] = 1000.0
    raw.meta["exposure"] = 30.0
    dark = CCDData(Array.fill((50, 100), 15.0), unit="electron")
    dark.meta["exposure"] = 90.0
    flat = CCDData(Array.fill((50, 100), 0.9), unit="electron")
    ccd = ccdproc.ccd_process(
        raw, oscan="[101:110, 1:50]", trim="[1:100, 1:50]", error=True,
        gain=2.0 * u.electron / u.adu, readnoise=5 * u.electron, dark_frame=dark,
        exposure_key="exposure", dark_scale=True, master_flat=flat,
    )
    print(f"{ccd.data[20, 20]:.1f} {ccd.unit}")
```

```text
995.0 electron
```

The bias, the dark and the flat are in electrons, as the frame is once `gain` is applied. For ones
in counts pass `gain_corrected=False`, and the gain is applied last.

## Combining frames

`combine` takes the names of files or a list of frames. Files are read some rows at a time, so a
hundred large files need little memory: at most `mem_limit` bytes, and never more than 256 MiB.
`Combiner` holds the frames, and can throw values out in several ways, one after another:

```python
from astrobaryon.nddata import CCDData
from ccdproc import Combiner, combine
from random import Philox


def main() -> Raises[None, OSError | ValueError]:
    draw = Philox(4)
    frames: list[CCDData] = []
    for _ in range(12):
        image: Array[f64, 2] = Array.zeros((60, 80))
        for row in range(60):
            for column in range(80):
                image[row, column] = 95.0 + 10.0 * draw.uniform()
        frames.append(CCDData(image, unit="adu"))
    frames[5].data[30, :] = 900.0  # a satellite

    combiner = Combiner(frames)
    combiner.sigma_clipping(low_thresh=5, high_thresh=5, func="median", dev_func="mad_std")
    clipped = combiner.average_combine()
    print(f"{frames[5].data[30, :].mean():.1f} becomes {clipped.data[30, :].mean():.1f}")

    middle = combine(frames, method="median")
    print(f"{middle.data[30, :].mean():.1f}, {middle.unit}")
```

```text
900.0 becomes 100.1
100.5, adu
```

| To throw out | `Combiner` | `combine` |
| --- | --- | --- |
| The lowest and highest few at each pixel | `clip_extrema(nlow=1, nhigh=1)` | `clip_extrema=True, nlow=1, nhigh=1` |
| Values outside a range | `minmax_clipping(min_clip, max_clip)` | `minmax_clip=True`, `minmax_clip_min`, `minmax_clip_max` |
| Values far from the rest | `sigma_clipping(low_thresh, high_thresh, func, dev_func)` | `sigma_clip=True`, `sigma_clip_low_thresh`, `sigma_clip_high_thresh`, `sigma_clip_func`, `sigma_clip_dev_func` |

- **For few frames clip about the median, by `"mad_std"`.** Among 10 values or fewer, none can be
  more than 3 standard deviations from their mean, so the default settings throw nothing out.
- **The clip sees the values before `scale`.** `scale`, an array with a number for each frame or a
  function of a frame's pixels, multiplies what is left. Flats of different brightness are thus
  clipped by brightness. [`stack`](image-stacking.md) scales first, which is better for them.
- `average_combine`, `median_combine` and `sum_combine` can follow the same clipping. `weights` and
  `scaling` are arrays with a number for each frame. The result has an uncertainty, from the
  scatter of the values, and a mask that marks the pixels with none left.
- `combine(..., output_file)` writes the result as well.

## Cosmic rays

`cosmicray_lacosmic` finds the cosmic rays of one frame by their edges, sharper than a star's can be
([van Dokkum 2001](https://doi.org/10.1086/323894)), and replaces them from the pixels around:

```python
from astrobaryon.nddata import CCDData
import ccdproc
from math import exp


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.fill((60, 60), 200.0)
    for row in range(60):
        for column in range(60):
            away = float((row - 20) ** 2 + (column - 20) ** 2)
            image[row, column] += 5000.0 * exp(-away / 8.0)
    for k in range(5):
        image[40 + k, 45 + k] += 3000.0
    clean = ccdproc.cosmicray_lacosmic(CCDData(image, unit="electron"), readnoise=6.5, sigclip=4.5)
    print(f"star {clean.data[20, 20]:.1f}")
    print(f"ray {image[42, 47]:.1f} becomes {clean.data[42, 47]:.1f}")
    match clean.mask:
        case None:
            pass
        case mask:
            print(mask.sum(), "pixels replaced")
```

```text
star 5200.0
ray 3200.0 becomes 200.0
5 pixels replaced
```

Give a frame in electrons, or one in `adu` with its `gain`. **Look at the mask**: when the hearts of
stars are in it, raise `objlim` or `sigclip`. Mask the camera's hot and bad pixels first,
`ccd.mask = bad`, so that they are not taken for cosmic rays. `cleantype` chooses the
replacement: `"meanmask"`, `"medmask"`, `"idw"` or `"median"`.

`cosmicray_median` marks what is `thresh` errors above the median around it, as IRAF's `crmedian`.
It takes the heart of a sharp star too, so it suits frames without stars. Both also take an array,
and then give the new pixels and the mask as a tuple.

## Bad pixels

`ccdmask(ratio)` marks the pixels that do not follow the light, from the ratio of two flats of
different brightness: `bad = ccdproc.ccdmask(bright.divide(faint))` is an `Array[bool, 2]`. A pixel
is bad when it is `lsigma` below or `hsigma` above the median around it, 9 of each by default. Join
it with other masks by `|` and set `ccd.mask`.

## Differences from ccdproc

The numbers are the same but in these seven cases:

| Case | ccdproc 2.5.1 | Here |
| --- | --- | --- |
| A weighted average where a frame's value is masked or thrown out | Divides by the weights of all the frames: three 10s, one of them masked and with a weight of 2, give 5 | Divides by the weights of the values used, 10 |
| `sigma_clipping` where some values are masked or NaN | Masked values take part in the centre and the deviation, and with a NaN among them `mad_std` is NaN, so nothing is thrown out at that pixel | Only the good values take part, as ccdproc's documentation says |
| Every value of a pixel thrown out: a weighted average, or `combine(nlow=2)` of one frame | 0, and an `IndexError` | NaN, and the mask marks the pixel |
| `cosmicray_lacosmic`, `cosmicray_median` and `ccdmask` within a few pixels of a NaN or infinite one | The medians there depend on the order in which the code meets the pixels | They do too, and in another order, so other pixels can be marked. Give the NaN pixels a number first, and mask them |
| `cosmicray_lacosmic(cleantype="median")` | Counts wrongly and takes another value than the median | The median of the 25 pixels |
| `cosmicray_lacosmic(gain=2.0, gain_apply=False)` | The pixels stay counts, and the unit becomes electron | Both stay counts |
| `fits_section="[1:9999, :]"`, a section past the frame's edge | Gives what there is, so a wrong card in a header goes unseen | `ValueError` |

And these are written differently:

| ccdproc | Here | Why |
| --- | --- | --- |
| `sigma_clip_func=np.ma.median`, `sigma_clip_dev_func=mad_std` | `"median"` or `"mean"`, `"mad_std"` or `"std"`, which ccdproc takes too | The clip runs inside the loop over pixels, without a call for each |
| `exposure_unit=u.second` | Leave it out | Only the ratio of the times counts |
| `combine("a.fits,b.fits")` | `combine(["a.fits", "b.fits"])` | One way to give files |
| `gain=2.0` in the steps | `gain=2.0 * u.electron / u.adu` | A gain without a unit is a mistake waiting. `gain_correct(ccd, 2.0, gain_unit="photon / adu")` is for another unit |
| `add_keyword=None`, or a name or a dict | `add_keyword=False` | Set a card of your own on `ccd.meta` |
| `TypeError` for frames that do not fit together | `ValueError` | Types are checked when the program compiles |
| A misspelt argument, `signma_clip_dev_func=`, is ignored by `combine` | The program does not compile | So the clip you asked for is the one you get |

**Not in 1.0.0:** `ImageFileCollection` ([a loop that does its
work](ccd-reduction-guide.md#finding-the-files)), `Keyword`, `wcs_project`, `transform_image`,
`rebin`, `background_deviation_box` and `background_deviation_filter`. `bitfield_to_boolean_mask`,
`block_reduce` and `block_replicate` are in
[`astrobaryon.nddata`](astrobaryon-nddata.md#blocks-and-flags), and `median_filter` is in
[`ndimage`](ndimage.md). Arguments left out: weights for each pixel, functions of your own as a
clip's centre or deviation, a function as `Combiner.scaling`, `dtype`,
`combine_uncertainty_function`, `subtract_overscan(overscan_axis=None)`, the `psf` and `fsmode`
arguments, `inbkg`, `invar` and `verbose` of `cosmicray_lacosmic`, and `byblocks`, `findbadcolumns`
and `ngood` of `ccdmask`.

## Errors

`ValueError` says what does not fit: frames of two shapes or units, no frames, a missing exposure
time, a section that cannot be read, a gain for a frame that is not in counts, a clip's name that
does not exist, or a number out of range. `combine` also raises `OSError`, for a file that is
missing, cut short or no FITS image, with its name in `error.filename`.

## Cost

Release builds on 4 cores, against ccdproc 2.5.1 and astroscrappy 1.3.0 on the same machine, frames
of 2048 by 2048 pixels:

| | Here | On one core | ccdproc |
| --- | --- | --- | --- |
| Average of 50 files | 0.5 s | 1.5 s | 4.6 s |
| Average of 50 files, clipped about the median by `mad_std` | 0.8 s | 2.6 s | 16.3 s |
| Median of 50 files | 0.7 s | 2.5 s | 49 s |
| `cosmicray_lacosmic` | 0.28 s | 0.36 s | 2.8 s; 7.6 s on one core |
| `cosmicray_median`, a box of 11 | 0.19 s | 0.42 s | 8.7 s; 7.3 s on one core |
| `ccdmask` | 0.35 s | 1.1 s | 29 s |

A median and a clip about it by `"mad_std"` sort the values of 32 pixels side by side, for up to 512
frames. A clip about the median by `"std"`, or about the mean by `"mad_std"`, takes the pixels one
after the other and about twice as long. Frames held in memory are read where they lie, so
`mem_limit` is for files.

`cosmicray_lacosmic` works in 32-bit numbers, as astroscrappy does, and holds seven copies of the
frame in them.
