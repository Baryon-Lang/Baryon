# Photutils' PSF matching

`photutils.psf_matching` is Photutils-Baryon's port of Photutils 3.1.1's matching of point
spread functions (roadmap 4.7.14). A point spread function (PSF) is the image a point source
makes. Two images taken through different telescopes, filters or seeing have different PSFs;
convolving the sharper one with a matching kernel gives it the broader one's PSF, so the two
can be compared pixel for pixel. This page describes the kernels, the windows that taper them,
`resize_psf`, what they cost, and what differs from Photutils.
[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

```python
from math import exp

from photutils.psf_matching import TukeyWindow, make_kernel, make_wiener_kernel, resize_psf


def gaussian(size: int, sigma: f64) -> Array[f64, 2]:
    psf: Array[f64, 2] = Array.zeros((size, size))
    centre = f64(size - 1) / 2.0
    for i in range(size):
        for j in range(size):
            r2 = (f64(i) - centre) ** 2 + (f64(j) - centre) ** 2
            psf[i, j] = exp(-r2 / (2.0 * sigma * sigma))
    return psf


def main() -> Raises[None, ValueError]:
    sharp = gaussian(25, 1.5)
    broad = gaussian(25, 3.0)
    kernel = make_kernel(sharp, broad, window=TukeyWindow(alpha=0.5))
    print(f"kernel sum {kernel.sum():.6f}, centre {kernel[12, 12]:.6f}")
    wiener = make_wiener_kernel(sharp, broad, penalty="laplacian")
    print(f"Wiener kernel centre {wiener[12, 12]:.6f}")
    finer = resize_psf(gaussian(11, 1.5), 0.2, 0.1)
    print(f"resized to {finer.shape}, sum {finer.sum():.6f}")
```

It prints, as Photutils does:

```text
kernel sum 1.000000, centre 0.023582
Wiener kernel centre 0.023574
resized to (21, 21), sum 14.131831
```

## `make_kernel` and `make_wiener_kernel`

`make_kernel(source_psf, target_psf, regularization=0.0001, window=None)` is the kernel that
matches `source_psf` to `target_psf`. Both PSFs must have the same odd shape, finite values and
a sum other than 0, and are first divided by their sums. The kernel's Fourier transform is the
ratio of the target's transform to the source's, kept where the source's amplitude is above
`regularization` (in [0, 1)) times its largest and set to 0 elsewhere, since dividing by a tiny
amplitude only amplifies noise. `window` then tapers the high frequencies, and the kernel is
transformed back, centred and divided by its sum.

`make_wiener_kernel(source_psf, target_psf, regularization=0.0001, penalty=None, window=None)`
is the Wiener-filtered kernel: the target's transform times the conjugate of the source's, over
the source's power plus a regularization term. Without `penalty` the term is `regularization`
(above 0) times the source's largest power. With `penalty="laplacian"` or `"biharmonic"` it is
`regularization` times the power of that operator's transform, which penalizes rough kernels
(Tikhonov regularization); the PSFs must then be at least 3 by 3 or 5 by 5.

`create_matching_kernel` is `make_kernel` under the name Photutils deprecated in 3.0.

Each costs three or four 2-D Fourier transforms of the PSF's size. Each raises `ValueError` with
Photutils' messages for bad PSFs or parameters, and for a kernel that sums to 0 or to a value
that is not finite.

Baryon's `fft2` and `ifft2` fix their own order of operations, where Photutils calls SciPy's
pocketfft, so a kernel agrees with Photutils' to about 1e-12 of its largest value rather than to
the bit; a very small `regularization` divides by small amplitudes and magnifies the rounding a
little more.

## The windows

A window is an image of values from 0 to 1 that multiplies the kernel's transform, centred on
the zero frequency. Every window is a split cosine bell: 1 out to a normalized radius `beta`, a
half cosine falling to 0 over the next `alpha`, and 0 beyond, the radius normalized so the
midpoints of the array's edges sit at 1. Call a window on a shape for its image:
`TukeyWindow(alpha=0.5)((25, 25))`.

| Window | `alpha` | `beta` |
| --- | --- | --- |
| `SplitCosineBellWindow(alpha, beta)` | `alpha` | `beta` |
| `HanningWindow()` | 1 | 0 |
| `TukeyWindow(alpha)` | `alpha` | `1 - alpha` |
| `CosineBellWindow(alpha)` | `alpha` | 0 |
| `TopHatWindow(beta)` | 0 | `beta` |

`alpha` and `beta` must each be in [0, 1]. Making a window is free; its image costs one cosine
a pixel, and has Photutils' bits.

### A window or a penalty of your own

`window` also takes a function of your own, as in Photutils: one that takes a shape and gives an
image of that shape with values from 0 to 1. `penalty` also takes an operator of your own, an
`Array[f64, 2]` with odd sides, whose transform's power is what the kernel is penalized for.
Here a window falls in a straight line from the centre, and the operator penalizes roughness
along the rows only, as for an image smeared along them:

```python
from math import exp, hypot
from photutils.psf_matching import make_kernel, make_wiener_kernel


def gaussian(size: int, sigma: f64) -> Array[f64, 2]:
    psf: Array[f64, 2] = Array.zeros((size, size))
    centre = f64(size - 1) / 2.0
    for i in range(size):
        for j in range(size):
            r2 = (f64(i) - centre) ** 2 + (f64(j) - centre) ** 2
            psf[i, j] = exp(-r2 / (2.0 * sigma * sigma))
    return psf


def cone(shape: tuple[int, int]) -> Array[f64, 2]:
    """1 at the centre, 0 at the middles of the edges and beyond."""
    y = f64(shape[0] - 1) / 2.0
    x = f64(shape[1] - 1) / 2.0
    taper: Array[f64, 2] = Array.zeros((shape[0], shape[1]))
    for i in range(shape[0]):
        for j in range(shape[1]):
            taper[i, j] = max(0.0, 1.0 - hypot(f64(i) / y - 1.0, f64(j) / x - 1.0))
    return taper


def main() -> Raises[None, ValueError]:
    sharp = gaussian(25, 1.5)
    broad = gaussian(25, 3.0)
    kernel = make_kernel(sharp, broad, window=cone)
    print(f"kernel centre {kernel[12, 12]:.6f}")
    along = Array.fill((1, 3), -1.0)
    along[0, 1] = 2.0
    wiener = make_wiener_kernel(sharp, broad, 0.01, penalty=along)
    print(f"along a row {wiener[12, 15]:.6f}, along a column {wiener[15, 12]:.6f}")
```

It prints, as Photutils does:

```text
kernel centre 0.019849
along a row 0.012167, along a column 0.012107
```

`make_kernel`, `make_wiener_kernel` and `create_matching_kernel` raise `ValueError` with
Photutils' messages for a window of another shape or with a value outside 0 to 1, and
`make_wiener_kernel` for an operator with an even side, a value that is not finite, nothing but
zeros, or a side longer than the PSFs'.

## `resize_psf`

`resize_psf(psf, input_pixel_scale, output_pixel_scale, order=3)` resamples `psf` from pixels of
one scale to pixels of another, so two PSFs share a pixel scale before matching. The new grid is
centred on the PSF's centre, `2 floor(c r) + 1` pixels a side for a half side `c` and scale
ratio `r`, and is read by `map_coordinates` with the spline of `order` (0 to 5), the edge pixels
repeated past the edge. The result is scaled to keep the PSF's sum. Its values have Photutils'
bits. Cost: the spline filter of the PSF and `(order + 1) ** 2` multiply-adds an output pixel.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.psf_matching import make_kernel` | The same | None |
| `window=` any callable of a shape | One of the five windows, or a function | A class of your own with `__call__` cannot be passed as a function yet |
| `penalty=` a 2-D array | The same | By name, `penalty=operator` |
| `make_kernel` of SciPy's pocketfft | Baryon's `fft2` | Kernels to about 1e-12 of their largest value, not to the bit |
| `resize_psf` of a result a billion pixels or more a side | `ValueError` | Photutils runs out of memory |
| A window with `alpha + beta` above 1 | The same `AstropyUserWarning` | None |
| `print(window)` | The fields | Not Photutils' short form |
| `create_matching_kernel` | The same | No deprecation warning |

## Validation

`crates/driver/tests/build/photutils_psf_matching.rs` checks these against 130 cases that
`tests/fixtures/psf_matching/record.py` recorded with Photutils 3.1.1: 40 windows of every kind and
shape from 1 by 1 to 11 by 11, 30 kernels and 30 Wiener kernels of noisy off-centre Gaussian PSFs
of 5 to 17 pixels a side with every window, penalty and a regularization from 1e-6 to 0.1, and 30
resized PSFs of every order. Windows and resized PSFs have the bits of Photutils on Baryon's
[correctly rounded functions](array-functions.md#correct-rounding); on macOS the test still allows
a window 1e-14 of its largest value (roadmap 3.31.3). Kernels agree to 1e-11 of their largest value
(1.2e-12 seen), the bound the chief designer approved (2026-12-20): Baryon's Fourier transforms are
not SciPy's, and against an 80-bit computation both sit about a rounding step from the truth,
Photutils' a little nearer on a typical kernel and the two alike at worst. Photutils' error
messages are checked too, and the page's examples run and print what the page shows. Windows and
operators of a program's own are checked in `functions_of_your_own_match_photutils`, to the ten
digits printed.
