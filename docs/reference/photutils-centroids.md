# Photutils' centroids

`photutils.centroids` finds the centre of a source in an image: the point to put an aperture on,
or to report as a star's position. It is Photutils-Baryon's port of Photutils 3.1.1's module of
the same name (roadmap 4.7.7). Every name and argument is Photutils'. `centroid_com`,
`centroid_quadratic`, `CentroidQuadratic`, `centroid_symmetry` and `centroid_sources` are built;
what is not yet is listed under [Not built yet](#not-built-yet).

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
| `CentroidQuadratic(fit_boxsize=5)` | `centroid_quadratic` with its box kept: `CentroidQuadratic(fit_boxsize=7)(image)` |
| `centroid_symmetry(data, *, mask=None, radius=None)` | The centre of symmetry: the point about which the image, interpolated by a bicubic spline, differs least from itself turned half a turn over a disk of `radius` pixels, 0.3 times the shorter side unless given. Masked and nonfinite pixels are filled from their neighbours and count for less; an image with no two different finite values gives NaN for both |
| `centroid_sources(data, xpos, ypos, *, box_size=11, footprint=None, mask=None, centroid_func)` | The centroids of many sources: `centroid_func` of the cutout of a `box_size` square, or of `footprint`, about each position in `xpos` and `ypos`, with the pixels outside the footprint and those `mask` marks masked, returned as the arrays `x` and `y` in the image's pixels |

Every result is `(x, y)` in pixels, from the centre of the first pixel, `x` along a row. Where
Photutils warns and gives a value, Baryon gives the same value without the warning, since it has
no warnings yet: `centroid_quadratic` gives the peak's own pixel when the peak is on the image's
edge, and NaN for both when fewer than 6 values are left to fit, the polynomial has no maximum,
or the maximum lies outside the image; `centroid_sources` gives NaN for a source whose centroid
raises `ValueError`.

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
`centroid_sources` raises it for positions of different numbers, not finite or outside the image,
an even or nonpositive `box_size`, a footprint with no True value, and a source whose cutout is
masked everywhere. `centroid_symmetry` raises it for an image under 4 pixels on a side and a
radius under 1 or not under half the shorter side less one half.

### Cost

`centroid_com` reads every pixel once and keeps three sums. `centroid_quadratic` scans the image
once for its peak, then fits a box of at most `fit_boxsize` squared values: a few thousand
operations. `centroid_sources` copies one cutout per source and calls the centroid on it, so it
costs the centroid's price per source, not per image. `centroid_symmetry` fits a bicubic spline
through the whole image, then evaluates it at every offset of the disk, about 4 times the square
of `radius` points, for each of the hundred or so points Nelder-Mead tries: a 50 by 50 image with
a radius of 15 takes about a hundred thousand spline evaluations.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.centroids import centroid_com` | The same | None |
| `centroid_com(data, mask=mask)` | The same | None: the same centroid, to the bit on every platform; images only, not lines or cubes |
| `centroid_quadratic(data, fit_boxsize=7)` | The same | Agrees to 1e-13 pixels: NumPy solves the fit with LAPACK, Baryon with its own decomposition |
| `fit_boxsize=(5, 7)` | Not taken | One odd side for both axes |
| `centroid_symmetry(data, mask=mask, radius=4.0)` | The same | None: the same centroid, to the bit on Linux |
| `xpeak=`, `ypeak=`, `search_boxsize=` | Not taken | Deprecated in Photutils 3 |
| `centroid_sources(data, x, y, box_size=21)`, `centroid_com` by default | `centroid_sources(data, x, y, box_size=21, centroid_func=centroid_com)` | `centroid_func` must be given: Baryon cannot yet give a function parameter a default |
| `centroid_sources(..., centroid_func=centroid_quadratic, fit_boxsize=7)`, or `centroid_func=CentroidQuadratic(fit_boxsize=7)` | A function of the image and the mask that calls `centroid_quadratic(data, mask, fit_boxsize=7)`, as `_quadratic7` above | Baryon has no `**kwargs`, and passes a function only where its parameters are exactly the image and the mask |
| `Quantity` data | Not taken | Plain numbers |
| `AstropyUserWarning` | None | Baryon has no warnings yet; the same value is returned |

[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

## Validation

`crates/driver/tests/build/centroids.rs` checks the centroids against 180 cases that
`tests/fixtures/centroids/record.py` recorded with Photutils 3.1.1: images of 3 to 30 pixels a side
with one to three stars on a noisy sky, some with NaN or infinite pixels and some masked; 40 of
`centroid_com`, 40 of `centroid_quadratic` with boxes of 3 to 9 pixels, 40 of `centroid_sources`
with either centroid, boxes of 3 to 15 pixels or circular footprints, and 60 of `centroid_symmetry`
with random radii or the default, four on flat images and 14 that end with L-BFGS-B. Every centre
of mass has Photutils' bits on every platform, as its sums are NumPy's pairwise sums in NumPy's
order; every quadratic centroid is within 1e-13 pixels of Photutils', the largest difference
recorded being 7e-14; every centre of symmetry has the bits of Photutils on Baryon's [correctly
rounded functions](array-functions.md#correct-rounding), and NaN matches NaN. With an ordinary
Photutils the Gaussian that fills masked pixels goes through another `exp`, and a last-bit
difference there can lead Nelder-Mead, which stops within 1e-5 pixels of the minimum, to another
point that close. On macOS the test still allows 1e-5 pixels (roadmap 3.31.3). A second test checks
every error message.

## Not built yet

- `centroid_1dg` and `centroid_2dg`, which fit Gaussians with the fitters of roadmap 4.2.7.1.
- `find_peaks`' `centroid_func`, which comes with them.
