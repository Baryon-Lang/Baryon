# Photutils' aperture statistics

`ApertureStats` measures the pixels inside each aperture of an image: their sum, the usual
statistics of their values, the centroid of their light and the shape of that light as an ellipse.
It is Photutils-Baryon's port of Photutils 3.1.1's `ApertureStats` (roadmap 4.7.5), in
`photutils.aperture` beside [aperture photometry](photutils-aperture.md). It takes every aperture
shape of that page, and every statistic agrees with Photutils' to the bit.

```python
from photutils.aperture import ApertureStats, CircularAperture
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False) - 5.0
    positions = Array([[160.0, 70.0], [25.0, 40.0], [150.0, 25.0], [90.0, 60.0]])
    stats = ApertureStats(image, CircularAperture(positions, 20.0))
    sums = stats.sum
    x = stats.x_centroid
    y = stats.y_centroid
    fwhm = stats.fwhm
    angle = stats.orientation.value
    flags = stats.flags
    for k in range(4):
        print(f"{sums[k]:10.3f} ({x[k]:6.2f}, {y[k]:5.2f}) "
              f"{fwhm[k]:5.2f} {angle[k]:7.2f} {flags[k]}")
```

It prints the flux, centroid, full width at half maximum in pixels, orientation in degrees and
flags of each of the four sources of Photutils' example image, as Photutils does:

```text
 10028.785 (160.00, 70.00) 17.48  -35.04 0
  5607.155 ( 25.00, 40.00)  9.45   20.00 0
  8482.300 (150.00, 25.00)  7.06   89.53 0
 49357.192 ( 90.00, 60.00) 14.89   59.95 0
```

## Making one

`ApertureStats(data, aperture, error=None, mask=None, sigma_clip=None, sum_method="exact",
subpixels=5, ddof=0, local_bkg=None, wcs=None, segmentation_image=None, labels=None,
mask_method="none")` measures `data`, an `Array[f64, 2]`, inside
each position of `aperture`, any of the nine aperture shapes or a
[sky aperture](photutils-sky-apertures.md) with `wcs=`. It measures when it is made;
each statistic is then a property holding one value per position, in the order of the
positions.

`data` can also be an `NDData` or a `CCDData`, whose own mask, errors and world coordinate system
are then used, and whose unit's name is `stats.unit` ([Images that carry their own mask and
errors](photutils-aperture.md#images-that-carry-their-own-mask-and-errors)).

- `error` is each pixel's 1-sigma error, for `sum_err`.
- `mask` marks pixels to leave out. NaN and infinite data pixels are always left out.
- `sigma_clip` is an [AstroBaryon `SigmaClip`](astrobaryon-stats.md) that clips each aperture's
  values before they are measured. A negative `maxiters` clips until nothing changes, as Photutils
  reads it.
- `sum_method` and `subpixels` weight the pixels of `sum`, `sum_err` and `sum_aper_area` by the
  fraction of each inside the aperture, as `aperture_photometry`'s `method` does.
- `ddof` is the delta degrees of freedom of `var` and `std`.
- `local_bkg` is a background per pixel subtracted from the data before measuring: one value for
  every aperture, `Array([0.25])`, or one per aperture.
- `wcs` is an [`astrobaryon.wcs.WCS`](astrobaryon-wcs.md), the image's world coordinate system.
  It carries a sky aperture into the image and gives the sky properties.
- `segmentation_image`, `labels` and `mask_method` keep other sources' light out
  ([Crowded fields](#crowded-fields)).

Every statistic other than the three sums uses the pixels whose centres lie inside the aperture,
each counted whole, as Photutils does: a median or a minimum has no meaning for a fraction of a
pixel. A statistic with no pixel left is NaN.

`ApertureStats` raises `ValueError` with Photutils' messages for an `error`, `mask` or
`segmentation_image` whose shape is not `data`'s, an unknown `sum_method`, `subpixels` below 1
with `"subpixel"`, a negative `ddof`, a `local_bkg` of another length or with a value that is not
finite, an unknown `mask_method`, and `labels` that are missing, of another length or not in the
image.

Cost: making an `ApertureStats` copies the pixels its apertures cover, or the rectangle around
them where that is smaller. As in Photutils, a statistic is measured when a property first needs
it and then [kept](properties.md#properties-that-keep-their-first-value), in three groups: the
sums; the mean, extremes, variance, moments and shapes; and the median, MAD, biweight and Gini
statistics, which take a sort. Each group walks each aperture's box once, the apertures shared
among the cores with the same bits on any number of them. On one core the sums of 5,000 circles of
radius 6 take 15 ms and the medians of 5,000 rings from 8 to 14 pixels 99 ms, where Photutils
3.2.0 takes 15 and 136. 100,000 circles of radius 5 on a 2048 by 2048 image take 0.6 seconds on 4
cores with their table, where Photutils 3.1.1 takes 1.5 to 2.1 seconds, and 1.1 to 1.2 with
`n_threads=4`.

## Crowded fields

Where stars lie close, one aperture holds a neighbour's light too. A
[segmentation image](photutils-segmentation.md) says whose each pixel is; give it with the label
of each aperture's own source, and `mask_method` says what happens to the other sources' pixels:

| `mask_method` | Pixels of other sources |
| --- | --- |
| `"none"`, the default | Count as any other: the segmentation image is not read |
| `"mask"` | Left out |
| `"source_only"` | Left out, and the background's too: only the aperture's own source counts |
| `"background_only"` | Left out with the aperture's own source: only the background counts, and `labels` is not needed |
| `"correct"` | Read the pixel mirrored across the aperture's centre; left out when that one is unusable |

A label of 0 turns masking off for its aperture. The masking applies to every statistic, and the
flags `neighbor_pixels` and `uncorrected_pixels` say where it did.

```python
from photutils.aperture import ApertureStats, CircularAperture
from photutils.datasets import make_4gaussians_image
from photutils.segmentation import detect_sources


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False) - 5.0
    segm = detect_sources(image, 1.0, 5)
    if segm is None:
        return
    circles = CircularAperture([(150.0, 25.0), (160.0, 70.0)], 40.0)
    labels = [segm.data[25, 150], segm.data[70, 160]]
    alone = ApertureStats(image, circles)
    apart = ApertureStats(
        image, circles, segmentation_image=segm, labels=labels, mask_method="correct",
    )
    print(alone.to_table()[["id", "sum", "fwhm", "flags"]])
    print(apart.to_table()[["id", "sum", "fwhm", "flags"]])
    wide = apart.select_ids(apart.id[apart.fwhm > 10.0])
    print(wide.id, wide.data_cutout[0].shape, wide.bbox[0])
```

The two apertures hold each other's stars. `"correct"` brings the width of the first from 16.5
pixels to 8.0; the star's own is 7.1:

```text
   id           sum       fwhm  flags
0   1   8995.410496  16.495382      2
1   2  12475.741289  25.694508      2
   id           sum       fwhm  flags
0   1   8513.624867   7.954233    194
1   2  12320.710026  24.885991    194
[2] (70, 80) BoundingBox(ixmin=120, ixmax=201, iymin=30, iymax=111)
```

## Choosing apertures, tables and cutouts

- `stats.select_ids(ids)` is an `ApertureStats` of the apertures whose `id` is in `ids`, a list or
  an array such as `stats.id[stats.sum > 1000.0]`, in that order; `stats.select_id(id)` of one.
- `stats[0]`, `stats[-1]`, `stats[1:3]`, `stats[[2, 0]]` and `stats[stats.sum > 1000.0]` choose by
  place, and `len(stats)` counts the apertures. Each copies the part of the image it keeps, so a loop
  over many apertures is quicker over the arrays, `stats.sum[k]`.
  Each aperture keeps its `id`, and its statistics are measured from its own pixels when they are
  read, which costs microseconds however large the image is. An id it lacks raises
  `ValueError`.
- `stats.to_table()` is a `DataFrame[ApertureStatsRow]` of Photutils' default columns, one row
  per aperture. `ApertureStatsRow` is in `photutils.aperture`, for a function that takes the
  table.
- `stats.bbox` is each aperture's `BoundingBox`, possibly off the image.
- `stats.data_cutout` is each aperture's bounding box on the image as an array: the pixels whose
  centres lie inside, less `local_bkg`. `stats.cutout_mask` is True for each pixel left out:
  outside the aperture, masked, not finite, of another source or sigma clipped.
- `stats.data_sum_cutout` holds each pixel times its fraction inside the aperture by
  `sum_method`, so its total is `sum`, and `stats.error_sum_cutout` each pixel's error times that
  fraction, so its quadrature sum is `sum_err`, or `None` without an error image.
  `stats.sum_cutout_mask` is the mask of both.

A cutout holds 0 where its mask is True, and an aperture off the image gives one NaN pixel. The
cutouts are made each time they are read, so keep one you read in a loop.

## Statistics

| Property | Gives |
| --- | --- |
| `.sum`, `.sum_err`, `.sum_aper_area` | As `AperturePhotometry`'s `flux`, `flux_err` and `area`: weighted by `sum_method`, after clipping |
| `.center_aper_area` | The number of centre pixels measured, in square pixels |
| `.min`, `.max`, `.mean`, `.median` | Of the values |
| `.mode` | Pearson's estimate, `3 * median - 2 * mean` |
| `.var`, `.std` | The variance and standard deviation over `N - ddof`; NaN when `N <= ddof` |
| `.mad_std` | The median absolute deviation scaled to a normal distribution's standard deviation |
| `.mean_err`, `.median_err` | The standard error of the mean, the sample standard deviation over `sqrt(N)`, and `sqrt(pi / 2)` times it |
| `.biweight_location`, `.biweight_midvariance` | Tukey's biweight, tuning constants 6 and 9 |
| `.gini` | The Gini coefficient of the absolute values |
| `.moments`, `.moments_central` | The raw and central image moments to third order, `[k, i, j]` the sum of `y**i * value * x**j`, an `N` by 4 by 4 array; NaN for an aperture with no pixel left, [as in Photutils 3.2.0](photutils-coverage.md#faults-fixed-in-photutils-320) |
| `.cutout_centroid`, `.centroid`, `.x_centroid`, `.y_centroid` | The centroid of the values, from the bounding box's first pixel on the image or in the image's pixels |
| `.covariance`, `.covariance_xx`, `.covariance_xy`, `.covariance_yy` | The covariance of the pixel positions weighted by value, each eigenvalue raised to at least 1/12 of a square pixel, the variance of a uniform pixel |
| `.covariance_eigvals` | Its eigenvalues, largest first |
| `.semimajor_axis`, `.semiminor_axis` | Their square roots, in pixels |
| `.fwhm` | `2 * sqrt(ln 2 * (a**2 + b**2))` for semiaxes `a` and `b` |
| `.orientation` | The angle of the major axis from `x`, counterclockwise, with the unit `deg`: `stats.orientation[0]` goes into an aperture's `theta` as it is |
| `.sky_centroid`, `.sky_centroid_icrs` | The centroid's position on the sky, one `SkyCoord` of every aperture, in the frame of `wcs` or in ICRS; `None` without `wcs` |
| `.sky_orientation` | The position angle of the major axis on the sky, with the unit `deg`, from north toward east, -90 to 90, from the covariance carried by `wcs`'s Jacobian at the centroid; `None` without `wcs` |
| `.eccentricity`, `.elongation`, `.ellipticity` | `sqrt(1 - b**2 / a**2)`, `a / b` and `1 - b / a` |
| `.ellipse_cxx`, `.ellipse_cxy`, `.ellipse_cyy` | The coefficients of the light's ellipse `cxx x**2 + cxy x y + cyy y**2 = R**2` |
| `.bbox_xmin`, `.bbox_xmax`, `.bbox_ymin`, `.bbox_ymax` | Each bounding box's first and last pixels, possibly off the image |
| `.id`, `.n_positions` | 1, 2, 3, ... and the count |
| `.flags`, `.decode_flags()` | The quality flags, and their names by `id` |
| `.properties` | The names of these and of the cutouts, in the order of the alphabet, as Photutils lists them |

The flags hold the bits of [`AperturePhotometry`'s table](photutils-aperture.md) for the centre
pixels and for the pixels of the sums, `no_overlap` only when both have it, and these:

| Flag | Bit | Set when |
| --- | --- | --- |
| `sigma_clipped` | 512 | Sigma clipping left out a pixel |
| `all_clipped` | 1024 | Sigma clipping left out every pixel |
| `too_few_pixels` | 2048 | One pixel was left, or no more than `ddof` |
| `undefined_shape` | 4096 | The light defines no shape: no positive total, every pixel masked, or a covariance that is not positive semidefinite |
| `singular_covariance` | 8192 | An axis is narrower than a pixel, so its eigenvalue was raised to 1/12 |
| `centroid_outside_bbox` | 16384 | The centroid lies outside the bounding box, as for light whose total is negative |

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `ApertureStats(data, aperture, error=error, mask=mask, sigma_clip=SigmaClip())` | The same, with AstroBaryon's `SigmaClip` | `SigmaClip` takes `cenfunc` `"median"` or `"mean"` and `stdfunc` `"std"` or `"mad_std"`; functions of your own are not taken |
| `stats.mean` for an aperture of one position | `stats.mean[0]` | Always an array; Photutils gives a number for a single position |
| `local_bkg=0.25` | `local_bkg=Array([0.25])` | An array of one value or one per aperture |
| `stats.sum_aper_area`, `stats.covariance`, `stats.fwhm` | The same | Numbers in square pixels or pixels, not `Quantity` values |
| `stats.orientation` | The same, a `Quantity` in `deg` | `.value` gives the numbers. The column `orientation` of `to_table()` is a plain number of degrees: `theta=table.orientation[0] * u.deg` |
| `stats.bbox` | The same | A list, also for one position |
| `stats.data_cutout`, `data_sum_cutout`, `error_sum_cutout` | The same, with `cutout_mask` and `sum_cutout_mask` | A list of arrays that hold 0 where masked and a list of masks, not masked arrays; an aperture off the image gives an array of shape `(1, 1)`, not `(1,)` |
| `stats.inertia_tensor` | `stats.moments_central` | Deprecated in Photutils 3.1, so not ported |
| `ApertureStats(data, sky_aperture, wcs=w)`, `stats.sky_centroid`, `sky_centroid_icrs`, `sky_orientation` | The same, with an [`astrobaryon.wcs.WCS`](astrobaryon-wcs.md) | `wcs` is needed with a [sky aperture](photutils-sky-apertures.md), a compile error without it where Photutils raises `ValueError`; without `wcs` the sky properties are `None`, not arrays of `None`; centroids are lists of `SkyCoord`; `sky_orientation` is within 1e-6 degrees of Photutils' |
| `segmentation_image=`, `labels=`, `mask_method=` | The same | None |
| `n_threads=4` | Left out | Every core is used, with the same bits |
| `stats.select_id(2)`, `stats.select_ids([3, 1])` | The same | They work on one position too, where Photutils raises `TypeError` |
| `stats.to_table()` | A `DataFrame[ApertureStatsRow]`, read as `table.fwhm` | The default columns but `sky_centroid`, as a table column cannot hold a `SkyCoord` until the tables of roadmap 4.2.6; None is NaN |
| `stats.sum.unit` | `stats.unit` | The name of the unit of an `NDData` or a `CCDData`; the statistics are plain numbers in it |
| `stats.to_table(columns=[...])` | `DataFrame({"id": stats.id, "sum": stats.sum})` | [The columns are named with their values](photutils-catalog.md#choosing-the-tables-columns), with a unit where one has it |
| `stats[0]`, `stats[1:3]`, `stats[mask]`, `len(stats)`, `for one in stats` | The same | One aperture's statistics are arrays of one value and can be indexed, where Photutils raises `TypeError`; a place past the ends panics |
| `stats.ids`, `stats.n_apertures` | `stats.id`, `stats.n_positions` | Deprecated in Photutils 3.1, so not ported |
| `copy()`, `properties` | The same | None |
| `stats.isscalar` | Left out | An aperture of one position gives arrays of one value, so there is nothing to tell apart: `stats.n_positions` counts them |
| `stats.decode_flags(return_bit_values=True)` | `decode_aperture_flags(stats.flags, return_bit_values=True)` | A list for each aperture, in the order of `stats.id`, not a `dict` |

[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

## Validation

`crates/driver/tests/build/photutils.rs` checks the port against 56 calls Photutils 3.1.1 made,
which `tests/fixtures/photutils/record.py` recorded: eight for each aperture shape, five positions
each, some partly or wholly off the image, on an image with NaN and infinite pixels, with and
without an error image with NaN errors, a mask, sigma clipping by the median or the mean and the
standard deviation or `mad_std`, `ddof` and a local background. Every one of the 66 statistics of
each position, its bounding box and its flags must agree to the last bit, with Photutils recorded
on Baryon's [correctly rounded functions](array-functions.md#correct-rounding). The test also
checks the seven error messages, and the clipping and centroid flags in small cases the recorded
calls do not reach.

`stats_masked.py` recorded 50 more calls with a segmentation image, ten with each `mask_method`: an
ellipse, a circle or a rectangle at five positions, with and without an error image, a mask,
clipping and a local background. The table's 21 columns of numbers, the flags, and the cutouts
and masks of the first 20 calls must agree in the same way, and apertures chosen by id must keep
their bits.

With a sky aperture and `wcs=`, `crates/driver/tests/build/sky_apertures.rs` checks the sums,
centroids, sky centroids and sky orientations on 20 systems against Photutils within the bounds
of the [sky apertures](photutils-aperture.md#validation): the apertures' pixel positions and
sizes come through a world coordinate system that agrees with wcslib's to the last bits, not
to the bit.

The port visits the same pixels in the same order with the same arithmetic as Photutils' Cython
driver, which is why it agrees to the bit: the values are gathered row by row, summed in that
order, sorted for the order statistics, and clipped from the sorted values.
