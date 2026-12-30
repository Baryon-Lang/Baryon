# Photutils' centroids

`photutils.centroids` finds the centre of a source in an image: the point to put an aperture on,
or to report as a star's position. It is Photutils-Baryon's port of Photutils 3.1.1's module of
the same name (roadmap 4.7.7), and every name and argument is Photutils'. The quickest is
`centroid_com`, the centre of mass; `centroid_quadratic` follows the peak; `centroid_2dg` fits a
star's whole image and takes its errors into account; [which to use](#which-to-use) compares them.

```python
from math import exp

from photutils.centroids import CentroidQuadratic, centroid_com, centroid_quadratic
from photutils.centroids import centroid_sources


def _quadratic7(
    data: Array[f64, 2], mask: Array[bool, 2] | None,
) -> Raises[Array[f64, 1], ValueError]:
    return centroid_quadratic(data, mask, fit_boxsize=7)


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((20, 30))
    for i in range(20):
        for j in range(30):
            a = (f64(j) - 8.3) * (f64(j) - 8.3) + (f64(i) - 6.6) * (f64(i) - 6.6)
            b = (f64(j) - 21.2) * (f64(j) - 21.2) + (f64(i) - 13.4) * (f64(i) - 13.4)
            image[i, j] = 50.0 * exp(-a / 4.5) + 30.0 * exp(-b / 8.0)
    print(centroid_com(image))
    print(centroid_quadratic(image))
    print(CentroidQuadratic(fit_boxsize=3)(image))
    x, y = centroid_sources(
        image, Array([8.0, 21.0]), Array([7.0, 13.0]), box_size=9, centroid_func=centroid_com,
    )
    print(x, y)
    x, y = centroid_sources(
        image, Array([8.0, 21.0]), Array([7.0, 13.0]), box_size=9, centroid_func=_quadratic7,
    )
    print(x, y)
```

It prints what Photutils prints for the same image of two stars:

```text
[14.95464333 10.1043054 ]
[8.25104525 6.66280444]
[8.29676562 6.60252037]
[ 8.29256547 21.17128694] [ 6.61025173 13.34182106]
[ 8.2062978  21.15901037] [ 6.72264099 13.32014671]
```

`centroid_com` of the whole image lands between the two stars, since it weighs every pixel;
`centroid_quadratic` fits the brighter star's peak; and `centroid_sources` centres a box on
each star's first position and returns each star's centroid in the image's pixels.

## The centroids

| Name | What it gives |
| --- | --- |
| `centroid_com(data, mask=None)` | The centre of mass, `(x, y)`, the values weighted by their column and row. Masked and nonfinite values count as 0; values that sum to less than 1e-30 in size give NaN for both |
| `centroid_quadratic(data, mask=None, *, fit_boxsize=5)` | The maximum of `c0 + c1 x + c2 y + c3 x y + c4 x² + c5 y²` fitted by least squares to the `fit_boxsize` square about the largest value, moved inside the image near an edge. Masked and nonfinite values are left out of the fit |
| `CentroidQuadratic(fit_boxsize=5)` | `centroid_quadratic` with its box kept: `CentroidQuadratic(fit_boxsize=7)(image)`, or `fit_boxsize=(5, 7)` for 5 rows and 7 columns |
| `centroid_1dg(data, error=None, mask=None)` | The means of two `Gaussian1D`s, one fitted to the sums of the columns and one to the sums of the rows, each sum weighted by the inverse of its error when `error`, the 1-sigma error of each pixel, is given. Masked and nonfinite pixels add 0 to their sums, so one near the peak pulls the centroid |
| `centroid_2dg(data, error=None, mask=None)` | The centre of a turned `Gaussian2D` fitted to the pixels, each weighted by the inverse of its error when `error` is given. Masked and nonfinite pixels are left out of the fit |
| `centroid_symmetry(data, *, mask=None, radius=None)` | The centre of symmetry: the point about which the image, interpolated by a bicubic spline, differs least from itself turned half a turn over a disk of `radius` pixels, 0.3 times the shorter side unless given. Masked and nonfinite pixels are filled from their neighbours and count for less; an image with no two different finite values gives NaN for both |
| `centroid_sources(data, xpos, ypos, *, box_size=11, footprint=None, mask=None, error=None, centroid_func=centroid_com)` | The centroids of many sources: `centroid_func` of the cutout of a `box_size` square, or of `footprint`, about each position in `xpos` and `ypos`, with the pixels outside the footprint and those `mask` marks masked, returned as the arrays `x` and `y` in the image's pixels. `error` goes to a `centroid_func` that takes it, `centroid_1dg` or `centroid_2dg`. `centroid_func=CentroidQuadratic(fit_boxsize=3)` fits the quadratic in a box of that size. For one source `xpos` and `ypos` may be single numbers, `centroid_sources(data, 120.0, 88.0)`, and `x` and `y` have one value each |

Every result is `(x, y)` in pixels, from the centre of the first pixel, `x` along a row. Where
Photutils warns and gives a value, Baryon gives the same value and the same `AstropyUserWarning`
([Warnings](warnings.md#warnings-of-the-libraries)): `centroid_quadratic` gives the peak's
own pixel when the peak is on the image's edge, and NaN for both when fewer than 6 values are
left to fit, the polynomial has no maximum, or the maximum lies outside the image; `centroid_sources`
gives NaN for a source whose centroid raises `ValueError`.

`centroid_1dg` and `centroid_2dg` start from the data's moments and fit with
[`TRFLSQFitter`](astrobaryon-fitting.md) and its defaults, as Photutils does. A fit that stops
before it converges gives the centroid it had reached. An error
that is 0 or negative counts as 1e-30, which gives its pixel nearly all the weight, so give
positive ones.

`centroid_symmetry` looks for the least asymmetry, the mean absolute difference of the spline at
pairs of points mirrored through a point, first on a grid of 5 by 5 points half a pixel apart
about the image's peak, then from the best of them by Nelder-Mead, kept where the disk stays
inside the image and restarted with a smaller simplex while a step inward from a bound still
lowers the asymmetry. Where the point it finds has a mean value over the disk under half the
peak's, it has been drawn off the source, and the centroid becomes the point of greatest mean
value instead, found by L-BFGS-B from the peak, as in Photutils.

Each raises `ValueError` with Photutils' message for a mask of another shape than the image.
`centroid_quadratic` also raises it for an image with every value masked or nonfinite, and for a
`fit_boxsize` that is even, not above 0, or so cut by a small image that fewer than 6 values are
left; a box larger than the image is cut to it, an even image side giving the odd side below it.
`centroid_sources` raises it for positions of different numbers, not finite or outside the image, an
even or nonpositive `box_size`, a footprint with no True value, and a source whose cutout is masked
everywhere. `centroid_1dg` raises it where the sums along an axis are all equal or add to 0, and
`centroid_2dg` for fewer than 6 pixels to fit or pixels that are all equal; both raise it for errors
of another shape than the image, and where a fit meets a value that is not finite, which AstroPy
raises as `NonFiniteValueError`. `centroid_symmetry` raises it for an image under 4 pixels on a side
and a radius under 1 or not under half the shorter side less one half.

### Which to use

| Centroid | Best for |
| --- | --- |
| `centroid_com` | A first position, or a source of any shape alone in its cutout with the background subtracted. Noise and neighbours far from the source pull it |
| `centroid_quadratic` | Bright, well sampled stars: it sees only the few pixels about the peak |
| `centroid_1dg` | A star alone in its cutout, at less cost than `centroid_2dg` |
| `centroid_2dg` | Faint stars, or images with an error for each pixel, a mask, or turned and stretched stars |
| `centroid_symmetry` | Sources that are symmetric but not Gaussian, such as saturated or ringed stars |

This program finds a faint star with its errors and a bad pixel, alone and through
`centroid_sources`:

```python
from math import exp, sqrt

from photutils.centroids import centroid_1dg, centroid_2dg, centroid_sources


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((15, 15))
    noise: Array[f64, 2] = Array.zeros((15, 15))
    bad: Array[bool, 2] = Array.zeros((15, 15)) != 0.0
    for i in range(15):
        for j in range(15):
            r = (f64(j) - 7.4) * (f64(j) - 7.4) + (f64(i) - 6.7) * (f64(i) - 6.7)
            image[i, j] = 40.0 * exp(-r / 6.0) + 0.2 * f64((7 * i + 3 * j) % 5) - 0.4
            noise[i, j] = sqrt(1.0 + abs(image[i, j]) / 4.0)
    image[7, 8] = 900.0
    bad[7, 8] = True
    print(centroid_1dg(image, error=noise, mask=bad))
    print(centroid_2dg(image, error=noise, mask=bad))
    x, y = centroid_sources(
        image, Array([7.0]), Array([7.0]), box_size=9, error=noise, mask=bad,
        centroid_func=centroid_2dg,
    )
    print(x, y)
```

It prints what Photutils prints:

```text
[7.34152959 6.67094548]
[7.39944936 6.70025506]
[7.39948995] [6.70022617]
```

The star is at (7.4, 6.7). The bad pixel is left out of `centroid_2dg`'s fit, but takes its light
from the sums `centroid_1dg` fits, which pulls that centroid away from it.

### Cost

`centroid_com` reads every pixel once and keeps three sums. `centroid_quadratic` scans the image
once for its peak, then fits a box of at most `fit_boxsize` squared values: a few thousand
operations. `centroid_sources` copies one cutout per source and calls the centroid on it, so it
costs the centroid's price per source, not per image. `centroid_1dg` adds the
image's rows and columns once and fits two lines of values, and `centroid_2dg` computes a Gaussian
and its six derivatives at every pixel at each step of its fit, some 5 to 10 steps for a star, so
give it a cutout, not a whole image. `centroid_symmetry` fits a bicubic spline
through the whole image, then evaluates it at every offset of the disk, about 4 times the square
of `radius` points, for each of the hundred or so points Nelder-Mead tries: a 50 by 50 image with
a radius of 15 takes about a hundred thousand spline evaluations.

`centroid_sources` divides the sources among the cores when their boxes hold 32,768 pixels together,
or from 8 sources on with `error`, and gives the same centroids on any number of them. A
`centroid_func` of your own runs on one core, for one source after the other, so what it prints or
reads keeps its order; so does a function of your own that only calls one of ours. A thousand
sources, on one core and on four of a 2.3 GHz Xeon, in a `--release` build:

| Centroid | Box | One core | Four cores |
| --- | --- | --- | --- |
| `centroid_com` | 11 | 0.6 ms | 0.4 ms |
| `centroid_com` | 25 | 3.1 ms | 1.4 ms |
| `centroid_quadratic` | 11 | 3.6 ms | 1.5 ms |
| `centroid_1dg` with `error` | 21 | 32 ms | 11 ms |
| `centroid_2dg` with `error` | 21 | 390 ms | 120 ms |

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.centroids import centroid_com` | The same | None |
| `centroid_com(data, mask=mask)` | The same | None: the same centroid, to the bit on every platform; images only, not lines or cubes |
| `centroid_quadratic(data, fit_boxsize=7)` | The same | Agrees to 1e-13 pixels: NumPy solves the fit with LAPACK, Baryon with its own decomposition |
| `centroid_quadratic(data, fit_boxsize=(5, 7))` | `CentroidQuadratic(fit_boxsize=(5, 7))(data)` | 5 rows by 7 columns; the function takes one odd side for both |
| `centroid_1dg(data, error=error, mask=mask)`, `centroid_2dg(...)` | The same | Agree to 1e-12 pixels: the fits' singular value decompositions are Baryon's own, not LAPACK's. A fit that does not converge can end elsewhere, and so can one with no single answer: fewer pixels than the Gaussian has parameters, or a centre far outside the image |
| `centroid_symmetry(data, mask=mask, radius=4.0)` | The same | None: the same centroid, to the bit |
| `xpeak=`, `ypeak=`, `search_boxsize=` | Not taken | Deprecated in Photutils 3 |
| `centroid_sources(data, x, y, box_size=21, error=error, centroid_func=centroid_2dg)` | The same | `error=` only with a `centroid_func` that takes it, else a compile error; Photutils refuses it for the others too, when the program runs |
| `centroid_sources(..., centroid_func=centroid_quadratic, fit_boxsize=7)` | `centroid_func=CentroidQuadratic(fit_boxsize=7)`, which Photutils takes too | Baryon has no `**kwargs`, and passes a function only where its parameters are the image and the mask, or the image, its errors and the mask |
| `Quantity` data | Not taken | Plain numbers |
| `AstropyUserWarning` for nonfinite pixels, a peak on the edge, or a quadratic with no maximum | The same | None |

[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

## Validation

`crates/driver/tests/build/centroids.rs` checks the centroids against 360 cases recorded with
Photutils 3.1.1. The first 180 are ones that `tests/fixtures/centroids/record.py` recorded: images
of 3 to 30 pixels a side with one to three stars on a noisy sky, some with NaN or infinite pixels
and some masked; 40 of `centroid_com`, 40 of `centroid_quadratic` with boxes of 3 to 9 pixels, 40
of `centroid_sources` with either centroid, boxes of 3 to 15 pixels or circular footprints, and 60
of `centroid_symmetry` with random radii or the default, four on flat images and 14 that end with
L-BFGS-B. Every centre of mass has Photutils' bits on every platform, as its sums are NumPy's
pairwise sums in NumPy's order; every quadratic centroid is within 1e-13 pixels of Photutils', the
largest difference recorded being 7e-14; every centre of symmetry has the bits of Photutils on
Baryon's [correctly rounded functions](array-functions.md#correct-rounding), and NaN matches NaN.
With an ordinary Photutils the Gaussian that fills masked pixels goes through another `exp`, and a
last-bit difference there can lead Nelder-Mead, which stops within 1e-5 pixels of the minimum, to
another point that close.

The other 180, from `gaussian.py`, are `centroid_1dg` and `centroid_2dg` of 80 images of a turned
star, 5 to 25 pixels a side, half with errors, some with masks or NaN and infinite pixels, and four
that Photutils refuses; and `centroid_sources` with `centroid_2dg` and errors on 20 images of two
stars. Every one is within 1e-12 pixels of Photutils', the largest difference recorded being 5e-15.
A further test checks every other error message.
