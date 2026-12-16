# Convolution with kernels: `astrobaryon.convolution`

`astrobaryon.convolution` is AstroPy's convolution of lines and images with kernels: smoothing
an image with a Gaussian the size of a star before finding the stars, averaging a spectrum with
a box, and filling in bad pixels from their neighbours as it goes (roadmap 4.2.9.1). It keeps
the names of `astropy.convolution`, and every value has AstroPy 8.0.2's bits.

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

## What it holds

| Name | What it does |
| --- | --- |
| `convolve(array, kernel, boundary="fill", fill_value=0.0, nan_treatment="interpolate", normalize_kernel=True, mask=None, preserve_nan=False, normalization_zero_tol=1e-8)` | `array`, a line or an image, convolved with `kernel`: an array of the same rank with an odd size along each axis, or a `Kernel1D` or `Kernel2D` |
| `Gaussian1DKernel(stddev, x_size=None, mode="center", factor=10)` | A Gaussian of standard deviation `stddev` pixels, 8 standard deviations wide by default, rounded up to odd |
| `Gaussian2DKernel(x_stddev, y_stddev=None, theta=0.0, x_size=None, y_size=None, mode="center", factor=10)` | A two-dimensional Gaussian, `theta` radians counterclockwise; round when `y_stddev` is not given |
| `Box1DKernel(width, x_size=None)`, `Box2DKernel(width, x_size=None, y_size=None)` | A box or square `width` pixels across, the pixels it cuts weighted by the part inside |
| `Tophat2DKernel(radius, x_size=None, y_size=None, mode="center", factor=10)` | A disk of `radius` pixels |
| `CustomKernel(array)` | A kernel of any odd-sized weights, kept as given |
| `Kernel1D(array)`, `Kernel2D(array)` | What every kernel is: `kernel.array`, `shape` (images), `center`, `dimension`, `separable`, `is_bool`, `truncation` (how far the weights' sum is from 1) and `kernel.normalize(mode="integral")`, which divides by the sum, or by the largest weight with `"peak"` |
| `KernelSizeError` | The error for an even kernel, or, with no boundary, a kernel as long as the data |

Every kernel but `CustomKernel` is normalized to sum to 1. Its weights are its model sampled at
each pixel: at the pixel's centre (`mode="center"`), as the mean of the model at its edges or
corners (`"linear_interp"`, which the box kernels always use), or as the mean of `factor`
samples across it each way (`"oversample"`), each as AstroPy's `discretize_model` computes it.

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

## Cost

One multiply and one add per data value and kernel weight, in AstroPy's order, and a copy of the
data padded by half the kernel each way: a 2000 by 2000 image with a 9 by 9 kernel is about 324
million multiply-adds. Sampling a kernel evaluates its model once per pixel, four times with
`"linear_interp"`, or `factor` squared times with `"oversample"`.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.convolution import convolve, Gaussian2DKernel` | `from astrobaryon.convolution import convolve, Gaussian2DKernel` | None |
| `convolve(data, kernel, boundary="extend", nan_treatment="fill", mask=m, preserve_nan=True)` | The same | None, to the last bit |
| `isinstance(k, Gaussian2DKernel)`, `k.model` | Not provided | `Gaussian2DKernel` is a function that returns a `Kernel2D`, since Baryon has no inheritance; the model is not kept |
| `Gaussian2DKernel(2.0, mode="integrate")` | Not yet | Integrating the model over each pixel needs `SciPy`'s `dblquad`; `"oversample"` with a large `factor` comes close |
| `convolve(array, kernel)` with a 3-dimensional array, or a `Quantity` | Not yet | Lines and images of plain numbers |
| `normalize_kernel=my_function` | Not yet | True or False |
| `convolve(kernel1, kernel2)`, `kernel1 + kernel2`, `2 * kernel` | Not yet | Convolve or add their `array`s |
| `convolve_fft`, `interpolate_replace_nans`, `discretize_model` with your own model | Not yet | Roadmap 4.2.9 |
| `Gaussian2DKernel(0.0)`, or any kernel of width, standard deviation or radius 0 | Raises `ValueError` | `AstroPy` divides by the width and raises `ZeroDivisionError`, which Baryon does not have |
| `Box1DKernel(3, mode="center")` | `Box1DKernel(3.0)` | AstroPy ignores `mode` for box kernels; AstroBaryon does not take it |
| `AiryDisk2DKernel`, `Moffat2DKernel`, `Ring2DKernel`, `Trapezoid1DKernel`, `TrapezoidDisk2DKernel`, `RickerWavelet1DKernel` and `RickerWavelet2DKernel` | Not yet | Roadmap 4.2.9; `CustomKernel` takes their weights |
| `CustomKernel([1, 2, 1])` | `CustomKernel(Array([1.0, 2.0, 1.0]))` | An array of floats |

## Validation

[`record.py`](../../crates/driver/tests/fixtures/astrobaryon_stats/record.py) runs AstroPy 8.0.2
with NumPy 2.5.5 and writes 100 kernels, 20 of each of the five, of random sizes, widths,
angles and sampling modes, and 150 convolutions of random lines and images with NaN values,
masks, random kernels with and without negative weights, every boundary and NaN treatment, and
kernels normalized or not. `crates/driver/tests/build/astrobaryon_convolution.rs` builds the
same kernels and convolutions and compares every value bit for bit, then checks the errors and
the kernels' properties.

The convolution is sums of products, the same bits on every processor. The Gaussian kernels go
through the C library's `exp`, `sin` and `cos`: on Linux they are glibc's, as NumPy's are on a
processor without AVX-512, and the weights match to the last bit; `record.py` turns NumPy's
AVX-512 code off to record them, since its own vector code can differ in the last bit. On macOS
the test allows 1e-14 relative, the bound the chief designer approved for the platform's maths
library.
