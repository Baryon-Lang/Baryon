# Stacking frames: `images.stacking`

`images.stacking` makes one deep frame of many of the same field, and leaves out the satellites,
aeroplanes and cosmic rays that cross some of them.

| Name | What it is |
| --- | --- |
| [`stack(frames, method=Method.MEAN, clip=None, weights=None, scales=None, offsets=None)`](#stacking) | One frame of many, and how many values each pixel has |
| [`stack(paths, ..., memory=268435456)`](#frames-from-files) | The same for files, a part at a time |
| [`Method`](#mean-or-median) | `MEAN` or `MEDIAN` |

## Stacking

Line the frames up first, with [`images.transforms`](images-transforms.md). `stack` then takes a list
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
on the trail: 153.5 and 100.2
values used there: 14 of 15
noise: 4.02 in a frame, 1.03 in the stack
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
99.99 from 12 frames
```

- **`memory` is how many bytes of the frames are held at once,** 256 MiB unless given. The stack itself
  takes 12 bytes a pixel more. The result has the same bits whatever `memory` is.
- **A `.npy` file** may hold any whole numbers or floats of 8 to 64 bits, in rows, as `Array.save` and
  `numpy.save` write them.
- **Of a FITS file** `stack` takes the first image, applies `BSCALE` and `BZERO` in `f64`, and takes `BLANK`
  as missing.
- **A tile-compressed FITS file,** as survey archives serve (`.fits.fz`), is decoded some tiles at a time,
  with any codec that [`fits.getdata`](fits-compressed.md) reads: `RICE_1`, `GZIP_1`, `GZIP_2`, `PLIO_1` and
  `NOCOMPRESS`, not yet `HCOMPRESS_1`. Tiles are one row tall unless the file's maker chose otherwise. Where
  they are taller than the rows that fit in `memory`, each is decoded several times: give more `memory`.
- **Files must hold aligned frames.** Save what `resample` gives, and give `stack` those paths.

## Throwing out what is far off

`clip` is a `SigmaClip` of [`astrobaryon.stats`](astrobaryon-stats.md). At each pixel it takes the
frames' values, finds their centre and spread, throws out the values too far away, and does so
again with the rest. **With no `clip`, nothing is thrown out.**

**A few frames need another spread.** One value far off widens the standard deviation it is measured
by. Among n values one that is far off lies n / √(n - 1) standard deviations from their median, however
far off it is. So `SigmaClip(3.0)` removes no trail from 7 frames or fewer, and only from 9 on removes it
from nearly every pixel. This was measured on frames of noise, one of which has a trail 200 times as
bright as the noise: whether the trail goes, how many good values go with it, and how much noise is left
in the stack against the plain mean:

| Frames | `clip` | Trail removed | Good values lost | Noise left |
| --- | --- | --- | --- | --- |
| 3 | `SigmaClip(5.0, stdfunc="mad_std")` | everywhere | 6.9% | 1.10 |
| 3 | none, `Method.MEDIAN` | nearly | none | 1.16 |
| 5 | `SigmaClip(3.0)` | nowhere | none | 1.00 |
| 5 | `SigmaClip(5.0, stdfunc="mad_std")` | everywhere | 3.7% | 1.07 |
| 5 | none, `Method.MEDIAN` | nearly | none | 1.20 |
| 10 | `SigmaClip(3.0)` | everywhere | under 0.1% | 1.00 |
| 10 | `SigmaClip(5.0, stdfunc="mad_std")` | everywhere | 0.6% | 1.02 |
| 30 | `SigmaClip(3.0)` | everywhere | 0.2% | 1.01 |
| 30 | `SigmaClip(5.0, stdfunc="mad_std")` | everywhere | under 0.1% | 1.00 |
| 30 | none, `Method.MEDIAN` | nearly | none | 1.22 |

"Nearly" means that the trail is gone but moves the median a little, by a part of the noise.

- **From 10 frames on** use `SigmaClip(3.0)`.
- **With 3 to 9** use `SigmaClip(5.0, stdfunc="mad_std")`, whose spread one value cannot widen.
- **With 2** nothing can say which of the two is wrong.

## Mean or median

`Method.MEAN` has the least noise. `Method.MEDIAN` needs no `clip`, and has 10 to
23% more noise, as if up to a third of the frames were missing. So clip and take the mean when there are frames
enough.

## Frames that differ

Values are compared across frames, so frames must agree on the sky before anything is thrown out. Each
frame's values are multiplied by its number in `scales`, and its number in `offsets` is then added:

- **Another exposure time or a thinner cloud:** `scales`, one over how bright the same stars are.
- **A brighter sky:** `offsets`, the first frame's sky less this frame's, after its scale.
- **Worse frames:** `weights`, for the mean only. One over the square of the noise, after the
  scale, gives the least noise in the stack. Weights do not change what is thrown out, and a frame
  of weight 0 is not counted in `used`.

## Errors

`ValueError` says what is wrong: no frames, frames of two shapes, `weights`, `scales` or `offsets` of
another length or not finite, a weight below 0 or none above it, weights for the median, and `memory`
of 0 or less. A stack of files also raises `OSError`: for a file that is missing or cut short, and for
one that does not hold one frame that can be read by rows.

## Coming from ccdproc

| ccdproc | Here |
| --- | --- |
| `Combiner(frames).average_combine()` | `stack(frames)` |
| `Combiner(frames).median_combine()` | `stack(frames, Method.MEDIAN)` |
| `combiner.sigma_clipping(low_thresh=3, high_thresh=3, func="median")` | `clip=SigmaClip(3.0, maxiters=1)`; ccdproc makes one pass, and `SigmaClip` 5 unless told |
| `combine(paths, mem_limit=...)` | `stack(paths, memory=...)` |
| `combiner.weights`, `combiner.scaling` | `weights`, `scales` |

ccdproc ignores weights in a median, where `stack` raises an error.

## Cost

The rows are shared out between the cores. For 15 frames of 1024 by 1024 `f32` numbers:

| Stack | 4 cores | 1 core | Reference, on one core |
| --- | --- | --- | --- |
| Mean | 0.02 s | 0.12 s | 0.4 s, ccdproc |
| Median | 0.10 s | 0.41 s | 2.4 to 2.9 s, ccdproc |
| `SigmaClip(3.0)`, weighted mean | 0.17 s | 0.62 s | 0.8 s, AstroPy and NumPy |
| `SigmaClip(3.0, stdfunc="mad_std")`, median | 0.34 s | 1.2 s | 2.1 s, AstroPy and NumPy |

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
That one value of a few can only be so many standard deviations off was shown by Thompson (*On a
Criterion for the Rejection of Observations*, 1935).
