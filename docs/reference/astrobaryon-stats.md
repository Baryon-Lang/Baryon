# Sigma clipping and robust statistics: `astrobaryon.stats`

`astrobaryon.stats` is AstroPy's sigma clipping and robust statistics: the tools that measure a
sky level, a noise level or a centre when the data hold outliers such as stars, cosmic rays or
bad pixels (roadmap 4.2.9.1). It keeps the names of `astropy.stats`, and every result has
AstroPy 8.0.2's bits. Its companion [`astrobaryon.convolution`](astrobaryon-convolution.md)
smooths images with kernels.

```python
from astrobaryon.stats import SigmaClip, mad_std, sigma_clip, sigma_clipped_stats
from math import nan


def main() -> Raises[None, ValueError]:
    data = Array([1.0, 2.0, 2.5, 1.5, 2.0, 40.0, 1.8, nan])
    print(sigma_clip(data, sigma=2.0))             # [1.  2.  2.5 1.5 2.  nan 1.8 nan]
    print(sigma_clipped_stats(data, sigma=2.0))    # (1.8, 1.9, 0.46547466812563143)
    print(mad_std(data, ignore_nan=True))          # 0.741301109252801
    clipper = SigmaClip(sigma=2.0, maxiters=None, cenfunc="mean")
    print(clipper.bounds(data))                    # (0.8690506637487372, 2.730949336251263)
```

Every line prints what AstroPy 8.0.2 gives. The worked example
[`sky_background.byn`](../examples/sky_background.byn) measures the sky under a star field, then
finds the stars in the smoothed image.

## What it holds

| Name | What it does |
| --- | --- |
| `sigma_clip(data, sigma=3.0, sigma_lower=None, sigma_upper=None, maxiters=5, cenfunc="median", stdfunc="std", axis=None, grow=None)` | Returns `data` with every value further than `sigma_lower` standard deviations below the centre, or `sigma_upper` above it, replaced by NaN, finding the centre and spread again from the values left, up to `maxiters` times or until nothing changes. NaN and infinite values are clipped too, with an `AstropyUserWarning`. `data` is a line, an image or a stack of images; with `axis`, each line along that axis is clipped on its own: `axis=0` of a stack clips each pixel over the images. `grow` clips too every value within that many pixels of a clipped one, in each pass, in a line or an image |
| `SigmaClip(sigma=3.0, sigma_lower=None, sigma_upper=None, maxiters=5, cenfunc="median", stdfunc="std", grow=None)` | The same settings kept in a struct: `clipper(data, axis=None)` clips, and `clipper.bounds(data, axis=None)` gives the final lower and upper bounds of a line, which AstroPy returns with `return_bounds=True` |
| `sigma_clipped_stats(data, mask=None, mask_value=None, sigma=3.0, ..., std_ddof=0)` | The mean, median and standard deviation of `data` after clipping, as a tuple, leaving out first the elements `mask` marks True and those close to `mask_value` (NumPy's `isclose`) |
| `sigma_clipped_stats(data, ..., std_ddof=0, axis=0)` | The mean, median and standard deviation of each line of an image or a stack along `axis` after clipping it: three arrays with that axis gone, NaN where nothing is left. `axis` is given by name |
| `median_absolute_deviation(data, ignore_nan=False)` | The median of the absolute deviations from the median |
| `mad_std(data, ignore_nan=False)` | `median_absolute_deviation(data) * 1.482602218505602`: the standard deviation it implies for normally distributed data |
| `biweight_location(data, c=6.0, M=None, ignore_nan=False)` | A robust centre: each value weighed down by its distance from `M` (the median unless given), in units of `c` median absolute deviations, to zero beyond `c` |
| `biweight_midvariance(data, c=9.0, M=None, modify_sample_size=False, ignore_nan=False)` and `biweight_scale(...)` | A robust variance and its square root, a robust standard deviation |
| `gaussian_sigma_to_fwhm`, `gaussian_fwhm_to_sigma` | 2.3548200450309493 and its inverse: a Gaussian's full width at half maximum per standard deviation |
| `bayesian_blocks`, `Events`, `RegularEvents`, `PointMeasures`, `histogram`, `calculate_bin_edges` and the `*_bin_width` rules | Bayesian blocks and histograms with fitted bins: see [Bayesian blocks and fitted histograms](astrobaryon-blocks.md) |

`cenfunc` is `"median"` or `"mean"` and `stdfunc` `"std"` or `"mad_std"`; any other raises
`ValueError` with AstroPy's message, as does an axis the data lacks or a mask of another size,
with NumPy's. As in AstroPy, a `sigma_lower` or `sigma_upper` of 0 takes `sigma`, and a
`maxiters` of 0 or None clips until nothing changes. A negative `maxiters` does what AstroPy's two
paths do with it: with no axis nothing is clipped, and along an axis -1 clips until nothing changes
and any other runs one pass. Without `ignore_nan`, a NaN makes the
median, and so each robust statistic, NaN.

### Combining images

Several exposures of one field make a stack, `(images, rows, columns)`. Clipping along `axis=0`
drops the pixels of single exposures that a cosmic ray or a satellite hit, and the mean of the rest
is the combined image:

```python
from astrobaryon.stats import sigma_clipped_stats


def main() -> Raises[None, ValueError]:
    stack = Array.ones((8, 60, 80)) * 100.0
    stack[2, 10, 20] = 5000.0  # a cosmic ray
    mean, median, std = sigma_clipped_stats(stack, sigma=2.5, axis=0)
    print(mean.shape, mean[10, 20], stack.mean(axis=0)[10, 20])    # (60, 80) 100.0 712.5
```

Each line is read into a small buffer and the lines run on every core, so nothing the size of the
stack is copied. Fifteen images of 1500 by 1500 take 0.27 s on four cores with `--release`, where
AstroPy takes 2.5 s. [Stacking images](astropy-data-programs.md#stacking-images) is a whole program.

### Two ways of clipping

AstroPy clips in two ways, and this module does too, because they round differently. With no
`axis`, it keeps the finite values and repeats NumPy's `median`, `mean` or `std` on what is
left, each summing pairwise. With an `axis`, even `axis=0` on a line, it uses its C code, which
copies each line's finite values to a buffer, finds the median by Wirth's selection, which
reorders the buffer, and sums the mean and the standard deviation in that order, one value
after another. The bounds can then differ in the last bit, and so, rarely, can which values a
bound keeps. `sigma_clip(data)` and `sigma_clip(data, axis=0)` of a line are AstroPy's
respective results.

### Clipping that grows

A star's faint wings, or the pixels charge bled into, pass a clip that catches only the peak.
`grow=2.0` clips every value within 2 pixels of a clipped one with it, on an image over a disc and
on a line to both sides; with `axis`, only along that axis. A value dropped for being NaN does not
grow. Growing takes place in every pass, so a clip with many passes and a wide `grow` can use up a
small image: AstroPy does the same.

```python
from astrobaryon.stats import sigma_clip


def main() -> Raises[None, ValueError]:
    row = Array([10.0, 10.2, 9.9, 12.0, 90.0, 12.5, 10.1, 9.8, 10.0, 10.3])
    print(sigma_clip(row, sigma=2.0, maxiters=1))
    print(sigma_clip(row, sigma=2.0, maxiters=1, grow=1.0))
```

It prints what AstroPy does:

```text
[10.  10.2  9.9 12.   nan 12.5 10.1  9.8 10.  10.3]
[10.  10.2  9.9  nan  nan  nan 10.1  9.8 10.  10.3]
```

## Cost

Clipping with no axis copies the finite values once, or twice below 20,000 of them, and reads the
values left in each pass, up to `maxiters` passes, with a [median](statistics.md#median) in each. An
image of 262,144 pixels or more is clipped on every core: 2048 by 2048 pixels take
`sigma_clipped_stats` 110 ms on one core and 40 on four, with the same bits.
Along an axis, each line is copied to a buffer once, each pass reads it about four times, and the
lines run on every core. A single line of 200,000 values or more is clipped on every core as well,
and that is what Photutils' background estimators do with an image. AstroPy adds such a line up in
an order that only one core can follow, but its sums do no more than decide which values stay: when
no value lies within the rounding error of a bound, the order cannot matter, and when one does,
AstroPy's own steps decide. From 20,000 values on that is faster on one core too. The robust
statistics copy the data once or twice and take two medians. The
biweight statistics then work out their sums 4,096 values at a time, on every core from 32,768
values on, with the same bits. Nothing is sorted. On a million values, `sigma_clipped_stats` takes
8 ms on one core, `mad_std` 4, `biweight_location` 4 and `biweight_scale` 7; on four cores the last
two take 2 and 3.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.stats import sigma_clip, SigmaClip, sigma_clipped_stats` | `from astrobaryon.stats import sigma_clip, SigmaClip, sigma_clipped_stats` | None |
| `sigma_clip(data)`, a masked array | `sigma_clip(data)`, an array with NaN where clipped | Baryon has no masked arrays: the result is `sigma_clip(data).filled(np.nan)`, and `masked=` and `copy=` are not taken |
| `sigma_clip(data, axis=1, masked=False)` | `sigma_clip(data, axis=1)` | None, to the last bit |
| `sigma_clip(data, masked=False)` with no axis, the values kept | `clipped = sigma_clip(data)`, then `clipped[~isnan(clipped)]` | The values kept are the same, in the same order |
| `sigma_clip(data, return_bounds=True)` | `SigmaClip(...).bounds(data)` | Lines only |
| `print(sigclip)` | The same | The same text |
| `SigmaClip(...)(data)`, `sigclip.sigma`, `sigclip.maxiters` | The same | `maxiters` is None, not `inf`, when unlimited |
| `cenfunc=np.nanmean`, `stdfunc=my_function` | Coming | Only the names `"median"`, `"mean"`, `"std"` and `"mad_std"` |
| `sigma_clip(data, grow=1.5)`, `SigmaClip(grow=...)`, `sigma_clipped_stats(data, grow=...)` | The same | None, to the last bit; no growth is `None` or 0, not `False`; a negative or non-finite `grow` raises `ValueError`, as does a stack of images with one: clip each image |
| `sigma_clipped_stats(data, mask=m, mask_value=v, std_ddof=1)` | The same | NaN for all three when every value is masked, where AstroPy returns masked values |
| `sigma_clipped_stats(stack, axis=0)` | The same | `axis` is one number, given by name; NaN for each line when every value is masked |
| `axis=(1, 2)` | Coming | One axis at a time |
| `SigmaClippedStats(data).mode()` and its other methods | The same | With no axis: see [Comparing models, success rates, exposure and clustering](astrobaryon-stats-models.md) |
| `mad_std(data, ignore_nan=True)`, `median_absolute_deviation(data)` | The same | Of the whole array: `axis=` and `func=` are not taken |
| `biweight_location(data, c=6.0, M=m)`, `biweight_scale`, `biweight_midvariance` | The same | Of the whole array; `M` may be a plain float, which AstroPy 8.0.2 refuses with no axis; with a given `M`, NaN or no data gives NaN as AstroPy 8.0.3 does, where 8.0.2 gave `M` |
| `biweight_midcovariance`, `biweight_midcorrelation` | The same | See [Comparing models, success rates, exposure and clustering](astrobaryon-stats-models.md) |
| `bootstrap`, `poisson_conf_interval`, `jackknife_stats` and the circular statistics | The same | See [Circular statistics, Kuiper tests, resampling and count intervals](astrobaryon-stats-tests.md) |
| `bottleneck` installed | Not used | AstroPy computes medians and sums with `bottleneck` when it is installed, which can round differently; AstroBaryon matches AstroPy without it |

### Side by side with AstroPy

[`sky_background.byn`](../examples/sky_background.byn) in AstroPy, which prints the same four
lines, digit for digit:

```python
import math
import numpy as np
from astropy.convolution import Gaussian2DKernel, convolve
from astropy.stats import biweight_location, mad_std, sigma_clipped_stats

image = np.zeros((60, 80))
stars = [(12.0, 15.0, 800.0), (40.0, 22.0, 300.0), (65.0, 48.0, 1200.0), (30.0, 50.0, 150.0),
         (70.0, 8.0, 500.0)]
for i in range(60):
    for j in range(80):
        image[i, j] = 100.0 + 0.5 * float((37 * i + 61 * j) % 23 - 11)
        for x, y, flux in stars:
            r2 = (float(j) - x) ** 2 + (float(i) - y) ** 2
            image[i, j] += flux * math.exp(-r2 / (2.0 * 1.5 * 1.5))
image[20, 33] = np.nan
image[45, 64] = np.nan
finite = image[~np.isnan(image)]
print(f"plain:    mean {finite.mean():.4f}  std {finite.std():.4f}")
mean, median, std = sigma_clipped_stats(image, sigma=3.0)
print(f"clipped:  mean {mean:.4f}  median {median:.4f}  std {std:.4f}")
print(f"robust:   biweight {biweight_location(finite):.4f}  mad_std {mad_std(finite):.4f}")
smoothed = convolve(image - median, Gaussian2DKernel(1.5))
peaks = int((smoothed > 10.0 * std).sum())
print(f"smoothed: {peaks} pixels above 10 sigma, peak {smoothed.max():.4f}")
```

## Validation

[`record.py`](../../crates/driver/tests/fixtures/astrobaryon_stats/record.py) runs AstroPy 8.0.2
with NumPy 2.5.5 on random data with outliers, ties, NaN and infinite values, lines and images,
and writes the results; `crates/driver/tests/build/astrobaryon_stats.rs` runs the same calls
and compares every value bit for bit. That is 120 cases of `sigma_clip`, `SigmaClip` and
`sigma_clipped_stats`, with and without an axis, masks and `mask_value`, with each centre and
spread and random bounds and pass limits, and 80 of `median_absolute_deviation`, `mad_std` and
the three biweight statistics, NaNs ignored or not, with a given `M` and the modified sample
size. The test also checks the error messages. `record_grow.py` recorded 120 more cases with AstroPy
8.0.3, of clipping that grows: lines and images, whole or along an axis, radii from 0 to 3 pixels.

One caveat: `biweight_midvariance` raises to the fourth power, which Baryon rounds correctly and
NumPy does not always, so its last bit can differ from AstroPy's. The recorder runs NumPy on
Baryon's [correctly rounded functions](array-functions.md#correct-rounding). Every other statistic
is sums, products, divisions and square roots, the same bits on every processor.
