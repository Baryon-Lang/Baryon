# Convolution with kernels: `astrobaryon.convolution`

`astrobaryon.convolution` is AstroPy's convolution of lines and images with kernels: smoothing
an image with a Gaussian the size of a star before finding the stars, averaging a spectrum with
a box, and filling in bad pixels from their neighbours as it goes (roadmap 4.2.9.1 and 4.2.9.4).
It keeps the names of `astropy.convolution`. `convolve`, the kernels and kernel arithmetic give
AstroPy 8.0's bits; `convolve_fft`, which convolves by fast Fourier transforms, agrees with
AstroPy's to the rounding of the transforms ([accuracy](#validation)).

```python
from astrobaryon.convolution import Box1DKernel, Gaussian2DKernel, KernelSizeError, convolve
from math import nan


def main() -> Raises[None, ValueError | KernelSizeError | IndexError]:
    line = Array([1.0, 2.0, nan, 4.0, 8.0, 1.0])
    box = Box1DKernel(3.0)
    print(box.array)
    print(convolve(line, box))
    print(convolve(line, box, boundary="extend", preserve_nan=True))
    kernel = Gaussian2DKernel(1.0, x_size=3)
    print(kernel.array[1, :])
```

It prints:

```text
[0.33333333 0.33333333 0.33333333]
[1.         1.5        3.         6.         4.33333333 3.        ]
[1.33333333 1.5               nan 6.         4.33333333 3.33333333]
[0.1238414  0.20417996 0.1238414 ]
```

Every line is what AstroPy 8.0.2 prints. The NaN in `line` is interpolated over: the
kernel's weights on its neighbours are scaled to sum to 1. The worked example
[`sky_background.byn`](../examples/sky_background.byn) smooths a star field with a Gaussian
kernel the size of its stars.

The other functions and kernels of roadmap 4.2.9.4:

```python
from astrobaryon.convolution import (
    Box1DKernel, Gaussian1DKernel, KernelSizeError, RickerWavelet1DKernel, Ring2DKernel,
    convolve_fft, interpolate_replace_nans,
)
from math import nan


def main() -> Raises[None, ValueError | KernelSizeError | IndexError]:
    line = Array([1.0, 2.0, nan, 4.0, 8.0, 1.0])
    box = Box1DKernel(3.0)
    print(convolve_fft(line, box))
    print(interpolate_replace_nans(line, box))
    ring = Ring2DKernel(1.0, 1.0)
    print(ring.shape, ring.array[2, :])
    mixed = Box1DKernel(3.0) + 0.5 * Gaussian1DKernel(1.0)
    print(len(mixed.array), round(mixed.array.sum(), 12))
    hat = RickerWavelet1DKernel(1.0)
    print(hat.array[4])
```

It prints what AstroPy 8.0.3 prints:

```text
[1.         1.5        3.         6.         4.33333333 3.        ]
[1. 2. 3. 4. 8. 1.]
(5, 5) [0.08333333 0.08333333 0.         0.08333333 0.08333333]
9 1.5
0.3989422804014327
```

`interpolate_replace_nans` changes only the NaN value, to the box mean of its neighbours. A
ring kernel suits a local background around a star; the sum of two kernels is centred on both;
and the Ricker wavelet keeps its height, 1/√(2π) for width 1, since a wavelet is not normalized.

## What it holds

| Name | What it does |
| --- | --- |
| `convolve(array, kernel, boundary="fill", fill_value=0.0, nan_treatment="interpolate", normalize_kernel=True, mask=None, preserve_nan=False, normalization_zero_tol=1e-8)` | `array`, a line or an image, convolved with `kernel`: an array of the same rank with an odd size along each axis, or a `Kernel1D` or `Kernel2D` |
| `convolve_fft(array, kernel, boundary="fill", fill_value=0.0, nan_treatment="interpolate", normalize_kernel=True, normalization_zero_tol=1e-8, preserve_nan=False, mask=None, crop=True, *, fft_pad=None, psf_pad=None, min_wt=0.0, allow_huge=False, dealias=False)` | The same convolution by fast Fourier transforms, with a kernel of any size, odd or even ([by transforms](#convolution-by-transforms)) |
| `interpolate_replace_nans(array, kernel, boundary="fill", fill_value=0.0, fft=False)` | A copy of `array` with each NaN replaced by the kernel-weighted mean of the values around it, by `convolve`, or by `convolve_fft` with `fft=True` |
| `Gaussian1DKernel(stddev, x_size=None, mode="center", factor=10)` | A Gaussian of standard deviation `stddev` pixels, 8 standard deviations wide by default, rounded up to odd |
| `Gaussian2DKernel(x_stddev, y_stddev=None, theta=0.0, x_size=None, y_size=None, mode="center", factor=10)` | A two-dimensional Gaussian, `theta` radians counterclockwise; round when `y_stddev` is not given |
| `Box1DKernel(width, x_size=None)`, `Box2DKernel(width, x_size=None, y_size=None)` | A box or square `width` pixels across, the pixels it cuts weighted by the part inside |
| `Tophat2DKernel(radius, x_size=None, y_size=None, mode="center", factor=10)` | A disk of `radius` pixels |
| `Ring2DKernel(radius_in, width, x_size=None, y_size=None, mode="center", factor=10)` | A ring from `radius_in` to `radius_in + width` pixels, as wide as its outer diameter by default |
| `Trapezoid1DKernel(width, slope=1.0, x_size=None, mode="center", factor=10)` | A flat top `width` pixels wide with sides of `slope`, `width + 2 / slope` wide by default |
| `TrapezoidDisk2DKernel(radius, slope=1.0, x_size=None, y_size=None, mode="center", factor=10)` | A disk of `radius` pixels whose edge falls with `slope` |
| `RickerWavelet1DKernel(width, x_size=None, mode="center", factor=10)`, `RickerWavelet2DKernel(width, x_size=None, y_size=None, mode="center", factor=10)` | The Ricker wavelet, a "Mexican hat": the negative second derivative of a Gaussian of standard deviation `width`, centre 1/(√(2π) width³) or 1/(π width⁴), not normalized; it finds peaks of that width and removes smooth backgrounds |
| `AiryDisk2DKernel(radius, x_size=None, y_size=None, mode="center", factor=10)` | The Airy pattern of a round aperture, its first dark ring at `radius` pixels, 8 radii wide by default |
| `Moffat2DKernel(gamma, alpha, x_size=None, y_size=None, mode="center", factor=10)` | A Moffat profile of core width `gamma` and power `alpha`, 4 FWHM wide by default |
| `Model1DKernel(model, x_size, mode="center", factor=10)`, `Model2DKernel(model, x_size, y_size=None, mode="center", factor=10)` | Any fittable model, the library's or a program's own, sampled at `x_size` pixels, or on `y_size` rows of them, centred on 0 and not normalized |
| `discretize_model(model, x_range, mode="center", factor=10)`, `discretize_model(model, x_range, *, y_range, mode="center", factor=10)` | Any fittable model sampled in each pixel from `x_range[0]` up to `x_range[1]`, or on an image whose rows run over `y_range`: a line or an image of values, not a kernel. A range may start anywhere, and its ends are a whole number apart, or `ValueError` |
| `kernel_arithmetics(kernel, value, operation)` | `kernel + value` for `"add"`, `kernel - value` for `"sub"`, and `kernel * value` with a number for `"mul"` |
| `CustomKernel(array)` | A kernel of any odd-sized weights, kept as given |
| `Kernel1D(array)`, `Kernel2D(array)` | What every kernel is: `kernel.array`, `shape` (images), `center`, `dimension`, `separable`, `is_bool`, `truncation` (how far the weights' sum is from 1) and `kernel.normalize(mode="integral")`, which divides by the sum, or by the largest weight with `"peak"` |
| `KernelSizeError` | The error for an even kernel, or, with no boundary, a kernel as long as the data |
| `KernelArithmeticError` | AstroPy's error for a kernel operation it does not support, which `kernel_arithmetics` raises; `+`, `-` and `*` do not compile instead |

Every kernel but `CustomKernel`, the Ricker wavelets and the model kernels has weights normalized to
sum to 1. Its weights are its model sampled at each pixel: at the pixel's centre (`mode="center"`),
as the mean of the model at its edges or corners (`"linear_interp"`, which the box kernels always
use), as the mean of `factor` samples across it each way (`"oversample"`), or as the model
integrated over the pixel to 1.49e-8 (`"integrate"`), each as AstroPy's `discretize_model` computes
it. Where the integral does not come within 1.49e-8, as at the edge of a ring, an
`AstropyUserWarning` gives SciPy's text for why.

### Boundaries and missing values

`boundary` says what lies outside the data: `fill_value` (`"fill"`), the end values repeated
(`"extend"`), the data repeated (`"wrap"`), or nothing (None), which leaves the values within
half a kernel of each edge 0.

A NaN value, or one `mask` marks True, is interpolated over by default: each result sums the
kernel's weights only over the values that are not NaN and divides by those weights' sum. A
value with no neighbour that is not NaN stays NaN. With `nan_treatment="fill"` the NaN values
take `fill_value` instead, and `preserve_nan=True` makes the values NaN at the start NaN in the
result. As in AstroPy, the interpolation runs only when the data hold a NaN or the fill value is
NaN; otherwise the plain sums are divided by the kernel's sum, which can round the last bit
differently.

A kernel that sums to less than 0.01, or to within `normalization_zero_tol` of 0, cannot be
normalized: `convolve` raises `ValueError`, unless `normalize_kernel=False` and the data hold no
NaN to interpolate over. An unknown boundary or NaN treatment, an empty array and an unknown
sampling mode raise `ValueError`, and a mask of another shape `IndexError`, each with AstroPy's
or NumPy's message.

### Kernel arithmetic

`kernel + other` and `kernel - other` add or subtract two kernels of the same rank with their
centres on each other, the smaller added into the middle of the larger: separable when both
are, boolean when either is. A smaller kernel of even size, which has no middle, raises
`ValueError` with NumPy's message, as AstroPy does. `kernel * 2.0` and `2.0 * kernel` scale
every weight. A kernel times a kernel, or a line kernel plus an image kernel, does not compile:
AstroPy raises `KernelArithmeticError` for them when the program runs.

### Convolution by transforms

`convolve_fft` multiplies the transforms of the data and the kernel. Its result is the same
convolution as `convolve`'s, but for the edges, which follow `boundary`:

- `"fill"`, the default, and None pad the data with `fill_value` by the kernel's size
  (`psf_pad`), then to a length the transform is fast at (`fft_pad`), the smallest whose prime
  factors are 2, 3, 5, 7 and 11. `psf_pad=False` keeps the padding to the larger of the two
  sizes, so the data wrap around at the edges.
- `"wrap"` repeats the data, as the transform does without padding; padding is refused.
- `"extend"` has no transform form: it raises `ValueError`.
- `dealias=True` pads by half again, and `crop=False` returns the whole padded result.

NaN and infinite values are interpolated over as `convolve` does, by convolving the weights
with the same kernel, or take `fill_value` with `nan_treatment="fill"`. A value whose weight is
below `min_wt` becomes NaN; with `min_wt=0` a value with no weight at all becomes 0, where
`convolve` leaves it NaN. The errors are AstroPy's: a kernel that sums below 0.01 when it must
be normalized, one that sums to about 0 with NaN values to interpolate, a NaN `fill_value` for
NaN values, and arrays past a gigabyte without `allow_huge=True`.

## Cost

One multiply and one add per data value and kernel weight, in AstroPy's order, and a copy of the
data padded by half the kernel each way: a 2000 by 2000 image with a 9 by 9 kernel is about 324
million multiply-adds. Sampling a kernel evaluates its model once per pixel, four times with
`"linear_interp"`, `factor` squared times with `"oversample"`, or 441 times and more with
`"integrate"`. The rows of an image, the
pieces of a line longer than 4096 values and the rows of a kernel or a `discretize_model` image of
8,192 samples or more run on every core. `Gaussian2DKernel(20.0, mode="oversample")`, 161 by 161
pixels of 100 samples, takes 10 ms on one core and 3 on four, where AstroPy takes 50.

A model of your own, in `Model2DKernel` or `discretize_model`, is given every point in one call, on
one core, as AstroPy gives them, so it may look at all of them, to divide by their sum say. The
library's models are given a row of pixels at a time.

Missing values interpolated over cost a second add per value and weight in the rows that they
reach, so `convolve` takes up to about twice as long. `interpolate_replace_nans` works out only the
missing values while they are less than an eighth of all. An image of 1024 by 1024 with a 9 by 9
kernel, beside AstroPy, which uses one core:

| Call | Missing | One core | Four cores | AstroPy |
| --- | --- | ---: | ---: | ---: |
| `convolve` | none | 15 ms | 8 ms | 63 ms |
| `convolve` | one in 77 | 26 ms | 12 ms | 90 ms |
| `interpolate_replace_nans` | one in 77 | 5 ms | 5 ms | 108 ms |
| `interpolate_replace_nans` | one in 5 | 42 ms | 20 ms | 267 ms |

`convolve_fft` takes five transforms of the padded size n, three with `nan_treatment="fill"`, each
about 5 n log₂ n operations, and holds three complex arrays of n with two more during a transform.
Rows that are equal are transformed once: the zeros above and below the kernel, and the weights of
the rows with nothing missing. The transforms run on every core. A 2000 by 2000 image with a 101 by
101 kernel pads to 2112 by 2112 and costs about 0.5 billion operations per transform, where
`convolve` would take 41 billion multiply-adds. With a kernel of 25 weights a side, on a 2.3 GHz
Xeon, beside AstroPy, which uses one core:

| Data | One core | Four cores | AstroPy |
| --- | ---: | ---: | ---: |
| 1000 by 1000 | 0.18 s | 0.07 s | 0.15 s |
| 2048 by 2048 | 0.84 s | 0.33 s | 0.73 s |
| a line of 1 000 000 | 0.45 s | 0.24 s | 0.17 s |

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.convolution import convolve, Gaussian2DKernel` | `from astrobaryon.convolution import convolve, Gaussian2DKernel` | None |
| `convolve(data, kernel, boundary="extend", nan_treatment="fill", mask=m, preserve_nan=True)` | The same | None, to the last bit |
| `isinstance(k, Gaussian2DKernel)`, `k.model` | Not provided | `Gaussian2DKernel` is a function that returns a `Kernel2D`, since Baryon has no inheritance; the model is not kept |
| `Gaussian2DKernel(2.0, mode="integrate")` | The same | None, to the last bit; a ring, disk or trapezoid disk, whose edge crosses pixels, takes a fraction of a second, where AstroPy takes minutes |
| `convolve(array, kernel)` with a 3-dimensional array, or a `Quantity` | Coming | Lines and images of plain numbers |
| `normalize_kernel=my_function` | Coming | True or False |
| `kernel1 + kernel2`, `kernel1 - kernel2`, `2 * kernel` | The same | `2 * kernel` leaves `kernel` as it was, where AstroPy scales the original's weights too |
| `kernel1 * kernel2` | Does not compile | AstroPy raises `KernelArithmeticError` |
| `Model1DKernel(Gaussian1D(1, 0, 2), x_size=9)`, `Model2DKernel(model, x_size=9)` | `Model1DKernel(Gaussian1D(1.0, 0.0, 2.0), 9)` | None, to the last bit where the model's values are AstroPy's; `x_size` must be given, where AstroPy raises `AttributeError` without it; a polynomial makes a kernel, where AstroPy raises `TypeError` since its polynomials are not `Fittable1DModel`s |
| `discretize_model(model, (-2, 3), (-4, 5))` | `discretize_model(model, (-2, 3), y_range=(-4, 5))` | `y_range` is given by name; the model is a fittable model, not a plain function. The same values to the last bit |
| `kernel_arithmetics(kernel, 2.0, "mul")` | The same | `kernel` stays as it was, as with `*`; two kernels with an unknown operation raise `KernelArithmeticError`, where AstroPy raises `UnboundLocalError` |
| `convolve(kernel1, kernel2)` | Coming | Convolve their `array`s |
| `convolve_fft(data, kernel, ...)` | The same | Within about 1e-15 of the largest value, not to the bit; an unknown boundary raises `ValueError`, where AstroPy runs it without padding; `"extend"` raises `ValueError`, not `NotImplementedError` |
| `convolve_fft(data, kernel, ..., crop, return_fft, fft_pad)`, without names | `fft_pad=` and the settings after it are given by name | `return_fft` stands before them in AstroPy, so a value by place would set another one |
| `convolve_fft(..., return_fft=True)`, `fftn=`, `ifftn=`, `complex_dtype=`, `normalize_kernel=my_function` | Coming | The result in real space only |
| `interpolate_replace_nans(data, kernel, convolve=convolve_fft)` | `interpolate_replace_nans(data, kernel, fft=True)` | A switch, not a function |
| `Gaussian2DKernel(0.0)`, or any kernel of width, standard deviation or radius 0 | Raises `ValueError` | `AstroPy` divides by the width and raises `ZeroDivisionError`, which Baryon does not have |
| `Box1DKernel(3, mode="center")` | `Box1DKernel(3.0)` | AstroPy ignores `mode` for box kernels; AstroBaryon does not take it |
| `AiryDisk2DKernel`, `Moffat2DKernel`, `Ring2DKernel`, `Trapezoid1DKernel`, `TrapezoidDisk2DKernel`, `RickerWavelet1DKernel` and `RickerWavelet2DKernel` | The same | None, to the last bit, but for `AiryDisk2DKernel`: within 1e-15 of its largest weight, through Baryon's `j1`; a slope, width or ring area of 0 raises `ValueError` where AstroPy raises `ZeroDivisionError`, and a negative ring radius or width raises `ValueError` where AstroPy raises its `InputParameterError`, a `ValueError` too |
| `CustomKernel([1, 2, 1])` | `CustomKernel(Array([1.0, 2.0, 1.0]))` | An array of floats |
| `custom + kernel`, `custom - kernel`, `custom * 2.0` with a `CustomKernel` | The same | They work: a `CustomKernel` is a `Kernel1D` or `Kernel2D`. AstroPy raises `KernelArithmeticError` for any of them, since its `CustomKernel` is neither class |

## Validation

[`record.py`](../../crates/driver/tests/fixtures/astrobaryon_stats/record.py) runs AstroPy 8.0.2
with NumPy 2.5.5 and writes 100 kernels, 20 of each of the five, of random sizes, widths,
angles and sampling modes, and 150 convolutions of random lines and images with NaN values,
masks, random kernels with and without negative weights, every boundary and NaN treatment, and
kernels normalized or not. `crates/driver/tests/build/astrobaryon_convolution.rs` builds the
same kernels and convolutions and compares every value bit for bit, then checks the errors and
the kernels' properties.

The convolution is sums of products, the same bits on every processor. The Gaussian kernels go
through `exp`, `sin` and `cos`: the recorder runs NumPy on Baryon's [correctly rounded
functions](array-functions.md#correct-rounding), and the weights match to the last bit.

[`record.py`](../../crates/driver/tests/fixtures/astrobaryon_convolution/record.py) of roadmap
4.2.9.4 runs AstroPy 8.0.3 and writes 140 of the other kernels, 80 cases of kernel arithmetic, 160
cases of `convolve_fft` with every boundary, NaN treatment and padding, and 60 of
`interpolate_replace_nans`; `crates/driver/tests/build/astrobaryon_convolution_fft.rs` checks them.
The kernels and the arithmetic match to the last bit, and the Airy kernel within 1e-15 of its
largest weight. `convolve_fft` matches within 1.2e-15 of each case's largest value, held to 1e-14:
Baryon's transforms are its own, and round differently from NumPy's pocketfft.

[`record_models.py`](../../crates/driver/tests/fixtures/astrobaryon_convolution/record_models.py)
writes 190 model kernels of ten of the library's models, each sampling mode, 30 of them
integrated, and odd or even size, and
`crates/driver/tests/build/astrobaryon_convolution_model_kernels.rs` checks them: every weight
matches to the last bit, as the models' values do. It also builds kernels of a program's own
models, and compares six of the named kernels, integrated.

[`record.py`](../../crates/driver/tests/fixtures/astrobaryon_nddata_tools/record.py) of roadmap
4.2.15.6 writes 24 cases of `discretize_model`, on ranges that start anywhere and in every mode, and
24 of `kernel_arithmetics`: every value and message matches to the last bit.
