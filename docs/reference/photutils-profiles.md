# Photutils' radial profiles and curves of growth

`photutils.profiles` is Photutils-Baryon's port of Photutils 3.1.1's profiles of one source
(roadmap 4.7.14): `RadialProfile`, the mean value in circular annuli about a centre, and three
curves of growth, the flux inside circles (`CurveOfGrowth`), ellipses
(`EllipticalCurveOfGrowth`) and squares (`EnsquaredCurveOfGrowth`) of growing size. This page
describes each, what it costs, and what differs from Photutils.
[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

```python
from math import exp

from photutils.profiles import CurveOfGrowth, EnsquaredCurveOfGrowth, RadialProfile


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((31, 31))
    for i in range(31):
        for j in range(31):
            r2 = (f64(j) - 15.3) ** 2 + (f64(i) - 14.8) ** 2
            image[i, j] = 100.0 * exp(-r2 / 8.0)
    center = (15.3, 14.8)
    profile = RadialProfile(image, center, Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]))
    profile.normalize()
    print(f"radial profile at {profile.radius}: {profile.profile}")
    growth = CurveOfGrowth(image, center, Array([1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0]))
    growth.normalize(method="max")
    half = growth.calc_radius_at_ee(Array([0.5, 0.8]))
    print(f"half the light within r = {half[0]:.4f}, 80% within {half[1]:.4f}")
    print(f"enclosed at r = 2.5: {growth.calc_ee_at_radius(2.5):.4f}")
    square = EnsquaredCurveOfGrowth(image, center, Array([1.0, 2.0, 3.0, 5.0]))
    print(f"flux in squares: {square.profile}")
```

It prints, as Photutils does:

```text
radial profile at [0.5 1.5 2.5 3.5 4.5]: [1.         0.7876282  0.48781765 0.23760877 0.09104115]
half the light within r = 2.3880, 80% within 3.6072
enclosed at r = 2.5: 0.5333
flux in squares: [ 360.04220371 1150.47991116 1865.13374044 2445.64658346]
```

## What every profile shares

Each class takes the image `data`, the centre `xycen` as `(x, y)` pixels or in an array of the two,
as [`centroid_2dg`](photutils-centroids.md) gives it, its sizes, an array of any real numbers such
as `Array.arange(26)`, and the keywords `error=None` (each pixel's 1-sigma error, an image), `mask=None` (`True` marks a pixel
to leave out), `method="exact"` and `subpixels=5`. The method says how much of each pixel an
aperture covers, as in [aperture photometry](photutils-aperture.md): `"exact"` geometry,
`"center"` (a pixel counts wholly or not at all) or `"subpixel"` (`subpixels` samples a side).
Pixels that are NaN or infinite in the data or the error are left out too, and `mask` then holds
every pixel left out.

The sizes must be at least two, increasing and not negative. Each profile is measured when it is
made: one aperture photometry per size, costing the pixels of each aperture's bounding box. An
aperture off the image measures NaN. Making a profile also reads the whole image once and keeps a
copy of it, of the error and of the mask, about 9 ms for a 2048 by 2048 image: for many sources in a
large image, a cutout about each saves that.

`normalize(method="max")` divides `profile` and `profile_error` by their largest value, or by
their sum with `method="sum"`, NaN values ignored; `normalization_value` holds what it divided
by. When that is not finite or not above 0 the profile is left as it is, with an
`AstropyUserWarning`. `unnormalize()` undoes it. `profile_error` is empty when no error image was
given.

## `RadialProfile`

`RadialProfile(data, xycen, radii)` measures the annuli between neighbouring `radii`: `radius`
is each annulus's mid radius, `area` its unmasked area in square pixels, and `profile` its flux
over its area, the mean value. The flux of an annulus is the flux of the circle of its outer
radius less that of its inner radius; a first radius of 0 makes the first annulus a circle. Its
error is the square root of the difference of the circles' squared errors, over the area.
`data_radius` and `data_profile` are the distance from the centre and the value of every
unmasked pixel between the smallest and largest radius, row by row: the profile's raw points.

### Fitting a star's width

Two shapes centred on the source are fitted to the profile's finite values, as Photutils does
with AstroPy's `TRFLSQFitter`:

| Gaussian | Moffat | What it is |
| --- | --- | --- |
| `gaussian_fit` | `moffat_fit` | The fitted model, a [`Gaussian1D` or `Moffat1D`](astrobaryon-modeling.md), its amplitude on the scale `normalize` set |
| `gaussian_profile` | `moffat_profile` | The model at each `radius` |
| `gaussian_fwhm` | `moffat_fwhm` | Its full width at half maximum, in pixels |

A Moffat has broader wings, which a star seen through the atmosphere has too; its power `alpha`
is held from 1 to 25. Each of the six is `None` when the profile has no finite value or the fit
fails, so check it before use:

```python
from math import exp

from photutils.profiles import RadialProfile


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((31, 31))
    for i in range(31):
        for j in range(31):
            r2 = (f64(j) - 15.3) ** 2 + (f64(i) - 14.8) ** 2
            image[i, j] = 100.0 * exp(-r2 / 8.0)
    profile = RadialProfile(image, (15.3, 14.8), Array([f64(k) for k in range(11)]))
    fit = profile.gaussian_fit
    if fit is not None:
        print(f"peak {fit.amplitude.value:.3f}, sigma {fit.stddev.value:.3f} px")
    width = profile.moffat_fwhm
    if width is not None:
        print(f"Moffat FWHM {width:.3f} px")
```

```text
peak 94.859, sigma 2.044 px
Moffat FWHM 4.773 px
```

The star's own sigma is 2 pixels: averaging over pixels and rings widens the profile a little.
A read of any of the six fits again, about 16 microseconds for a Gaussian and 120 for a Moffat with
25 rings, so keep the model in a variable to use it more than once.

## The curves of growth

`CurveOfGrowth(data, xycen, radii)` measures the flux inside circles of each radius,
`EllipticalCurveOfGrowth(data, xycen, radii, axis_ratio, theta=0.0)` inside ellipses of each
semimajor axis, the semiminor axis `axis_ratio` times it and the semimajor axis `theta` radians
anticlockwise from the x axis, and `EnsquaredCurveOfGrowth(data, xycen, half_sizes)` inside
squares of each half side. Every size must be above 0. `profile` is the flux, `area` the
unmasked area of each aperture, and `radius` (with `half_size` for squares) the sizes.

`calc_ee_at_radius(radius)` (`calc_ee_at_half_size` for squares) reads the curve at each size
through the monotone cubic through its finite values, SciPy's `PchipInterpolator` as Photutils
uses it, NaN outside them. `calc_radius_at_ee(ee)` (`calc_half_size_at_ee`) is the smallest
size at which the curve reaches each value: in the first interval whose ends bracket the value,
an end equal to it, else where that interval's cubic equals it; NaN where the curve never
reaches it. Both raise `ValueError` when fewer than two values of the curve are finite. Each
takes an array and gives an array, or one number and gives a number.

## Apertures and plots

`apertures` is the list of apertures a profile measured: `CircularAperture`, `EllipticalAperture`
or `RectangularAperture` for the curves of growth, and `CircularAnnulus` for `RadialProfile`,
whose first is a `CircularAperture` when the first radius is 0.

`plot(ax)` draws the profile on [`byplot`](plotting.md) axes and names them, and `plot_error(ax)`
fills the band one `profile_error` either side of it in a clear gray, or draws nothing without an
error image:

```python
fig = plt.subplots()
profile.plot(fig.axes[0], color="C1", marker="o", label="star")
profile.plot_error(fig.axes[0])
fig.savefig("profile.png")
```

`plot` takes `color`, `linewidth`, `linestyle`, `marker` and `label`, and `plot_error` `color`,
`alpha` and `label`, each as `Axes.plot` and `Axes.fill_between` do.

## How sizes are found

SciPy finds the size at an enclosed flux as an eigenvalue of the cubic's companion matrix, through
LAPACK. Baryon finds it by bisection of the interval's monotone cubic to the last bit, so the sizes
agree with Photutils' within 1e-14 relative (2.2e-15 seen), the bound the chief designer approved
(2026-12-20); every other value but a fit has Photutils' bits.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.profiles import CurveOfGrowth` | The same | None |
| `RadialProfile(data, (x, y), radii)` with a list of radii | `Array([...])` | The sizes are an array |
| `cog.calc_ee_at_radius(2.5)` of one size | The same | A number, where Photutils gives an array of no dimensions |
| A profile of `Quantity` data | Plain numbers | No units |
| A centre that is not finite | `ValueError` when the profile is made | Photutils raises when the profile is first read |
| `rp.data_profile` when the radii's box misses the image | Empty arrays | Photutils raises NumPy's error |
| `theta` as an angle `Quantity` | The same | `profile.theta` is a number of radians |
| Photutils' warnings (masked non-finite pixels, a profile that cannot be normalized or fitted) | The same | None |
| `rp.gaussian_fit` and the five like it | The same, or `None` | `None` too when the fit fails; fitted at each read, where Photutils keeps the fit |
| A Gaussian or Moffat fit to three or fewer finite points of a profile | The same call | Many curves pass through so few points, so the two can end at different ones |
| `profile.plot(ax)`, `profile.plot_error(ax)` | The same | `ax` is needed, and they return nothing |
| `print(profile)` | The fields | Not Photutils' short form |

## Validation

`crates/driver/tests/build/photutils_profiles.rs` checks these against 140 cases that
`tests/fixtures/profiles/record.py` recorded with Photutils 3.1.1: 50 radial profiles and 90 curves
of growth of circles, ellipses and squares, of noisy sources centred on and off the image, with NaN
and infinite pixels, error images, masks, every method, a first radius of 0, either normalization,
and the curves read at sizes and enclosed fluxes in and out of range. Every value has the bits of
Photutils on Baryon's [correctly rounded functions](array-functions.md#correct-rounding), but the
sizes found from an enclosed flux, which agree to 1e-14 relative. Another 40 radial profiles of
Gaussian and Moffat stars, noisy, masked in the middle or wholly blank, check the two fits: every
parameter, width and fitted value agrees with Photutils' to 1e-12 relative (8e-14 seen). In random
cases of other seeds a few fits that their noise barely held strayed further, by 7e-7 at most;
Photutils' own answer to that one moves by 3e-6 when its image changes by 1e-15 relative.
Photutils' error messages are checked too, and the page's examples run and print what the page
shows.
