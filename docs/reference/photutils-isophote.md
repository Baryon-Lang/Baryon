# Photutils' isophotes

`photutils.isophote` is Photutils-Baryon's port of Photutils 3.1.1's elliptical isophote
fitting (roadmap 4.7.13), the method of IRAF's `ellipse` task (Jedrzejewski 1987). An
*isophote* is a curve of constant brightness; on a galaxy's image it is close to an ellipse.
This page describes what is built so far: the geometry of an ellipse, sampling an image along
it, and the harmonic fits that say how far the samples are from constant. The fitter that moves
the ellipse onto the isophote, `Ellipse.fit_image`, comes next; what is not yet built is listed
under [Not built yet](#not-built-yet).
[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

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

The galaxy is twice as long along x as along y, so the circle-like ellipse of ellipticity 0.4
crosses brighter light near the x axis: the large `cos(2 phi)` amplitude, 62, is what the
fitter will use to make the ellipse longer.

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

The geometry keeps state as Photutils' does: sampling with an area integrator changes its
sector width, and the next sampling starts from it.

## `EllipseSample`

`EllipseSample(image, sma, x0=None, y0=None, astep=0.1, eps=0.2, position_angle=0.0,
sclip=3.0, n_clip=0, linear_growth=False, integrmode="bilinear", geometry=None, mask=None)`
samples `image` along the ellipse of semimajor axis `sma`. With `geometry` it uses a copy of
that ellipse with this axis; otherwise the ellipse about (`x0`, `y0`), or about the image's
centre when either is missing or 0, as in Photutils. `mask` marks pixels to leave out.

Samples are taken from a small polar angle round the ellipse, one pixel of arc apart (or one
sector apart), each read by the integrator `integrmode`:

| `integrmode` | Each sample is |
| --- | --- |
| `"bilinear"` | The bilinear interpolation of the four pixels about the point |
| `"nearest_neighbor"` | The value of the pixel the point falls in |
| `"mean"` | The mean of the pixels of the ring's sector about the point; a sector of fewer than 7 pixels reads the point bilinearly, and a ring whose first sector is under one square pixel reads every point bilinearly |
| `"median"` | The median of those pixels, the same way |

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

`EllipseSample` raises `ValueError` for an unknown `integrmode` or a mask of another shape.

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
`RuntimeError` when the fit fails or when there are fewer samples than coefficients.

### Cost

One sample costs a few operations with the point integrators, and the sector's pixels with the
area integrators; an ellipse of semimajor axis `a` takes about `2 pi a` samples, or about
`2 pi / 0.2` with area integrators. `update` samples the ring one step out once more, or twice.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.isophote import EllipseGeometry, EllipseSample` | The same | None |
| `EllipseSample(np.ma.masked_array(data, mask=m), sma)` | `EllipseSample(data, sma, mask=m)` | A mask is its own argument |
| `EllipseSample(data, sma, integrmode="spline")` | `ValueError` when made | Photutils raises `KeyError` when sampling |
| `coeffs, cov = fit_first_and_second_harmonics(phi, values)` | `fit = fit_first_and_second_harmonics(phi, values)`, then `fit.coefficients`, `fit.covariance` | A struct, not a pair; `RuntimeError` also where SciPy raises `TypeError` for too few samples |
| `sample.values[0]` | `sample.values[0, :]` | One index per dimension |
| `geometry.fix` | A `list[bool]` | Not an array |
| `geometry.find_center(image)` | Not built yet | See below |
| A median sector with NaN pixels | The same, but the order of NaNs | Python's sort leaves NaNs where its comparisons put them; Baryon's insertion sort may put them elsewhere |

## Validation

`crates/driver/tests/build/isophote.rs` checks the module against 60 cases that
`tests/fixtures/isophote/record.py` recorded with Photutils 3.1.1 and SciPy 1.18.1: images of
16 to 48 pixels a side of one or two Gaussian or exponential galaxies on a noisy sky, a mask in
one of four, ellipses of semimajor axis 0.5 to 25 pixels, every ellipticity and angle, centres
near the middle, anywhere or off the image, every integrator, linear and geometric steps, and 0
to 3 passes of clipping. Every sample, mean, gradient, error and sector area, and every
harmonic fit's coefficients and `cov_x`, has Photutils' bits. `cov_x` does so because Baryon
inverts and multiplies in the order of the OpenBLAS that SciPy ships, fused multiply-adds
included; on processors without FMA it can differ in the last bit. The page's example runs and
prints what the page shows.

## Not built yet

- `Ellipse` and `fit_image`, `EllipseFitter`, `Isophote`, `IsophoteList` and their tables.
- `build_ellipse_model`.
- `EllipseGeometry.find_center`.
- The integrator name constants `BILINEAR`, `MEAN`, `MEDIAN`, `NEAREST_NEIGHBOR` and
  `INTEGRATORS`: the names are plain strings.
