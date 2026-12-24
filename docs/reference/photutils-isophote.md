# Photutils' isophotes

`photutils.isophote` is Photutils-Baryon's port of Photutils' elliptical isophote fitting (roadmap
4.7.13), the method of IRAF's `ellipse` task (Jedrzejewski 1987). It gives the numbers of Photutils
3.2.0, which corrected many of 3.1.1's ([what changed](#what-changed-from-photutils-311)), under
the names of 3.1.1, as the rest of Photutils-Baryon has them. An
*isophote* is a curve of constant brightness; on a galaxy's image it is close to an ellipse.
`Ellipse.fit_image` fits a list of them, from a first ellipse outward and then inward to the
centre, and measures each one's brightness, shape and errors. This page describes the fit, the
`Isophote` and `IsophoteList` it gives, and the pieces it is built from: the geometry of an
ellipse, sampling an image along it, and harmonic fits. What is not yet built is listed under
[Not built yet](#not-built-yet).
[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

```python
from math import exp

from photutils.isophote import Ellipse, EllipseGeometry


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((80, 80))
    for i in range(80):
        for j in range(80):
            dx = f64(j) - 40.0
            dy = f64(i) - 40.0
            image[i, j] = 1000.0 * exp(-(dx * dx + 4.0 * dy * dy) / 400.0)
    ellipse = Ellipse(image, EllipseGeometry(40.0, 40.0, 20.0, 0.4, 0.0))
    isolist = ellipse.fit_image(maxsma=40.0)
    print(f"{len(isolist)} isophotes")
    sma = isolist.sma
    intens = isolist.intens
    eps = isolist.eps
    for k in range(0, sma.shape[0], 6):
        print(f"sma {sma[k]:.2f}: intensity {intens[k]:.3f}, ellipticity {eps[k]:.4f}")
    table = isolist.to_table()
    print(f"position angle at sma {table.sma[20]:.2f}: {table.pa[20]:.2f} degrees")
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
position angle at sma 3.27: 0.16 degrees
```

The galaxy is twice as long along x as along y, so its isophotes have ellipticity 0.5 and
position angle 0; the fit finds them from a first guess of 0.4. `to_table` gives Photutils'
main columns, with the angles in degrees. The first isophote, of semimajor axis 0, is the central
pixel, and the innermost ellipses, a pixel or so across, are poorly defined.

## `Ellipse` and `fit_image`

`Ellipse(image, geometry=None, threshold=0.1, mask=None)` holds the image and the first
ellipse, an `EllipseGeometry`; without one, the ellipse about the image's centre of semimajor
axis 10, ellipticity 0.2 and position angle pi / 2. `mask` marks pixels to leave out.

`ellipse.fit_image(sma0=None, minsma=0.0, maxsma=None, step=None, conver=0.05, minit=10, maxit=50,
fflag=0.7, maxgerr=0.5, sclip=3.0, n_clip=0, integrmode="bilinear", linear=None, maxrit=None,
fix_center=False, fix_pa=False, fix_eps=False)` fits isophotes as Photutils does:

1. From `sma0` (the first ellipse's own by default) outward, each `step` farther: a fraction of the
   semimajor axis, or pixels when `linear`. Both are the first ellipse's `astep` and `linear_growth`
   by default, 0.1 and a fraction. Each isophote starts from the last one's ellipse.
2. Each fit samples the ellipse, fits the first and second harmonics of the intensity round it,
   and corrects the centre, the position angle or the ellipticity, whichever has the largest
   harmonic, until that harmonic is below `conver` times the scatter (after at least `minit`
   iterations, twice that for the first isophote, and at most `maxit`). A correction that undoes
   the last one of the same parameter is halved. Parameters fixed with `fix_center`, `fix_pa` and
   `fix_eps`, or by the first ellipse, are never corrected.
3. The way out ends at `maxsma`. It ends sooner at an isophote with too few samples, and after two
   in a row whose fit diverged or whose gradient's relative error is above `maxgerr`: with `maxsma`
   the rest are then measured along the last ellipse without fitting, and without it there are no
   more. Past `maxrit`, isophotes are measured without fitting.
4. Then from the first isophote inward to `minsma`, and the central pixel when `minsma` is 0.

The result is an `IsophoteList` sorted by semimajor axis. With every parameter fixed, or when
no first fit means anything, it is empty, with an `AstropyUserWarning`. The `Ellipse` keeps its own
first ellipse, so one call's settings do not reach the next. Pixels of NaN or infinity are left out
like masked ones, with a warning when the `Ellipse` is made.

`fit_image` raises `ValueError` for an unknown `integrmode`, a `maxit` below 1, a first semimajor
axis that is not above 0 or is outside `minsma` to `maxsma`, a limit of NaN, and a `step` that does
not take the axis outward.

`ellipse.fit_isophote(sma, ...)` fits one isophote, with the same keywords, from the first
ellipse or from the last of `isophote_list`; Baryon does not add it to the list. Its `maxgerr` and
`going_inwards` are 3.1.1's and change nothing, as in 3.2.0.

Each isophote's `stop_code` says why its fit stopped:

| Code | Meaning |
| --- | --- |
| 0 | Converged |
| 1 | Fewer than `fflag` of the samples could be kept: the rest were off the image, masked or clipped |
| 2 | `maxit` reached: the fit with the smallest harmonic |
| 3 | Too few samples to fit; the isophote is not valid and is not kept |
| 4 | Measured without fitting |
| 5 | The fit diverged: the isophote is measured along the ellipse next to it |

## `Isophote` and `IsophoteList`

An `Isophote` has the ellipse, `.sma`, `.eps`, `.pa`, `.x0` and `.y0` (the central pixel's
`eps` and `pa` are 0), and what was measured on it:

| Field | Gives |
| --- | --- |
| `.intens`, `.int_err` | The mean intensity of the samples, and its error |
| `.rms`, `.pix_stddev` | The samples' standard deviation, and that times the root of the sector area |
| `.grad`, `.gradient_err`, `.gradient_rel_err` | The radial gradient, its error and its relative error |
| `.x0_err`, `.y0_err`, `.pa_err`, `.ellip_err` | The geometry's errors, from the harmonic fit |
| `.a3`, `.b3`, `.a4`, `.b4` | The third and fourth harmonics, the ellipse's departure from an ellipse (boxy or discy) |
| `.a3_err`, `.b3_err`, `.a4_err`, `.b4_err` | Their errors |
| `.tflux_e`, `.npix_e`, `.tflux_c`, `.npix_c` | The flux and unmasked pixels inside the ellipse, and inside the circle of radius `sma` |
| `.sarea`, `.n_data`, `.n_flag` | The mean sector area, and the samples kept and left out |
| `.n_iter`, `.stop_code`, `.valid` | The fit's iterations, its stop code and whether it is usable |
| `.values`, `.sampled_coordinates()`, `.geometry` | The samples, their image coordinates, and a copy of the ellipse |

A field is None where 3.1.1's is None: the central pixel's `rms`, and the errors and deviations
where their fit fails. `iso.fix_geometry(other)` gives it `other`'s ellipse.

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

| `integrmode` | At 6 pixels | At 25 pixels |
| --- | --- | --- |
| `"bilinear"` | 0.91 to 1.01 (0.5.0: 0.71 to 0.78) | 1.06 to 1.21 (0.5.0: 0.89 to 0.99) |
| `"mean"`, `"median"` | Read bilinearly | Up to 1.8 |
| `"nearest_neighbor"` | 1.7 to 3.8 | 1.7 to 3.8 |

`.int_err` is the error of the mean along that one ellipse. The brightness at a semimajor axis
scatters about twice as much from image to image, because the fitted ellipse moves too.

An `IsophoteList` is used as a list: `isolist[0]` and `isolist[-1]` are its isophotes themselves,
`len(isolist)` counts them, `for iso in isolist:` goes through them, and `isolist[2:5]` and `isolist
+ other` are lists of copies. `isolist[1] = iso`, `del isolist[1]`, `.insert(1, iso)` and
`.extend(other)` change it. `.isophotes` is the `list[Isophote]` it holds. Each field above, `sma`
to `b4_err`, is also a property of the list: an `Array[f64, 1]` with one value per isophote, NaN for
None and 1 or 0 for `valid`; `.get_names()` lists the names of these properties. `.sort()` sorts by
semimajor axis, `.append(iso)` adds one and `.get_closest(sma)` gives a copy of the nearest, or
raises `ValueError` for an empty list.

`isolist.to_table()` is a `DataFrame[IsophoteRow]`, one row per isophote, and `iso.to_table()` one
of a single row. The columns are Photutils' main ones: `sma`, `intens`, `intens_err`, `ellipticity`,
`ellipticity_err`, `pa` and `pa_err` in degrees, `grad`, `gradient_err`, `gradient_rel_err`, `x0`,
`x0_err`, `y0`, `y0_err`, `n_data`, `n_flag`, `n_iter` and `stop_code`. The angles are plain numbers,
so an aperture along an isophote takes `theta=table.pa[k] * u.deg`.

## `build_ellipse_model`

`build_ellipse_model(shape, isolist, fill=0.0, high_harmonics=False, sma_interval=0.1)` draws a
model image of `shape`, a `(rows, columns)` tuple, from the isophotes, as Photutils does. Each of
intensity, ellipticity, position angle and centre is smoothed along the semimajor axis by a
least-squares cubic spline, SciPy's `LSQUnivariateSpline`, with knots at the semimajor axes of all
but the first two and last two isophotes, and evaluated every `sma_interval` pixels and at the last
isophote. The position angle is followed through half turns, so a galaxy near 0 or 180 degrees does
not swing round between two isophotes. Each of those ellipses is walked round in steps of about 0.75
pixels and its intensity spread over the four pixels about each point by bilinear weights; every
pixel is the weighted mean of what reached it, and `fill` where nothing did. The central pixel is
the central isophote's. `high_harmonics` adds the third and fourth harmonic deviations. Subtracting
the model from the image shows what the ellipses do not describe, such as a bar, a dust lane or a
companion.

Isophotes whose intensity is not finite are left out. `build_ellipse_model` raises `ValueError` for
fewer than 4 of the others, for semimajor axes that do not increase, a negative number of rows or
columns, an `sma_interval` that is not above 0, and `high_harmonics` with a gradient that is not
finite.

### Fitting cost

Each fit iteration samples the ellipse twice or three times (for the gradient), about `2 pi a`
samples for semimajor axis `a`, and fits five harmonics by linear least squares; a fit takes 10 to
50 iterations, and an image a few tens of isophotes. Each isophote also sums the pixels inside it
once. The 61 isophotes of a galaxy of 400 by 400 pixels take, in seconds on one core of a shared
cloud machine (Linux, `--release`):

| `integrmode` | Baryon | Baryon 0.5.0 | Photutils 3.2.0 | Photutils 3.1.1 |
| --- | --- | --- | --- | --- |
| `"bilinear"` | 0.025 | 0.102 | 0.309 | 1.57 |
| `"mean"` | 0.148 | 0.934 | 0.951 | over 9 |
| `"median"` | 0.173 | 0.974 | 0.957 | over 9 |

## Sampling an ellipse

The fit is built from samples of the image along an ellipse and harmonic fits to them, which
can also be used alone. On the same galaxy, a sample along the first ellipse:

```python
from math import exp

from photutils.isophote import EllipseGeometry, EllipseSample, fit_first_and_second_harmonics


def main() -> Raises[None, ValueError | RuntimeError]:
    image: Array[f64, 2] = Array.zeros((80, 80))
    for i in range(80):
        for j in range(80):
            dx = f64(j) - 40.0
            dy = f64(i) - 40.0
            image[i, j] = 1000.0 * exp(-(dx * dx + 4.0 * dy * dy) / 400.0)
    geometry = EllipseGeometry(40.0, 40.0, 20.0, 0.4, 0.0)
    for mode in ["bilinear", "mean"]:
        sample = EllipseSample(image, 20.0, geometry=geometry, integrmode=mode)
        sample.update()
        print(f"{mode}: {sample.actual_points} samples, mean {sample.mean:.4f}")
        gradient = sample.gradient
        if gradient is not None:
            print(f"gradient {gradient:.4f}")
        values = sample.values
        fit = fit_first_and_second_harmonics(values[0, :], values[2, :])
        c = fit.coefficients
        print(f"harmonics {c[0]:.4f} {c[1]:.4f} {c[2]:.4f} {c[3]:.4f} {c[4]:.4f}")
    try:
        EllipseSample(image, 20.0, integrmode="spline")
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
integrmode must be one of 'bilinear', 'nearest_neighbor', 'mean' or 'median', got 'spline'
```

The circle-like ellipse of ellipticity 0.4 crosses brighter light near the x axis: the large
`cos(2 phi)` amplitude, 62, is what the fitter uses to make the ellipse longer.

## `EllipseGeometry`

`EllipseGeometry(x0, y0, sma, eps, pa, astep=0.1, linear_growth=False, fix_center=False,
fix_pa=False, fix_eps=False)` is an ellipse centred on (`x0`, `y0`), in pixels, with semimajor
axis `sma` pixels, *ellipticity* `eps` (1 less the ratio of the minor axis to the major) and
position angle `pa` in radians counterclockwise from the x axis. `astep` is the step to the next
isophote: pixels with `linear_growth`, a fraction of `sma` otherwise.

| Method or field | Gives |
| --- | --- |
| `.x0`, `.y0`, `.sma`, `.eps`, `.pa`, `.astep`, `.linear_growth` | The arguments |
| `.fix` | Whether a fit holds x0, y0, pa and eps fixed, a `list[bool]` |
| `.radius(angle)` | The ellipse's radius at the polar angle `angle` from its major axis |
| `.to_polar(x, y)` | The radius and the polar angle in [0, 2 pi) of the point (`x`, `y`) |
| `.bounding_ellipses()` | The semimajor axes of the ring half a step either side |
| `.initialize_sector_geometry(phi)` | The four corners of the ring's sector about `phi`, as x and y lists; it also sets `.sector_area` and the next sector's width |
| `.sector_angular_width`, `.polar_angle_sector_limits()` | The next sector's width, and the first and last polar angle of the last one, in radians from the major axis |
| `.initial_polar_angle`, `.initial_polar_radius` | Where sampling with an area integrator starts, in radians and pixels |
| `.centerer_threshold` | The `threshold` that `find_center` was last given |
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

`EllipseSample(image, sma, x0=None, y0=None, astep=0.1, eps=0.2, position_angle=0.0,
sclip=3.0, n_clip=0, linear_growth=False, integrmode="bilinear", geometry=None, mask=None)`
samples `image` along the ellipse of semimajor axis `sma`. With `geometry` it uses a copy of
that ellipse with this axis; otherwise the ellipse about (`x0`, `y0`), each the image's centre when
it is not given. `mask` marks pixels to leave out, and so do NaN and infinity.

Samples are taken from a small polar angle round the ellipse, one pixel of arc apart (or one
sector apart), each read by the integrator `integrmode`, a string or the constant of
`photutils.isophote` that holds it:

| `integrmode` | Each sample is |
| --- | --- |
| `"bilinear"`, `BILINEAR` | The bilinear interpolation of the four pixels about the point |
| `"nearest_neighbor"`, `NEAREST_NEIGHBOR` | The value of the pixel whose centre is nearest the point |
| `"mean"`, `MEAN` | The mean of the pixels of the ring's sector about the point; a ring narrower than 2 pixels is read bilinearly, a point at a time |
| `"median"`, `MEDIAN` | The median of those pixels, the same way |

A sample off the image or touching a masked pixel is skipped. `n_clip` passes of sigma
clipping then keep the samples within `sclip` standard deviations of their mean.

| Method or property | Gives |
| --- | --- |
| `.extract()` | Takes the samples once and gives them: three rows, the polar angles, the radii and the intensities |
| `.update(fixed_parameters=None)` | Takes the samples if not yet taken, and measures `.mean` and the gradient |
| `.values` | The samples, as `extract` gives them |
| `.mean` | The samples' mean; NaN with none |
| `.gradient`, `.gradient_err`, `.gradient_rel_err` | The intensity's change per pixel of semimajor axis, measured from the ellipse 10% farther out (or 20%, where that says nothing), its error, and its error over its size; None where Photutils has None |
| `.sector_area` | The mean area one sample stands for, square pixels |
| `.total_points`, `.actual_points` | How many samples were tried, and kept |
| `.coordinates()` | The image x and y of each sample |
| `.geometry` | A copy of the ellipse |

`EllipseSample` raises `ValueError` for an unknown `integrmode`, a mask of another shape, an `sma`
that is not above 0, numbers that are not finite, and an `eps` of 1 or more. An ellipse whose
longest radius, `sma` or, for an `eps` below 0, `sma * (1 - eps)`, is above 100,000 pixels and ten
times the image's rows and columns together is taken to miss the image, and tries no samples.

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
| `intens_err`, `rms`, `pix_stddev` and `gradient_err` divide by the number of samples | By one less |
| A faint galaxy often gives an empty list with a warning | It is more often fitted; an image with no galaxy may give isophotes that follow the noise |
| A fixed ellipticity of 0 becomes 0.05 | It stays 0 |
| `fix_center`, `fix_pa`, `fix_eps` and `linear` stay in force for the next call | They end with the call |
| A pixel of NaN spoils the isophotes that cross it | It is left out |
| A masked central pixel raises `IndexError` | Its isophote has an intensity of NaN |
| An `x0` or `y0` of 0 in `EllipseSample` means the image's centre | It means 0 |
| `build_ellipse_model` swings round where the position angle passes 0 or 180 degrees, leaves out the last isophote, and draws `fill` where the model is 0 | It does none of these |

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.isophote import EllipseGeometry, EllipseSample` | The same | None |
| `iso.intensity`, `iso.ellipticity`, `iso.orientation`, `iso.x_center` and 3.2.0's other new names | `iso.intens`, `iso.eps`, `iso.pa`, `iso.x0` | 3.1.1's names; angles are plain numbers of radians |
| `table['intensity']`, `table['orientation']` of 3.2.0 | `table.intens`, `table.pa` | 3.1.1's names; degrees |
| `EllipseSample(np.ma.masked_array(data, mask=m), sma)` | `EllipseSample(data, sma, mask=m)` | A mask is its own argument |
| `EllipseSample(data, sma, integrmode="spline")` | `ValueError` when made | Photutils raises `KeyError` when sampling |
| `coeffs, cov = fit_first_and_second_harmonics(phi, values)` | `fit = fit_first_and_second_harmonics(phi, values)`, then `fit.coefficients`, `fit.covariance` | A struct, not a pair; `RuntimeError` where Photutils raises `ValueError` |
| `sample.values[0]` | The same | None |
| `geometry.fix` | A `list[bool]` | Not an array |
| `Ellipse(np.ma.masked_array(data, mask=m))` | `Ellipse(data, mask=m)` | A mask is its own argument |
| `Ellipse(data, geometry=g)` | The same | Both leave `g` as it was |
| `isolist[k]`, `len(isolist)`, `for iso in isolist` | The same | None |
| `isolist[2:5]`, `isolist + other`, `isolist.extend(other)` | The same | The isophotes are copied, where Photutils shares them |
| `isolist += other` | `isolist.extend(other)` | `+=` on the list copies it all again |
| `iso.sample` | `iso.values`, `iso.geometry`, `iso.sampled_coordinates()` | An isophote keeps its samples, not the image |
| `isolist.to_table()`, `iso.to_table()` | The same, a `DataFrame[IsophoteRow]` | The main columns only, read as `table.sma`; angles are plain numbers of degrees; None is NaN |
| `print(iso)` | `print(iso.to_table())` | `print` shows a struct's fields |
| `isolist.to_table(columns="all")` | `DataFrame({"sma": isolist.sma, "rms": isolist.rms})`, with the columns wanted | [The columns are named with their values](photutils-catalog.md#choosing-the-tables-columns) |
| `INTEGRATORS` | Not provided | A dictionary of Photutils' internal classes; `integrmode` takes their names |
| `build_ellipse_model(image.shape, isolist)` | The same | None |
| `Isophote(sample, n_iter, valid, stop_code)`, `EllipseFitter`, `CentralPixel` | Made by `fit_image` and `fit_isophote` only | The central pixel is an `Isophote` of semimajor axis 0 |
| `fit_isophote(..., isophote_list=lst)` | Fits from `lst`'s last ellipse | Does not add to `lst` |
| `fit_image` warnings (everything fixed, no meaningful fit) | The same | None |
| `EllipseSample(data, sma).total_points` with `sma` past 100,000 and ten times the image's rows and columns together | 0 | Photutils counts each point it tries off the image |

## Validation

`crates/driver/tests/build/isophote.rs` checks `fit_image` against 40 fits that
`tests/fixtures/isophote/record.py` recorded with Photutils 3.2.0: galaxies of 40 to 60 pixels
a side, a mask in one of four, every integrator, fixed parameters, linear and geometric steps,
inner and outer limits and `maxrit`. Every isophote's quantities agree to 1 part in 10⁶, and 7
model images to 1 in 10⁸; `find_center` finds Photutils' centre from five starts on each image.
It also checks 60 samples, every mean, gradient, error and sector area to 1 part in 10¹² and every
harmonic fit to 1 in 10¹¹, and [each fault in the table above](#what-changed-from-photutils-311).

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
in position angle and 0.002 pixels in the centre, closer than 0.5.0 was in shape and angle.

**Against the truth.** On 60 noisy exponential galaxies whose centre is known, the mean of the
centres found is right to 0.006 pixel with `"bilinear"`, 0.014 with `"mean"` and `"median"` and 0.02
with `"nearest_neighbor"`. [What the errors mean](#what-the-errors-mean) has the same test of the
errors.

## Not built yet

Nothing of the fit's results. A table of other columns than the main ones is a `DataFrame` that
names them, such as `DataFrame({"sma": isolist.sma, "rms": isolist.rms})`, where Photutils writes
`isolist.to_table(columns=["sma", "rms"])`: [Choosing the table's
columns](photutils-catalog.md#choosing-the-tables-columns).