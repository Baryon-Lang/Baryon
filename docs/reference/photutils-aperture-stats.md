# Photutils' aperture statistics

`ApertureStats` measures the pixels inside each aperture of an image: their sum, the usual
statistics of their values, the centroid of their light and the shape of that light as an
ellipse. It is Photutils-Baryon's port of Photutils 3.1.1's `ApertureStats` (roadmap 4.7.5), in
`photutils.aperture` beside [aperture photometry](photutils-aperture.md). It takes every
aperture shape of that page, and every statistic agrees with Photutils' to the bit on Linux.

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
    angle = stats.orientation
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
subpixels=5, ddof=0, local_bkg=None, wcs=None)` measures `data`, an `Array[f64, 2]`, inside
each position of `aperture`, any of the seven aperture shapes or a
[sky aperture](photutils-sky-apertures.md) with `wcs=`. It measures when it is made;
each statistic is then a property holding one value per position, in the order of the
positions.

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

Every statistic other than the three sums uses the pixels whose centres lie inside the aperture,
each counted whole, as Photutils does: a median or a minimum has no meaning for a fraction of a
pixel. A statistic with no pixel left is NaN.

`ApertureStats` raises `ValueError` with Photutils' messages for an `error` or `mask` whose
shape is not `data`'s, an unknown `sum_method`, `subpixels` below 1 with `"subpixel"`, a
negative `ddof`, and a `local_bkg` of another length or with a value that is not finite. Cost:
each aperture's bounding box is walked four times and its values are sorted once.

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
| `.moments`, `.moments_central` | The raw and central image moments to third order, `[k, i, j]` the sum of `y**i * value * x**j`, an `N` by 4 by 4 array |
| `.cutout_centroid`, `.centroid`, `.x_centroid`, `.y_centroid` | The centroid of the values, from the bounding box's first pixel on the image or in the image's pixels |
| `.covariance`, `.covariance_xx`, `.covariance_xy`, `.covariance_yy` | The covariance of the pixel positions weighted by value, each eigenvalue raised to at least 1/12 of a square pixel, the variance of a uniform pixel |
| `.covariance_eigvals` | Its eigenvalues, largest first |
| `.semimajor_axis`, `.semiminor_axis` | Their square roots, in pixels |
| `.fwhm` | `2 * sqrt(ln 2 * (a**2 + b**2))` for semiaxes `a` and `b` |
| `.orientation` | The angle of the major axis from `x`, counterclockwise, in degrees |
| `.sky_centroid`, `.sky_centroid_icrs` | The centroid's position on the sky, a `list[SkyCoord]` in the frame of `wcs` or in ICRS; `None` without `wcs` |
| `.sky_orientation` | The position angle of the major axis on the sky, degrees from north toward east, -90 to 90, from the covariance carried by `wcs`'s Jacobian at the centroid; `None` without `wcs` |
| `.eccentricity`, `.elongation`, `.ellipticity` | `sqrt(1 - b**2 / a**2)`, `a / b` and `1 - b / a` |
| `.ellipse_cxx`, `.ellipse_cxy`, `.ellipse_cyy` | The coefficients of the light's ellipse `cxx x**2 + cxy x y + cyy y**2 = R**2` |
| `.bbox_xmin`, `.bbox_xmax`, `.bbox_ymin`, `.bbox_ymax` | Each bounding box's first and last pixels, possibly off the image |
| `.id`, `.n_positions` | 1, 2, 3, ... and the count |
| `.flags`, `.decode_flags()` | The quality flags, and their names by `id` |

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
| `stats.sum_aper_area`, `stats.covariance`, `stats.fwhm`, `stats.orientation` | The same | Numbers in square pixels, pixels or degrees, not `Quantity` values |
| `stats.bbox` | `stats.bbox_xmin` and the other three | `BoundingBox` objects are not made |
| `stats.data_cutout`, `data_sum_cutout`, `error_sum_cutout` | Not yet built | No masked arrays yet |
| `stats.inertia_tensor` | `stats.moments_central` | Deprecated in Photutils 3.1, so not ported |
| `ApertureStats(data, sky_aperture, wcs=w)`, `stats.sky_centroid`, `sky_centroid_icrs`, `sky_orientation` | The same, with an [`astrobaryon.wcs.WCS`](astrobaryon-wcs.md) | `wcs` is needed with a [sky aperture](photutils-sky-apertures.md), a compile error without it where Photutils raises `ValueError`; without `wcs` the sky properties are `None`, not arrays of `None`; centroids are lists of `SkyCoord`; `sky_orientation` is a number of degrees within 1e-6 degrees of Photutils' |
| `segmentation_image=`, `labels=`, `mask_method=` | Not yet built | Segmentation masking comes with segmentation images, row 4.7.9 |
| `n_threads=` | Not yet built | One thread |
| `stats.to_table()`, `properties`, `copy()`, `stats[0]`, `select_id`, `select_ids`, `ids`, `n_apertures`, `isscalar` | Not yet built | Read the properties; `id` and `n_positions` are there |
| `decode_flags(return_bit_values=True)` | Not yet built | Test the bits with `&` |

[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

## Validation

`crates/driver/tests/build/photutils.rs` checks the port against 56 calls Photutils 3.1.1 made,
which `tests/fixtures/photutils/record.py` recorded: eight for each aperture shape, five positions
each, some partly or wholly off the image, on an image with NaN and infinite pixels, with and
without an error image with NaN errors, a mask, sigma clipping by the median or the mean and the
standard deviation or `mad_std`, `ddof` and a local background. Every one of the 66 statistics of
each position, its bounding box and its flags must agree to the last bit on Linux, and on macOS
still to 1e-14 of the value, or of 1 when it is smaller (roadmap 3.31.3), with Photutils recorded
on Baryon's [correctly rounded functions](array-functions.md#correct-rounding). The test also
checks the seven error messages, and the clipping and centroid flags in small cases the recorded
calls do not reach.

With a sky aperture and `wcs=`, `crates/driver/tests/build/sky_apertures.rs` checks the sums,
centroids, sky centroids and sky orientations on 20 systems against Photutils within the bounds
of the [sky apertures](photutils-aperture.md#validation): the apertures' pixel positions and
sizes come through a world coordinate system that agrees with wcslib's to the last bits, not
to the bit.

The port visits the same pixels in the same order with the same arithmetic as Photutils' Cython
driver, which is why it agrees to the bit: the values are gathered row by row, summed in that
order, sorted for the order statistics, and clipped from the sorted values.
