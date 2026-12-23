# Photutils' isophotes

`photutils.isophote` is Photutils-Baryon's port of Photutils 3.1.1's elliptical isophote
fitting (roadmap 4.7.13), the method of IRAF's `ellipse` task (Jedrzejewski 1987). An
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


def main() -> Raises[None, ValueError | IndexError]:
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

`ellipse.fit_image(sma0=None, minsma=0.0, maxsma=None, step=0.1, conver=0.05, minit=10,
maxit=50, fflag=0.7, maxgerr=0.5, sclip=3.0, n_clip=0, integrmode="bilinear", linear=None,
maxrit=None, fix_center=False, fix_pa=False, fix_eps=False)` fits isophotes as Photutils does:

1. From `sma0` (the first ellipse's own when None or 0) outward, each `step` farther: a fraction
   of the semimajor axis, or pixels when `linear`. Each isophote starts from the last one's
   ellipse.
2. Each fit samples the ellipse, fits the first and second harmonics of the intensity round it,
   and corrects the centre, the position angle or the ellipticity, whichever has the largest
   harmonic, until that harmonic is below `conver` times the scatter (after at least `minit`
   iterations, at most `maxit`). Parameters fixed with `fix_center`, `fix_pa` and `fix_eps` are
   never corrected.
3. Outward fitting stops at `maxsma`, or when two isophotes in a row fail; one that fails takes
   the last good one's ellipse. Past `maxrit`, isophotes are measured without fitting. Then
   from the first ellipse inward to `minsma`, and the central pixel when `minsma` is 0.

The result is an `IsophoteList` sorted by semimajor axis. With every parameter fixed, or when
no first fit means anything, it is empty, with an `AstropyUserWarning`. `fit_image` changes the
`Ellipse`'s own ellipse as Photutils' does: `linear` and the fixed flags stay for the next fit.

`ellipse.fit_isophote(sma, ...)` fits one isophote, with the same keywords, from the first
ellipse or from the last of `isophote_list`; Baryon does not add it to the list.

Each isophote's `stop_code` says why its fit stopped:

| Code | Meaning |
| --- | --- |
| 0 | Converged |
| 1 | Too many samples off the image, masked or clipped: the fit with the smallest harmonic |
| 2 | `maxit` reached: the fit with the smallest harmonic |
| 3 | Too few samples to fit; the isophote is not valid and is not kept |
| 4 | Measured without fitting, past `maxrit` |
| 5 | The fit failed, and the isophote took the last good ellipse |
| -1 | The gradient became unusable, or the ellipse left the image |

## `Isophote` and `IsophoteList`

An `Isophote` has the ellipse, `.sma`, `.eps`, `.pa`, `.x0` and `.y0` (the central pixel's
`eps` and `pa` are 0), and what was measured on it:

| Field | Gives |
| --- | --- |
| `.intens`, `.int_err` | The mean intensity of the samples, and its error |
| `.rms`, `.pix_stddev` | The samples' standard deviation, and that times the root of the sector area |
| `.grad`, `.gradient_err`, `.gradient_rel_err` | The radial gradient, its error and its relative error |
| `.x0_err`, `.y0_err`, `.pa_err`, `.ellip_err` | The geometry's errors, from the harmonic fit's covariance |
| `.a3`, `.b3`, `.a4`, `.b4` and their `_err` | The third and fourth harmonics, the ellipse's departure from an ellipse (boxy or discy) |
| `.tflux_e`, `.npix_e`, `.tflux_c`, `.npix_c` | The flux and unmasked pixels inside the ellipse, and inside the circle of radius `sma` |
| `.sarea`, `.n_data`, `.n_flag` | The mean sector area, and the samples kept and left out |
| `.n_iter`, `.stop_code`, `.valid` | The fit's iterations, its stop code and whether it is usable |
| `.values`, `.sampled_coordinates()`, `.geometry` | The samples, their image coordinates, and a copy of the ellipse |

A field is None where Photutils' is None: the central pixel's `rms` and fluxes, and the
deviations where their fit fails. `iso.fix_geometry(other)` gives it `other`'s ellipse.

An `IsophoteList` is used as a list: `isolist[0]` and `isolist[-1]` are its isophotes themselves,
`len(isolist)` counts them, `for iso in isolist:` goes through them, and `isolist[2:5]` and
`isolist + other` are lists of copies. `isolist[1] = iso`, `del isolist[1]`, `.insert(1, iso)` and
`.extend(other)` change it. `.isophotes` is the `list[Isophote]` it holds. Each field above, `sma` to `b4_err`,
is also a property of the list: an `Array[f64, 1]` with one value per isophote, NaN for None
and 1 or 0 for `valid`; `.get_names()` lists the names of these properties. `.sort()` sorts by
semimajor axis, `.append(iso)` adds one and `.get_closest(sma)` gives a copy of the nearest, or
raises `ValueError` for an empty list.

## `build_ellipse_model`

`build_ellipse_model(shape, isolist, fill=0.0, high_harmonics=False, sma_interval=0.1)` draws
a model image of `shape`, a `(rows, columns)` tuple, from the isophotes, as Photutils does.
Each of intensity, ellipticity, position angle and centre is smoothed along the semimajor
axis by a least-squares cubic spline, SciPy's `LSQUnivariateSpline`, with knots at the
semimajor axes of all but the first two and last two isophotes, and evaluated every
`sma_interval` pixels. Each of those ellipses is walked round in steps of about 0.75 pixels
and its intensity spread over the four pixels about each point by bilinear weights; every pixel
is the weighted mean of what reached it, and `fill` where nothing did. `high_harmonics` adds
the third and fourth harmonic deviations. Subtracting the model from the image shows what the
ellipses do not describe, such as a bar, a dust lane or a companion.

`build_ellipse_model` raises `ValueError` for an empty list, a negative number of rows or
columns, or an `sma_interval` of 0 or NaN. With too few isophotes, or ones
too close together, for the splines' knots, it panics with SciPy's message, where SciPy raises
`ValueError`.

### Fitting cost

Each fit iteration samples the ellipse twice or three times (for the gradient), about
`2 pi a` samples for semimajor axis `a`, and fits five harmonics by Levenberg-Marquardt; a fit
takes 10 to 50 iterations, and an image a few tens of isophotes. Each isophote also sums the
pixels inside it once.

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
mean: 40 samples, mean 295.3192
gradient -32.9154
harmonics 284.2384 0.0903 0.7394 -0.6206 62.9584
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
| `.update_sma(step)`, `.reset_sma(step)` | The next semimajor axis outward, and the first one inward with its step |
| `.find_center(image, threshold=0.1, verbose=True)` | Moves the centre to the best peak in the 11 by 11 pixels about it, as below |

`find_center` scores each pixel near the centre (the image's centre when the ellipse's is off the
image) by the mean of a disc of 36 pixels about it less the mean of a ring of 44 pixels round that,
over the root of the sum of their variances, and moves the centre to the best pixel when its score
is above `threshold`. It needs the 16 by 16 window about every pixel scored to lie on the image,
and raises `ValueError` with NumPy's message where one does not, where Photutils raises NumPy's
`MaskError`; a centre of NaN raises too. `verbose` is accepted and logs nothing.

The geometry keeps state as Photutils' does: sampling with an area integrator changes its
sector width, and the next sampling starts from it.

## `EllipseSample`

`EllipseSample(image, sma, x0=None, y0=None, astep=0.1, eps=0.2, position_angle=0.0,
sclip=3.0, n_clip=0, linear_growth=False, integrmode="bilinear", geometry=None, mask=None)`
samples `image` along the ellipse of semimajor axis `sma`. With `geometry` it uses a copy of
that ellipse with this axis; otherwise the ellipse about (`x0`, `y0`), or about the image's
centre when either is missing or 0, as in Photutils. `mask` marks pixels to leave out.

Samples are taken from a small polar angle round the ellipse, one pixel of arc apart (or one
sector apart), each read by the integrator `integrmode`, a string or the constant of
`photutils.isophote` that holds it:

| `integrmode` | Each sample is |
| --- | --- |
| `"bilinear"`, `BILINEAR` | The bilinear interpolation of the four pixels about the point |
| `"nearest_neighbor"`, `NEAREST_NEIGHBOR` | The value of the pixel the point falls in |
| `"mean"`, `MEAN` | The mean of the pixels of the ring's sector about the point; a sector of fewer than 7 pixels reads the point bilinearly, and a ring whose first sector is under one square pixel reads every point bilinearly |
| `"median"`, `MEDIAN` | The median of those pixels, the same way |

A sample off the image or touching a masked pixel is skipped. `n_clip` passes of sigma
clipping then keep the samples within `sclip` standard deviations of their mean.

| Method or property | Gives |
| --- | --- |
| `.extract()` | Takes the samples once and gives them: three rows, the polar angles, the radii and the intensities |
| `.update(fixed_parameters=None)` | Takes the samples if not yet taken, and measures `.mean` and the gradient |
| `.values` | The samples, as `extract` gives them |
| `.mean` | The samples' mean; NaN with none |
| `.gradient`, `.gradient_err`, `.gradient_rel_err` | The intensity's change per pixel of semimajor axis, measured from the ring one step out (or two), its error, and its error over its size; None where Photutils has None |
| `.sector_area` | The mean area one sample stands for, square pixels |
| `.total_points`, `.actual_points` | How many samples were tried, and kept |
| `.coordinates()` | The image x and y of each sample |
| `.geometry` | A copy of the ellipse |

`EllipseSample` raises `ValueError` for an unknown `integrmode`, a mask of another shape, an
`sma` that is not above 0, numbers that are not finite, and an `eps` above 1, or of 1 with
`"mean"` or `"median"`. An ellipse whose longest radius, `sma` or, for an `eps`
below 0, `sma * (1 - eps)`, is above 100,000 pixels and ten times the image's rows and columns
together is taken to miss the image, and tries no samples.

## Harmonic fits

| Name | Gives |
| --- | --- |
| `first_and_second_harmonic_function(phi, c)` | `c[0] + c[1] sin(phi) + c[2] cos(phi) + c[3] sin(2 phi) + c[4] cos(2 phi)` at each angle |
| `fit_first_and_second_harmonics(phi, intensities)` | Those five coefficients fitted to the samples, a `HarmonicFit` |
| `fit_upper_harmonic(phi, intensities, order)` | `c[0] + c[1] sin(order phi) + c[2] cos(order phi)` fitted, a `HarmonicFit` |

A `HarmonicFit` holds `.coefficients` and `.covariance`, SciPy's `cov_x`: the inverse of the
fit's normal matrix, which times the residuals' variance gives the coefficients' covariance;
None where that matrix is singular. The fits are SciPy's `leastsq`, MINPACK's
Levenberg-Marquardt `lmdif`, from the intensities' mean and 1 for every amplitude. They raise
`RuntimeError` when the fit fails, when there are fewer samples than coefficients, and when
`phi` and `intensities` differ in length.

### Sampling cost

One sample costs a few operations with the point integrators, and the sector's pixels with the
area integrators; an ellipse of semimajor axis `a` takes about `2 pi a` samples, or about
`2 pi / 0.2` with area integrators. `update` samples the ring one step out once more, or twice.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.isophote import EllipseGeometry, EllipseSample` | The same | None |
| `EllipseSample(np.ma.masked_array(data, mask=m), sma)` | `EllipseSample(data, sma, mask=m)` | A mask is its own argument |
| `EllipseSample(data, sma, integrmode="spline")` | `ValueError` when made | Photutils raises `KeyError` when sampling |
| `coeffs, cov = fit_first_and_second_harmonics(phi, values)` | `fit = fit_first_and_second_harmonics(phi, values)`, then `fit.coefficients`, `fit.covariance` | A struct, not a pair; `RuntimeError` also where SciPy raises `TypeError` for too few samples and NumPy `ValueError` for arrays of two lengths |
| `sample.values[0]` | `sample.values[0, :]` | One index per dimension |
| `geometry.fix` | A `list[bool]` | Not an array |
| `Ellipse(np.ma.masked_array(data, mask=m))` | `Ellipse(data, mask=m)` | A mask is its own argument |
| `Ellipse(data, geometry=g)` | The same | Baryon copies `g`; Photutils' `fit_image` changes the caller's `g` |
| `isolist[k]`, `len(isolist)`, `for iso in isolist` | The same | None |
| `isolist[2:5]`, `isolist + other`, `isolist.extend(other)` | The same | The isophotes are copied, where Photutils shares them |
| `isolist += other` | `isolist.extend(other)` | `+=` on the list copies it all again |
| `iso.sample` | `iso.values`, `iso.geometry`, `iso.sampled_coordinates()` | An isophote keeps its samples, not the image |
| `isolist.to_table()`, `iso.to_table()` | The same, a `DataFrame[IsophoteRow]` | The main columns only, read as `table.sma`; angles are plain numbers of degrees; None is NaN |
| `print(iso)` | `print(iso.to_table())` | `print` shows a struct's fields |
| `isolist.to_table(columns="all")` | `DataFrame({"sma": isolist.sma, "rms": isolist.rms})`, with the columns wanted | [The columns are named with their values](photutils-catalog.md#choosing-the-tables-columns) |
| `INTEGRATORS` | Not provided | A dictionary of Photutils' internal classes; `integrmode` takes their names |
| `build_ellipse_model(image.shape, isolist)` | The same | A spline the knots do not suit panics, where SciPy raises `ValueError` |
| `geometry.find_center(image)` near an edge | `ValueError` | Photutils raises `MaskError` |
| `Isophote(sample, n_iter, valid, stop_code)`, `EllipseFitter`, `CentralPixel` | Made by `fit_image` and `fit_isophote` only | The central pixel is an `Isophote` of semimajor axis 0 |
| `fit_isophote(..., isophote_list=lst)` | Fits from `lst`'s last ellipse | Does not add to `lst` |
| `fit_image` warnings (everything fixed, no meaningful fit) | The same | None |
| `fit_image` whose first isophote fails, or `maxit=0` | `IndexError`, or `ValueError` for `maxit` | Photutils raises `IndexError`, or `AttributeError` for `maxit` |
| `fit_image` where an outer isophote has too few samples to be kept (code 3) | Goes on to the inner isophotes | Photutils fits the same axis again without end |
| `fit_image(maxrit=r)` with no `maxsma`, or an infinite one | Goes on to the inner isophotes once an ellipse no longer meets the image | Photutils never ends |
| `fit_image` with a `step` of 0, below 0 or NaN, or a `minsma` of NaN | `ValueError` | Photutils never ends |
| `fit_image` from a first `sma` below 0 | `ValueError` | Photutils has no such ellipse, and never ends with a negative `step` |
| `EllipseSample(data, sma, eps=1.5)`, or `Ellipse` with such a geometry | `ValueError` | Photutils never ends |
| `EllipseSample(data, sma).total_points` with `sma` past 100,000 and ten times the image's rows and columns together | 0 | Photutils counts each point it tries off the image |
| A median sector with NaN pixels | The same, but the order of NaNs | Python's sort leaves NaNs where its comparisons put them; Baryon's insertion sort may put them elsewhere |

## Validation

`crates/driver/tests/build/isophote.rs` checks `fit_image` against 40 fits that
`tests/fixtures/isophote/record.py` recorded with Photutils 3.1.1: galaxies of 40 to 60 pixels
a side, a mask in one of four, every integrator, fixed parameters, linear and geometric steps,
inner and outer limits and `maxrit`. Every isophote's 34 quantities have Photutils' bits, as
does every pixel of `build_ellipse_model` of every fifth fit, high harmonics or not, and
`find_center` finds Photutils' centre, or raises its error, from five starts on each image.

Photutils checks its fit against tables from IRAF's `ellipse` task, on images in the
photutils-datasets repository that Baryon does not copy. Baryon's `fit_image` of
`synth_highsnr.fits` was checked by hand against both: its 69 isophotes are Photutils' to the last
bit, and every one is within the tolerances of Photutils' regression test against IRAF's
`synth_highsnr_table.fits` (at worst 0.03% in intensity, 0.3% in ellipticity, 0.2 degrees in
position angle and 0.002 pixels in the centre).

It also checks the pieces against 60 cases that
`tests/fixtures/isophote/record.py` recorded with Photutils 3.1.1 and SciPy 1.18.1: images of
16 to 48 pixels a side of one or two Gaussian or exponential galaxies on a noisy sky, a mask in
one of four, ellipses of semimajor axis 0.5 to 25 pixels, every ellipticity and angle, centres
near the middle, anywhere or off the image, every integrator, linear and geometric steps, and 0
to 3 passes of clipping. Every sample, mean, gradient, error and sector area, and every
harmonic fit's coefficients and `cov_x`, has Photutils' bits. `cov_x` does so because Baryon
inverts and multiplies in the order of the OpenBLAS that SciPy ships, fused multiply-adds
included; on processors without FMA it can differ in the last bit. The page's example runs and
prints what the page shows.

Those bits are of Photutils on Baryon's [correctly rounded
functions](array-functions.md#correct-rounding). An ordinary Photutils' sines, cosines, arctangents
and exponentials can differ in their last bit, and each fit iterates on samples those bits have
moved, so it can stop a few iterations earlier or later, at a slightly different isophote. On macOS
some fitted isophotes differ from Linux by up to about 1e-2 in intensity and 0.3 relative in
ellipticity, inside each fit's own stated error. Photutils behaves the same way: run on Linux with
those functions changed by one last bit, it moves from its own answers by as much. There the tests,
as the chief designer approved (2026-12-21), allow:

| Result | Allowed off Linux | Worst seen on macOS |
| --- | --- | --- |
| Samples, means and gradients | 1e-14 relative (the platform bound of 2026-12-13) | within it |
| Intensity, ellipticity, angle, centre, gradient, `a3` to `b4` | 3 times the larger of the two sides' stated errors | 1.6 times |
| Every other isophote quantity, and those whose stated error is 0 on both sides (the central pixel) | the same shape: missing, NaN or finite as Photutils' | |
| Model images | 1e-6 of each pixel | 5.8e-7 |
| Harmonic fits | 1e-4 of the largest coefficient; covariances 1e-4 of the root of their diagonal entries | 3.2e-5 |

## Not built yet

Nothing of the fit's results. A table of other columns than the main ones is a `DataFrame` that names
them, such as `DataFrame({"sma": isolist.sma, "rms": isolist.rms})`, where Photutils writes
`isolist.to_table(columns=["sma", "rms"])`:
[Choosing the table's columns](photutils-catalog.md#choosing-the-tables-columns).
