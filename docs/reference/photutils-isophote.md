# Photutils' isophotes

`photutils.isophote` is Photutils-Baryon's port of Photutils' elliptical isophote fitting (roadmap
4.7.13), the method of IRAF's `ellipse` task (Jedrzejewski 1987). It gives the numbers of Photutils
3.2.0, which corrected many of 3.1.1's ([what changed](#what-changed-from-photutils-311)), under
its names, which replaced those of 3.1.1 and of Baryon 0.5.0 ([old and new
names](#names-since-050)). An *isophote* is a curve of constant brightness; on a galaxy's image it
is close to an ellipse. `Ellipse.fit_image` fits a list of them, from a first ellipse outward and
then inward to the centre, and measures each one's brightness, shape and errors. This page
describes the fit, the `Isophote` and `IsophoteList` it gives, and the pieces it is built from: the
geometry of an ellipse, sampling an image along it, and harmonic fits. What is still to come is
listed under [Coming](#coming). [Photutils-Baryon coverage](photutils-coverage.md) lists every
public name of Photutils and what Baryon has for it.

```python
from math import exp

from astrobaryon import units as u
from photutils.isophote import Ellipse, EllipseGeometry


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((80, 80))
    for i in range(80):
        for j in range(80):
            dx = f64(j) - 40.0
            dy = f64(i) - 40.0
            image[i, j] = 1000.0 * exp(-(dx * dx + 4.0 * dy * dy) / 400.0)
    ellipse = Ellipse(image, EllipseGeometry(40.0, 40.0, 20.0, 0.4, 0.0 * u.deg))
    isolist = ellipse.fit_image(max_sma=40.0)
    print(f"{len(isolist)} isophotes")
    sma = isolist.sma
    intensity = isolist.intensity
    ellipticity = isolist.ellipticity
    for k in range(0, sma.shape[0], 6):
        print(f"sma {sma[k]:.2f}: intensity {intensity[k]:.3f}, ellipticity {ellipticity[k]:.4f}")
    table = isolist.to_table()
    print(f"orientation at sma {table.sma[20]:.2f}: {table.orientation[20]:.2f} degrees")
```

It prints, as Photutils does:

```text
47 isophotes
sma 0.00: intensity 999.965, ellipticity 0.0000
sma 0.86: intensity 996.703, ellipticity 0.6517
sma 1.53: intensity 991.892, ellipticity 0.5022
sma 2.70: intensity 979.998, ellipticity 0.5044
sma 4.79: intensity 943.085, ellipticity 0.5043
sma 8.48: intensity 833.753, ellipticity 0.4990
sma 15.03: intensity 567.688, ellipticity 0.4993
sma 26.62: intensity 169.982, ellipticity 0.4994
orientation at sma 3.27: 0.16 degrees
```

The galaxy is twice as long along x as along y, so its isophotes have ellipticity 0.5 and
orientation 0; the fit finds them from a first guess of 0.4. `to_table` gives Photutils'
main columns, with the angles in degrees. The first isophote, of semimajor axis 0, is the central
pixel, and the innermost ellipses, a pixel or so across, are poorly defined.

## `Ellipse` and `fit_image`

`Ellipse(image, geometry=None, threshold=0.1, mask=None)` holds the image and the first
ellipse, an `EllipseGeometry`; without one, the ellipse about the image's middle,
`((columns - 1) / 2, (rows - 1) / 2)`, of semimajor axis 10, ellipticity 0.2 and orientation 0.
`mask` marks pixels to leave out.

`ellipse.fit_image(sma_start=None, min_sma=0.0, max_sma=None, step=None, convergence=0.05,
miniters=10, maxiters=50, min_valid_fraction=0.7, max_gradient_rel_err=0.5, sclip=None, n_clip=None,
integration_mode="bilinear", linear_growth=None, max_iterative_sma=None, fix_center=False,
fix_orientation=False, fix_ellipticity=False, *, max_center_shift=None, sigma_clip=None)` fits
isophotes as Photutils does:

1. From `sma_start` (the first ellipse's own by default) outward, each `step` farther: a fraction of
   the semimajor axis, or pixels when `linear_growth`. Both are the first ellipse's `step` and
   `linear_growth` by default, 0.1 and a fraction. Each isophote starts from the last one's ellipse.
2. Each fit samples the ellipse, fits the first and second harmonics of the intensity round it, and
   corrects the centre, the orientation or the ellipticity, whichever has the largest harmonic,
   until that harmonic is below `convergence` times the scatter (after at least `miniters`
   iterations, twice that for the first isophote, and at most `maxiters`). A correction that undoes
   the last one of the same parameter is halved. Parameters fixed with `fix_center`,
   `fix_orientation` and `fix_ellipticity`, or by the first ellipse, are never corrected.
3. The way out ends at `max_sma`. It ends sooner at an isophote with too few samples, and after two
   in a row whose fit diverged or whose gradient's relative error is above `max_gradient_rel_err`:
   with `max_sma` the rest are then measured along the last ellipse without fitting, and without it
   there are no more. Past `max_iterative_sma`, isophotes are measured without fitting.
4. Then from the first isophote inward to `min_sma`, and the central pixel when `min_sma` is 0.

The result is an `IsophoteList` sorted by semimajor axis. With every parameter fixed, or when
no first fit means anything, it is empty, with an `AstropyUserWarning`. The `Ellipse` keeps its own
first ellipse, so one call's settings do not reach the next. Pixels of NaN or infinity are left out
like masked ones, with a warning when the `Ellipse` is made.

`sigma_clip`, a `SigmaClip` of `astrobaryon.stats`, leaves out the samples of each ellipse that a
star, a cosmic ray or a companion spoils; without one nothing is clipped. `sclip` and `n_clip` are
the older way to ask, which Photutils 3.2.0 deprecates: `n_clip=3, sclip=2.5` is
`sigma_clip=SigmaClip(2.5, maxiters=3, cenfunc="mean")`. Clipping lowers the number of samples
kept, so lower `min_valid_fraction` too where it takes many.

`max_center_shift` keeps every isophote's centre within that many pixels of the first ellipse's. A
neighbour's light pulls the centres of the outer isophotes towards it; `fix_center` would stop
that by not fitting the centre at all, and this only by stopping it at the limit, where the rest of
that isophote's fit holds it. The next isophote's centre is free again.

`fit_image` raises `ValueError` for an unknown `integration_mode`, a `maxiters` below 1, a first
semimajor axis that is not above 0 or is outside `min_sma` to `max_sma`, a limit of NaN, a
`step` that does not take the axis outward, a `max_center_shift` that is negative or NaN, and
`sigma_clip` together with `sclip` or `n_clip`.

`ellipse.fit_isophote(sma, ...)` fits one isophote, with the same keywords, from the first
ellipse or from the last of `isophote_list`; Baryon does not add it to the list. It has no
`max_gradient_rel_err`, which only says when `fit_image` stops, and its settings after
`min_valid_fraction` are passed by name. With none of the three `fix_` settings, what the starting
ellipse itself holds stays held.

Each isophote's `stop_code` says why its fit stopped:

| Code | Meaning |
| --- | --- |
| 0 | Converged |
| 1 | Fewer than `min_valid_fraction` of the samples could be kept: the rest were off the image, masked or clipped |
| 2 | `maxiters` reached: the fit with the smallest harmonic |
| 3 | Too few samples to fit; the isophote is not valid and is not kept |
| 4 | Measured without fitting |
| 5 | The fit diverged: the isophote is measured along the ellipse next to it |

### Measuring along given ellipses

`ellipse.measure_isophotes(isophotes, *, sigma_clip=None, integration_mode="bilinear", step=None,
linear_growth=None)` measures the image along ellipses that are already known and fits nothing. They
are an `IsophoteList`, or a `list[EllipseGeometry]` of your own. The usual reason is colour: fit the
isophotes in the deepest band, measure the others along the same ones, and each band's profile is of
the same places.

```python
from math import exp, hypot, log10

from photutils.isophote import Ellipse, EllipseGeometry
from astrobaryon import units as u


def band(brightness: f64, scale: f64) -> Array[f64, 2]:
    """A galaxy twice as long along x as along y, `scale` pixels to a fall by e."""
    image: Array[f64, 2] = Array.zeros((101, 101))
    for y in range(101):
        for x in range(101):
            image[y, x] = brightness * exp(-hypot(x - 50.0, 2.0 * (y - 50.0)) / scale)
    return image


def main() -> Raises[None, ValueError]:
    """The colour of a galaxy that is redder in the middle."""
    red = Ellipse(band(1000.0, 10.0), EllipseGeometry(50.0, 50.0, 10.0, 0.4, 0.0 * u.deg))
    blue = Ellipse(band(400.0, 12.0))
    isolist = red.fit_image(min_sma=5.0, max_sma=40.0, step=0.5)
    found = blue.measure_isophotes(isolist)
    for k in range(len(isolist)):
        colour = -2.5 * log10(found[k].intensity / isolist[k].intensity)
        print(f"sma {isolist[k].sma:5.2f}: blue - red {colour:.2f} mag")
```

It prints:

```text
sma  6.67: blue - red 0.87 mag
sma 10.00: blue - red 0.81 mag
sma 15.00: blue - red 0.72 mag
sma 22.50: blue - red 0.59 mag
sma 33.75: blue - red 0.38 mag
```

The result is an `IsophoteList` sorted by semimajor axis, with stop code 4, `n_iter` 0 and NaN for
the errors of the geometry, which was not fitted. One of semimajor axis 0 is the pixel at its
centre, code 0; an ellipse without a sample, such as one off the image, has an intensity of NaN and
code 3. `step` and `linear_growth` set the ring that `"mean"` and `"median"` read, each ellipse's
own otherwise. `ValueError` for a `step` that is not above 0, an unknown `integration_mode`, or an
ellipse of your own that cannot be sampled.

## `Isophote` and `IsophoteList`

An `Isophote` has the ellipse, `.sma`, `.ellipticity`, `.orientation`, `.x_center` and `.y_center`
(the central pixel's `ellipticity` and `orientation` are 0), and what was measured on it:

| Field | Gives |
| --- | --- |
| `.intensity`, `.intensity_err` | The mean intensity of the samples, and its error |
| `.rms`, `.pixel_stddev` | The samples' standard deviation, and that times the root of the sector area |
| `.gradient`, `.gradient_err`, `.gradient_rel_err` | The radial gradient, its error and its relative error |
| `.x_center_err`, `.y_center_err`, `.orientation_err`, `.ellipticity_err` | The geometry's errors, from the harmonic fit |
| `.a3`, `.b3`, `.a4`, `.b4` | The third and fourth harmonics, the ellipse's departure from an ellipse (boxy or discy) |
| `.a3_err`, `.b3_err`, `.a4_err`, `.b4_err` | Their errors |
| `.total_flux_ellipse`, `.n_pixels_ellipse`, `.total_flux_circle`, `.n_pixels_circle` | The flux and unmasked pixels inside the ellipse, and inside the circle of radius `sma` |
| `.sector_area`, `.n_data`, `.n_discarded` | The mean sector area, and the samples kept and left out |
| `.n_iter`, `.stop_code`, `.valid` | The fit's iterations, its stop code and whether it is usable |
| `.values`, `.sampled_coordinates()`, `.geometry` | The samples, their image coordinates, and a copy of the ellipse |
| `.step`, `.linear_growth` | The step of the fit, a fraction of the axis or pixels |

A number that was not or could not be measured is NaN, as in Photutils 3.2.0: the central pixel's
`rms`, areas, fluxes and pixel counts, and the errors and deviations where their fit fails. Test it
with `isnan(iso.rms)`: 3.1.1 and Baryon 0.5.0 gave None, so a test `iso.rms is None` left from them
is now always false. The counts of pixels are floats for that reason. `iso.fix_geometry(other)`
gives an isophote `other`'s ellipse. `iso.to_aperture()` is that ellipse as an
[`EllipticalAperture`](photutils-aperture.md), to measure or draw it; `ValueError` for the central
pixel.

### What the errors mean

An error is how far the number would scatter if the image were taken again with other noise. It
takes the noise of the pixels to be independent and equally large, and measures it from the scatter
of the samples about the fitted harmonics. Neighbouring samples of `"bilinear"` and
`"nearest_neighbor"` read some of the same pixels, so there are fewer independent numbers than
samples; the errors allow for that by adding up what each pixel, not each sample, contributes.
Photutils 3.1.1 and Baryon 0.5.0 counted every sample, and gave errors that were too small.

Sixty made galaxies with known noise, ellipticity 0.35, fitted at semimajor axes of 6 and 25 pixels,
show how far to trust them. The table gives the stated errors of the centre, the ellipticity and the
position angle over the real scatter of the fits, so 1 is right and below 1 is too small:

| `integration_mode` | At 6 pixels | At 25 pixels |
| --- | --- | --- |
| `"bilinear"` | 0.91 to 1.01 (0.5.0: 0.71 to 0.78) | 1.06 to 1.21 (0.5.0: 0.89 to 0.99) |
| `"mean"`, `"median"` | Read bilinearly | Up to 1.8 |
| `"nearest_neighbor"` | 1.7 to 3.8 | 1.7 to 3.8 |

`.intensity_err` is the error of the mean along that one ellipse. The brightness at a semimajor axis
scatters about twice as much from image to image, because the fitted ellipse moves too.

An `IsophoteList` is used as a list: `isolist[0]` and `isolist[-1]` are its isophotes themselves,
`len(isolist)` counts them, `for iso in isolist:` goes through them, and `isolist[2:5]` and `isolist
+ other` are lists of copies. `isolist[1] = iso`, `del isolist[1]`, `.insert(1, iso)` and
`.extend(other)` change it. `.isophotes` is the `list[Isophote]` it holds. Each field above, `sma`
to `b4_err`, is also a property of the list, an array with one value per isophote: whole numbers for
`n_data`, `n_discarded`, `n_iter` and `stop_code`, booleans for `valid`, so that
`isolist.sma[isolist.valid]` chooses the usable ones, and floats for the rest. `.properties` lists
the names of these properties, as the older `.get_names()` does, and `.default_columns` those that
`to_table` writes. `.sort()` sorts by semimajor axis, `.append(iso)` adds one and
`.get_closest(sma)` gives a copy of the nearest, or raises `ValueError` for an empty list.

`isolist.to_table()` is a `DataFrame[IsophoteRow]`, one row per isophote, and `iso.to_table()` one
of a single row. The columns are Photutils' main ones: `sma`, `intensity`, `intensity_err`,
`ellipticity`, `ellipticity_err`, `orientation` and `orientation_err` in degrees, `gradient`,
`gradient_err`, `gradient_rel_err`, `x_center`, `x_center_err`, `y_center`, `y_center_err`,
`n_data`, `n_discarded`, `n_iter` and `stop_code`. The angles are plain numbers, so an aperture
along an isophote takes `theta=table.orientation[k] * u.deg`.

`IsophoteList.from_table(table, *, step=0.1, linear_growth=False)` is the way back: the isophotes of
a `DataFrame[IsophoteRow]`, such as one that `DataFrame.read_csv("isophotes.csv")` reads after
`isolist.to_table().to_csv("isophotes.csv")` wrote it. They have no samples, `valid` is True and
what the table does not hold, such as `rms` and the harmonics, is NaN. They serve `make_model_image`
and `measure_isophotes`. `ValueError` names the column and row of a `sma` below 0, an `ellipticity`
below 0 or from 1 up, a place or angle that is not finite, or an infinite error of an angle.

## `make_model_image` and `build_ellipse_model`

`isolist.make_model_image(shape, *, fill_value=0.0, high_harmonics=False, sma_interval=0.1)` draws a
model image of `shape`, a `(rows, columns)` tuple, from the isophotes, as Photutils does.
`build_ellipse_model(shape, isolist, fill=0.0, high_harmonics=False, sma_interval=0.1)` is the same
function by its older name, which Photutils 3.2.0 deprecates and Baryon keeps. Each of intensity,
ellipticity, position angle and centre is smoothed along the semimajor axis by a least-squares cubic
spline, SciPy's `LSQUnivariateSpline`, with knots at the semimajor axes of all but the first two and
last two isophotes, and evaluated every `sma_interval` pixels and at the last isophote. The position
angle is followed through half turns, so a galaxy near 0 or 180 degrees does not swing round between
two isophotes. Each of those ellipses is walked round in steps of about 0.75 pixels and its
intensity spread over the four pixels about each point by bilinear weights; every pixel is the
weighted mean of what reached it, and `fill_value` where nothing did. The central pixel is the
central isophote's. `high_harmonics` adds the third and fourth harmonic deviations. Subtracting the
model from the image shows what the ellipses do not describe, such as a bar, a dust lane or a
companion.

Isophotes whose intensity is not finite are left out. Both raise `ValueError` for
fewer than 4 of the others, for semimajor axes that do not increase, a negative number of rows or
columns, an `sma_interval` that is not above 0, and `high_harmonics` with a gradient that is not
finite.

### Fitting cost

Each fit iteration samples the ellipse twice or three times (for the gradient), about `2 pi a`
samples for semimajor axis `a`, and fits five harmonics by linear least squares; a fit takes 10 to
50 iterations, and an image a few tens of isophotes. Each isophote also sums the pixels inside it
once. The 61 isophotes of a galaxy of 400 by 400 pixels take, in seconds on one core of a shared
cloud machine (Linux, `--release`):

| `integration_mode` | Baryon | Baryon 0.5.0 | Photutils 3.2.0 | Photutils 3.1.1 |
| --- | --- | --- | --- | --- |
| `"bilinear"` | 0.025 | 0.102 | 0.309 | 1.57 |
| `"mean"` | 0.148 | 0.934 | 0.951 | over 9 |
| `"median"` | 0.173 | 0.974 | 0.957 | over 9 |

## Sampling an ellipse

The fit is built from samples of the image along an ellipse and harmonic fits to them, which
can also be used alone. On the same galaxy, a sample along the first ellipse:

```python
from math import exp

from astrobaryon import units as u
from photutils.isophote import EllipseGeometry, EllipseSample, fit_first_and_second_harmonics


def main() -> Raises[None, ValueError | RuntimeError]:
    image: Array[f64, 2] = Array.zeros((80, 80))
    for i in range(80):
        for j in range(80):
            dx = f64(j) - 40.0
            dy = f64(i) - 40.0
            image[i, j] = 1000.0 * exp(-(dx * dx + 4.0 * dy * dy) / 400.0)
    geometry = EllipseGeometry(40.0, 40.0, 20.0, 0.4, 0.0 * u.deg)
    for mode in ["bilinear", "mean"]:
        sample = EllipseSample(image, 20.0, geometry=geometry, integration_mode=mode)
        sample.update()
        print(f"{mode}: {sample.n_valid} samples, mean {sample.intensity:.4f}")
        gradient = sample.gradient
        if gradient is not None:
            print(f"gradient {gradient:.4f}")
        values = sample.values
        fit = fit_first_and_second_harmonics(values[0, :], values[2, :])
        c = fit.coefficients
        print(f"harmonics {c[0]:.4f} {c[1]:.4f} {c[2]:.4f} {c[3]:.4f} {c[4]:.4f}")
    try:
        EllipseSample(image, 20.0, integration_mode="spline")
    except ValueError as error:
        print(error.message)
```

It prints, as Photutils does:

```text
bilinear: 96 samples, mean 291.0264
gradient -32.7106
harmonics 283.1321 -0.0116 0.0806 -0.1381 61.7227
mean: 39 samples, mean 293.4679
gradient -32.8919
harmonics 283.8599 0.0627 -0.0718 -0.6415 62.1336
integration_mode must be one of 'bilinear', 'nearest_neighbor', 'mean' or 'median', got 'spline'
```

The circle-like ellipse of ellipticity 0.4 crosses brighter light near the x axis: the large
`cos(2 phi)` amplitude, 62, is what the fitter uses to make the ellipse longer.

## `EllipseGeometry`

`EllipseGeometry(x_center, y_center, sma, ellipticity, orientation, step=0.1, linear_growth=False,
fix_center=False, fix_orientation=False, fix_ellipticity=False)` is an ellipse centred on
(`x_center`, `y_center`), in pixels, with semimajor axis `sma` pixels, `ellipticity` (1 less the
ratio of the minor axis to the major) and `orientation`, the angle of the major axis
counterclockwise from the x axis: `30.0 * u.deg`, or an angle in any other unit. A number without a
unit is an error. `step` is the step to the next isophote: pixels with `linear_growth`, a fraction
of `sma` otherwise.

| Method or field | Gives |
| --- | --- |
| `.x_center`, `.y_center`, `.sma`, `.ellipticity`, `.step`, `.linear_growth` | The arguments |
| `.orientation` | The angle, in degrees whatever unit it was given in; to turn an ellipse, make another one |
| `.fix` | Whether a fit holds the centre's x and y, the orientation and the ellipticity fixed, a `list[bool]` |
| `.radius(angle)` | The ellipse's radius at the polar angle `angle` from its major axis |
| `.to_polar(x, y)` | The radius and the polar angle in [0, 2 pi) of the point (`x`, `y`) |
| `.bounding_ellipses()` | The semimajor axes of the ring half a step either side |
| `.initialize_sector_geometry(phi)` | The four corners of the ring's sector about `phi`, as x and y lists; it also sets `.sector_area` and the next sector's width |
| `.sector_angular_width`, `.polar_angle_sector_limits()` | The next sector's width, and the first and last polar angle of the last one, in radians from the major axis |
| `.initial_polar_angle`, `.initial_polar_radius` | Where sampling with an area integrator starts, in radians and pixels |
| `.centerer_threshold` | The `threshold` that `find_center` was last given |
| `.to_aperture()` | The ellipse as an [`EllipticalAperture`](photutils-aperture.md); `ValueError` for a `sma` that is not above 0 or an `ellipticity` of 1 or more |
| `.update_sma(step)`, `.reset_sma(step)` | The next semimajor axis outward, and the first one inward with its step |
| `.find_center(image, threshold=1.0, verbose=True)` | Moves the centre to the best peak in the 11 by 11 pixels about it, as below |

`find_center` scores each pixel near the centre (the image's centre when the ellipse's is off the
image) by the mean of the image round a circle of 4 pixels about it less the mean round one of 8,
over the root of the sum of the two samples' variances, and moves the centre to the best pixel when
its score is above `threshold`. A centre of NaN raises `ValueError`. `verbose` is accepted and logs
nothing. `Ellipse(image, geometry, threshold=...)` only stores its `threshold`; call `find_center`
yourself, as in Photutils.

The geometry keeps state as Photutils' does: sampling with an area integrator changes its
sector width, and the next sampling starts from it.

## `EllipseSample`

`EllipseSample(image, sma, x_center=None, y_center=None, step=0.1, ellipticity=0.2, orientation=0.0
* u.rad, sclip=None, n_clip=None, linear_growth=False, integration_mode="bilinear", geometry=None,
mask=None, *, sigma_clip=None)` samples `image` along the ellipse of semimajor axis `sma`. With
`geometry` it uses a copy of that ellipse with this axis; otherwise the ellipse about (`x_center`,
`y_center`), each the image's centre when it is not given. `mask` marks pixels to leave out, and so
do NaN and infinity.

Samples are taken from a small polar angle round the ellipse, one pixel of arc apart (or one
sector apart), each read by the integrator `integration_mode`, a string or the constant of
`photutils.isophote` that holds it:

| `integration_mode` | Each sample is |
| --- | --- |
| `"bilinear"`, `BILINEAR` | The bilinear interpolation of the four pixels about the point |
| `"nearest_neighbor"`, `NEAREST_NEIGHBOR` | The value of the pixel whose centre is nearest the point |
| `"mean"`, `MEAN` | The mean of the pixels of the ring's sector about the point; a ring narrower than 2 pixels is read bilinearly, a point at a time |
| `"median"`, `MEDIAN` | The median of those pixels, the same way |

A sample off the image or touching a masked pixel is skipped. `sigma_clip`, or `sclip`
and `n_clip`, then leaves out the samples far from the others, as in
[`fit_image`](#ellipse-and-fit_image).

| Method or property | Gives |
| --- | --- |
| `.extract()` | Takes the samples once and gives them: three rows, the polar angles, the radii and the intensities |
| `.update(fixed_parameters=None)` | Takes the samples if not yet taken, and measures `.intensity` and the gradient |
| `.values` | The samples, as `extract` gives them |
| `.intensity` | The samples' mean; NaN with none |
| `.gradient`, `.gradient_err`, `.gradient_rel_err` | The intensity's change per pixel of semimajor axis, measured from the ellipse 10% farther out (or 20%, where that says nothing), its error, and its error over its size; None where Photutils has None |
| `.sector_area` | The mean area one sample stands for, square pixels |
| `.n_total`, `.n_valid` | How many samples were tried, and kept |
| `.coordinates()` | The image x and y of each sample |
| `.geometry` | A copy of the ellipse |
| `.sigma_clip`, `.sclip`, `.n_clip` | The clipper, or None; its `sigma`, 3 without one; and its `maxiters`, 0 without one |

`EllipseSample` raises `ValueError` for an unknown `integration_mode`, a mask of another shape, an
`sma` that is not above 0, numbers that are not finite, and an `ellipticity` of 1 or more. An
ellipse whose longest radius, `sma` or, for an `ellipticity` below 0, `sma * (1 - ellipticity)`, is
above 100,000 pixels and ten times the image's rows and columns together is taken to miss the image,
and tries no samples.

## Harmonic fits

| Name | Gives |
| --- | --- |
| `first_and_second_harmonic_function(phi, c)` | `c[0] + c[1] sin(phi) + c[2] cos(phi) + c[3] sin(2 phi) + c[4] cos(2 phi)` at each angle |
| `fit_first_and_second_harmonics(phi, intensities)` | Those five coefficients fitted to the samples, a `HarmonicFit` |
| `fit_upper_harmonic(phi, intensities, order)` | `c[0] + c[1] sin(order phi) + c[2] cos(order phi)` fitted, a `HarmonicFit` |

A `HarmonicFit` holds `.coefficients` and `.covariance`, the inverse of the fit's normal matrix,
which times the residuals' variance gives the coefficients' covariance; None where that matrix is
singular. The fits are linear least squares, so there is no starting guess and nothing to converge.
They raise `RuntimeError` when there are fewer samples than coefficients, and when `phi` and
`intensities` differ in length.

### Sampling cost

One sample costs a few operations with the point integrators, and the sector's pixels with the
area integrators; an ellipse of semimajor axis `a` takes about `2 pi a` samples, or about
`2 pi / 0.2` with area integrators. `update` samples the ellipse farther out once more, or twice.

## Names since 0.5.0

Photutils 3.2.0 gave most values of an isophote, and most settings of the fit, a new name, and will
drop the old ones in 4.0. Baryon 0.5.0 had the old names; it now has the new ones only. An old name
is an error whose note says the new one. The numbers are the same, but for the angles, which have a
unit.

| Where | 0.5.0 | Now |
| --- | --- | --- |
| `Isophote`, `IsophoteList` | `intens`, `int_err` | `intensity`, `intensity_err` |
| | `eps`, `ellip_err` | `ellipticity`, `ellipticity_err` |
| | `pa`, `pa_err`, numbers of radians | `orientation`, `orientation_err`, angles in degrees: `iso.orientation.to(u.rad).value` is the old number |
| | `x0`, `x0_err`, `y0`, `y0_err` | `x_center`, `x_center_err`, `y_center`, `y_center_err` |
| | `grad` | `gradient` |
| | `pix_stddev` | `pixel_stddev` |
| | `sarea` | `sector_area` |
| | `n_flag` | `n_discarded` |
| | `tflux_e`, `tflux_c` | `total_flux_ellipse`, `total_flux_circle` |
| | `npix_e`, `npix_c` | `n_pixels_ellipse`, `n_pixels_circle` |
| The columns of `to_table()` | `intens`, `intens_err` | `intensity`, `intensity_err` |
| | `pa`, `pa_err` | `orientation`, `orientation_err`, numbers of degrees as before |
| | `grad` | `gradient` |
| | `x0`, `x0_err`, `y0`, `y0_err` | `x_center`, `x_center_err`, `y_center`, `y_center_err` |
| | `n_flag` | `n_discarded` |
| `fit_image`, `fit_isophote` | `sma0`, `minsma`, `maxsma` | `sma_start`, `min_sma`, `max_sma` |
| | `conver` | `convergence` |
| | `minit`, `maxit` | `miniters`, `maxiters` |
| | `fflag` | `min_valid_fraction` |
| | `maxgerr` | `max_gradient_rel_err`; gone from `fit_isophote`, which did not use it |
| | `integrmode` | `integration_mode` |
| | `linear` | `linear_growth` |
| | `maxrit` | `max_iterative_sma` |
| | `fix_pa`, `fix_eps` | `fix_orientation`, `fix_ellipticity` |
| | `going_inwards` | Gone from `fit_isophote`, which did not use it |
| `EllipseGeometry` | `x0`, `y0`, `eps`, `astep`, `fix_pa`, `fix_eps` | `x_center`, `y_center`, `ellipticity`, `step`, `fix_orientation`, `fix_ellipticity` |
| | `pa`, a number of radians | `orientation`, an angle with a unit: `0.5 * u.rad` for `0.5` |
| `EllipseSample` | `x0`, `y0`, `eps`, `astep`, `integrmode` | `x_center`, `y_center`, `ellipticity`, `step`, `integration_mode` |
| | `position_angle`, a number of radians | `orientation`, an angle with a unit |
| | `.mean` | `.intensity` |
| | `.actual_points`, `.total_points` | `.n_valid`, `.n_total` |

## What changed from Photutils 3.1.1

Photutils 3.2.0, of December 2026, says that these results of 3.1.1 were wrong. Baryon 0.5.0 gave
3.1.1's; since roadmap 4.7.65 Baryon gives 3.2.0's.

| In 3.1.1 and Baryon 0.5.0 | Now, as in 3.2.0 |
| --- | --- |
| Errors with `"bilinear"` and `"nearest_neighbor"` are too small, because samples that share pixels count as independent | They grow by about 20%, and those of ellipses a few pixels across by more; the gradient's error shrinks there |
| `"nearest_neighbor"` reads the wrong pixel for half of the points, so centres are off by about 0.5 pixel | Off by 0.02 pixel on 60 made galaxies |
| `find_center` gives a centre about half a pixel too large in x and y | The nearest pixel |
| `"bilinear"` reads the start of the ellipse twice | Once |
| `"mean"` and `"median"` have wrong sector areas near angles of 0 and pi | The right areas |
| The gradient comes from the next step of the fit, however large | From 10% or 20% farther out |
| One isophote with an uncertain gradient ends the fit | Two in a row do, so fits reach farther out |
| The errors of the intensity, `rms`, `pix_stddev` and `gradient_err` divide by the number of samples | By one less |
| A faint galaxy often gives an empty list with a warning | It is more often fitted; an image with no galaxy may give isophotes that follow the noise |
| `Ellipse(image)` without a `geometry` starts half a pixel off the image's middle, at 90 degrees | At the middle, at 0 degrees; a noisy image can give other isophotes |
| A fixed ellipticity of 0 becomes 0.05 | It stays 0 |
| `fix_center`, `fix_pa`, `fix_eps` and `linear` stay in force for the next call | They end with the call |
| A pixel of NaN spoils the isophotes that cross it | It is left out |
| A masked central pixel raises `IndexError` | Its isophote has an intensity of NaN |
| A number that was not measured, such as the central pixel's `rms`, is None | NaN |
| Baryon 0.5.0: a list's `n_data`, `n_flag`, `n_iter` and `stop_code` are floats, and `valid` is 1.0 or 0.0 | Whole numbers, and booleans |
| An `x0` or `y0` of 0 in `EllipseSample` means the image's centre | It means 0 |
| `build_ellipse_model` swings round where the position angle passes 0 or 180 degrees, leaves out the last isophote, and draws `fill` where the model is 0 | It does none of these |

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.isophote import EllipseGeometry, EllipseSample` | The same | None |
| `iso.intensity`, `iso.ellipticity`, `iso.orientation`, `iso.x_center` | The same | None; the names of 3.1.1, such as `iso.intens`, are [errors that say the new one](#names-since-050) |
| `table['intensity']`, `table['orientation']` | The same, or `table.intensity`, `table.orientation` | The angles are plain numbers of degrees |
| `EllipseSample(np.ma.masked_array(data, mask=m), sma)` | `EllipseSample(data, sma, mask=m)` | A mask is its own argument |
| `EllipseSample(data, sma, integration_mode="spline")` | `ValueError` when made | Photutils raises `KeyError` when sampling |
| `coeffs, cov = fit_first_and_second_harmonics(phi, values)` | `fit = fit_first_and_second_harmonics(phi, values)`, then `fit.coefficients`, `fit.covariance` | A struct, not a pair; `RuntimeError` where Photutils raises `ValueError` |
| `sample.values[0]` | The same | None |
| `geometry.fix` | A `list[bool]` | Not an array |
| `Ellipse(np.ma.masked_array(data, mask=m))` | `Ellipse(data, mask=m)` | A mask is its own argument |
| `Ellipse(data, geometry=g)` | The same | Both leave `g` as it was |
| `isolist[k]`, `len(isolist)`, `for iso in isolist` | The same | None |
| `isolist[2:5]`, `isolist + other`, `isolist.extend(other)` | The same | The isophotes are copied, where Photutils shares them |
| `isolist += other` | `isolist.extend(other)` | `+=` on the list copies it all again |
| `iso.sample` | `iso.values`, `iso.geometry`, `iso.sampled_coordinates()` | An isophote keeps its samples, not the image |
| `isolist.to_table()`, `iso.to_table()` | The same, a `DataFrame[IsophoteRow]` | The main columns only, read as `table.sma`; angles are plain numbers of degrees |
| `print(iso)`, `print(isolist)`, `repr(isolist)` | The same, `f"{isolist!r}"` for `repr` | A table prints as a [`DataFrame`](dataframes.md) does |
| `fit_image(sigma_clip=clip)`, `measure_isophotes(isolist)` | The same | None |
| `measure_isophotes([iso, geometry])` | `measure_isophotes([iso.geometry, geometry])` | A list holds one type |
| `isolist.make_model_image(image.shape)` | The same | None |
| `IsophoteList.from_table(table)` | The same, of a `DataFrame[IsophoteRow]` | All of the main columns; for the five of the ellipse alone, make a `list[EllipseGeometry]` |
| `isolist.to_table(columns="all")` | `DataFrame({"sma": isolist.sma, "rms": isolist.rms})`, with the columns wanted | [The columns are named with their values](photutils-catalog.md#choosing-the-tables-columns) |
| `INTEGRATORS` | Not provided | A dictionary of Photutils' internal classes; `integration_mode` takes their names |
| `build_ellipse_model(image.shape, isolist)` | The same | None |
| `Isophote(sample, n_iter, valid, stop_code)`, `EllipseFitter`, `CentralPixel` | Made by `fit_image` and `fit_isophote` only | The central pixel is an `Isophote` of semimajor axis 0 |
| `fit_isophote(..., isophote_list=lst)` | Fits from `lst`'s last ellipse | Does not add to `lst` |
| `fit_image` warnings (everything fixed, no meaningful fit) | The same | None |
| `EllipseSample(data, sma).n_total` with `sma` past 100,000 and ten times the image's rows and columns together | 0 | Photutils counts each point it tries off the image |

## Validation

`crates/driver/tests/build/isophote.rs` checks `fit_image` against 40 fits that
`tests/fixtures/isophote/record.py` recorded with Photutils 3.2.0: galaxies of 40 to 60 pixels a
side, a mask in one of four, every integrator, fixed parameters, linear and geometric steps, inner
and outer limits and `max_iterative_sma`. Every isophote's quantities agree to 1 part in 10⁶, and 7
model images to 1 in 10⁸; `find_center` finds Photutils' centre from five starts on each image. It
also checks 60 samples, every mean, gradient, error and sector area to 1 part in 10¹² and every
harmonic fit to 1 in 10¹¹, and [each fault in the table above](#what-changed-from-photutils-311).

What Photutils 3.2.0 added is checked in twenty of the same galaxies, recorded by
`record_options.py`: 660 isophotes fitted with a random clipper (three in four), `grow`, `mad_std`
and one-sided limits included, and a random limit on the centre (two in three), which holds 247 of
them, agree to 1 part in 10⁷; 160 ellipses measured without a fit agree to 1 in 10⁹.
`record_lists.py` records the rest: the model, the table read back, and the printed text.

**Some isophotes have no digits to compare.** A fit samples along the ellipse that the last round
gave, so in the faint outskirts, or for a nearly round galaxy, the last bit of one pixel can decide
where it ends. When every pixel is changed by one part in 10¹⁴, Photutils 3.2.0 gives other numbers
for 36 of the isophotes above, which the test leaves out. On the nine galaxies of the
[benchmark](../../bench/photutils/galaxies/README.md) Baryon differs from 3.2.0 by more than 1 part
in 10⁶ in 75 of 485 isophotes, and each of the 75 is one where 3.2.0 differs from itself in that
way.

**Against IRAF.** Photutils checks its fit against tables from IRAF's `ellipse` task, on images in
the photutils-datasets repository that Baryon does not copy. `fit_image` of `synth_highsnr.fits`,
checked by hand, has 69 isophotes, all within 6 parts in 10⁵ of 3.2.0's. Outside 3 pixels they are
within 0.03% of IRAF's `synth_highsnr_table.fits` in intensity, 0.0002 in ellipticity, 0.05 degrees
in orientation and 0.002 pixels in the centre, closer than 0.5.0 was in shape and angle.

**Against the truth.** On 60 noisy exponential galaxies whose centre is known, the mean of the
centres found is right to 0.006 pixel with `"bilinear"`, 0.014 with `"mean"` and `"median"` and 0.02
with `"nearest_neighbor"`. [What the errors mean](#what-the-errors-mean) has the same test of the
errors.

## Coming

Every result of the fit is built. A table of other columns than the main ones is a `DataFrame` that
names them, such as `DataFrame({"sma": isolist.sma, "rms": isolist.rms})`, where Photutils writes
`isolist.to_table(columns=["sma", "rms"])`: [Choosing the table's
columns](photutils-catalog.md#choosing-the-tables-columns).