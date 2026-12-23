"""Record AstroPy 8.0.3's other kernels, kernel arithmetic, `convolve_fft` and
`interpolate_replace_nans` for the tests of `astrobaryon.convolution` (roadmap 4.2.9.4).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with AstroPy 8.0.3, NumPy 2.5.5 and SciPy 1.18.1 installed. The variable turns off
NumPy's AVX-512 code, whose `power` and `exp` can round the last bit differently from the C
library's; the script checks that it is off. It writes, beside itself:

- `shapes.txt`: 140 kernels, 20 of each of `Ring2DKernel`, `Trapezoid1DKernel`,
  `TrapezoidDisk2DKernel`, `RickerWavelet1DKernel`, `RickerWavelet2DKernel`,
  `AiryDisk2DKernel` and `Moffat2DKernel`, of random sizes and sampling modes. Per kernel two
  lines: `kind a b x_size y_size mode factor is_bool`, `a` and `b` the kernel's two
  arguments, `None` where not given; the weights in C order, with the shape first.
- `sums.txt`: 80 cases of kernel arithmetic, each `first + second`, `first - second` and
  `first * scale` of two custom kernels of random lengths or shapes, odd or even. Per case
  five lines: `ndim scale separable_1 is_bool_1 separable_2 is_bool_2`; the first kernel's
  weights with its shape first; the second's; the sum, the difference and the product, each
  its shape and weights, or the sum and difference `error` and NumPy's message where AstroPy
  raises; and the flags of the sum, `separable is_bool`.
- `fft.txt`: 160 cases of `convolve_fft` on random lines and images with NaN and infinite
  values, with random kernels of odd or even sizes, each boundary, NaN treatment and padding.
  Per case five lines: `ndim shape... kernel_shape... boundary fill_value nan_treatment
  normalize_kernel preserve_nan psf_pad fft_pad dealias crop min_wt`; the data; the kernel;
  the mask, `0` or `1` per element, or `None`; the result, its shape first.
- `replace.txt`: 60 cases of `interpolate_replace_nans`, by `convolve` or by `convolve_fft`.
  Per case four lines: `ndim shape... kernel_shape... boundary fill_value fft`; the data; the
  kernel; the result.

Every float is written with `repr`, so it reads back to the same bits.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import math
import warnings
from pathlib import Path

import astropy
import numpy as np
from astropy.convolution import (
    AiryDisk2DKernel,
    CustomKernel,
    Moffat2DKernel,
    RickerWavelet1DKernel,
    RickerWavelet2DKernel,
    Ring2DKernel,
    Trapezoid1DKernel,
    TrapezoidDisk2DKernel,
    convolve,
    convolve_fft,
    interpolate_replace_nans,
)

HERE = Path(__file__).parent


def text(value):
    """A float as `repr` writes it, `nan`, `inf` and `-inf` as Python prints them."""
    return repr(float(value))


def weights_line(array):
    """An array's shape, then its values in C order."""
    return " ".join([str(n) for n in array.shape] + [text(v) for v in array.ravel()])


def optional(value):
    """`None` or the value as text."""
    return "None" if value is None else (text(value) if isinstance(value, float) else str(value))


def shape_cases(rng):
    """The lines of `shapes.txt`."""
    lines = []
    for kind in ["ring2d", "trapezoid1d", "trapezoiddisk2d", "ricker1d", "ricker2d", "airy2d",
                 "moffat2d"]:
        for _ in range(20):
            mode = str(rng.choice(["center", "linear_interp", "oversample"]))
            factor = int(rng.integers(1, 6))
            x_size = int(rng.integers(1, 16)) if rng.random() < 0.4 else None
            y_size = int(rng.integers(1, 16)) if x_size is not None and rng.random() < 0.5 else None
            b = None
            keywords = {"mode": mode, "factor": factor}
            if kind.endswith("2d"):
                keywords.update(x_size=x_size, y_size=y_size)
            else:
                keywords.update(x_size=x_size)
                y_size = None
            if kind == "ring2d":
                a, b = float(rng.uniform(0.5, 5)), float(rng.uniform(0.5, 3))
                kernel = Ring2DKernel(a, b, **keywords)
            elif kind == "trapezoid1d":
                a, b = float(rng.uniform(0.5, 8)), float(rng.uniform(0.2, 2))
                kernel = Trapezoid1DKernel(a, slope=b, **keywords)
            elif kind == "trapezoiddisk2d":
                a, b = float(rng.uniform(0.5, 5)), float(rng.uniform(0.3, 2))
                kernel = TrapezoidDisk2DKernel(a, slope=b, **keywords)
            elif kind == "ricker1d":
                a = float(rng.uniform(0.3, 3))
                kernel = RickerWavelet1DKernel(a, **keywords)
            elif kind == "ricker2d":
                a = float(rng.uniform(0.3, 2))
                kernel = RickerWavelet2DKernel(a, **keywords)
            elif kind == "airy2d":
                a = float(rng.uniform(0.3, 2.5))
                kernel = AiryDisk2DKernel(a, **keywords)
            else:
                a, b = float(rng.uniform(0.5, 3)), float(rng.uniform(1.2, 5))
                kernel = Moffat2DKernel(a, b, **keywords)
            header = [kind, text(a), optional(b), optional(x_size), optional(y_size), mode,
                      str(factor), str(int(kernel.is_bool))]
            lines.append(" ".join(header))
            lines.append(weights_line(kernel.array))
    return lines


def custom(rng, ndim):
    """A custom kernel of random weights, odd or even, with random flags, as `CustomKernel`
    would give for odd sizes and `Kernel1D(array=...)` for any."""
    if ndim == 1:
        shape = (int(rng.integers(1, 9)),)
    else:
        shape = (int(rng.integers(1, 6)), int(rng.integers(1, 6)))
    array = rng.uniform(-1, 1, shape)
    return array, bool(rng.random() < 0.5), bool(rng.random() < 0.5)


def sum_cases(rng):
    """The lines of `sums.txt`."""
    from astropy.convolution import Kernel1D, Kernel2D

    lines = []
    for case in range(80):
        ndim = 1 if case < 40 else 2
        made = Kernel1D if ndim == 1 else Kernel2D
        first, sep1, bool1 = custom(rng, ndim)
        second, sep2, bool2 = custom(rng, ndim)
        scale = float(rng.uniform(-3, 3))
        one = made(array=first.copy())
        one._separable, one._is_bool = sep1, bool1
        two = made(array=second.copy())
        two._separable, two._is_bool = sep2, bool2
        lines.append(" ".join([str(ndim), text(scale), str(int(sep1)), str(int(bool1)),
                               str(int(sep2)), str(int(bool2))]))
        lines.append(weights_line(first))
        lines.append(weights_line(second))
        results = []
        flags = "None"
        for operation in ("add", "sub"):
            try:
                result = one + two if operation == "add" else one - two
                results.append(weights_line(result.array))
                flags = f"{int(result.separable)} {int(result.is_bool)}"
            except ValueError as error:
                results.append("error " + str(error))
        product = made(array=first.copy()) * scale
        results.append(weights_line(product.array))
        lines.append(" | ".join(results))
        lines.append(flags)
    return lines


def data_values(rng, size):
    """Normal data with a few NaN and infinite values."""
    values = rng.normal(rng.uniform(-50, 50), rng.uniform(0.1, 20), size)
    if rng.random() < 0.6:
        for _ in range(rng.integers(1, 4)):
            values[rng.integers(size)] = rng.choice([np.nan, np.inf, -np.inf])
    return values


def fft_cases(rng):
    """The lines of `fft.txt`."""
    lines = []
    while len(lines) < 5 * 160:
        if rng.random() < 0.5:
            shape = (int(rng.integers(1, 40)),)
            kernel_shape = (int(rng.integers(1, 12)),)
        else:
            shape = (int(rng.integers(1, 14)), int(rng.integers(1, 14)))
            kernel_shape = (int(rng.integers(1, 8)), int(rng.integers(1, 8)))
        data = data_values(rng, int(np.prod(shape))).reshape(shape)
        kernel = rng.uniform(0, 1, kernel_shape)
        if rng.random() < 0.15:
            kernel -= 0.3
        boundary = [None, "fill", "fill", "wrap"][int(rng.integers(4))]
        fill_value = float(rng.choice([0.0, 0.0, 1.5, -2.0, np.nan]))
        nan_treatment = str(rng.choice(["interpolate", "fill"]))
        normalize = bool(rng.random() < 0.7)
        preserve = bool(rng.random() < 0.3)
        mask = rng.random(shape) < 0.15 if rng.random() < 0.3 else None
        psf_pad = None if boundary == "wrap" else [None, True, False][int(rng.integers(3))]
        fft_pad = None if boundary == "wrap" else [None, True, False][int(rng.integers(3))]
        dealias = boundary != "wrap" and bool(rng.random() < 0.2)
        crop = bool(rng.random() < 0.8)
        min_wt = float(rng.choice([0.0, 0.0, 0.3]))
        try:
            result = convolve_fft(
                data, kernel, boundary=boundary, fill_value=fill_value,
                nan_treatment=nan_treatment, normalize_kernel=normalize, mask=mask,
                preserve_nan=preserve, psf_pad=psf_pad, fft_pad=fft_pad, dealias=dealias,
                crop=crop, min_wt=min_wt,
            )
        except Exception:
            continue  # a sum near 0 or a NaN fill: the error tests check those
        header = [str(len(shape))] + [str(n) for n in shape + kernel_shape] + [
            str(boundary), text(fill_value), nan_treatment, str(int(normalize)),
            str(int(preserve)), str(psf_pad), str(fft_pad), str(int(dealias)), str(int(crop)),
            text(min_wt),
        ]
        lines.append(" ".join(header))
        lines.append(" ".join(text(v) for v in data.ravel()))
        lines.append(" ".join(text(v) for v in kernel.ravel()))
        lines.append("None" if mask is None else " ".join(str(int(v)) for v in mask.ravel()))
        lines.append(weights_line(result))
    return lines


def replace_cases(rng):
    """The lines of `replace.txt`."""
    lines = []
    while len(lines) < 4 * 60:
        if rng.random() < 0.5:
            shape = (int(rng.integers(3, 30)),)
            kernel_shape = (int(rng.choice([1, 3, 5, 7])),)
        else:
            shape = (int(rng.integers(2, 10)), int(rng.integers(2, 10)))
            kernel_shape = (int(rng.choice([1, 3, 5])), int(rng.choice([1, 3, 5])))
        data = rng.normal(10, 3, shape)
        for _ in range(rng.integers(0, 4)):
            data[tuple(int(rng.integers(n)) for n in shape)] = np.nan
        kernel = rng.uniform(0.1, 1, kernel_shape)
        boundary = str(rng.choice(["fill", "extend", "wrap"]))
        fill_value = float(rng.choice([0.0, 2.0]))
        fft = bool(rng.random() < 0.5)
        if fft and boundary == "extend":
            boundary = "fill"
        method = convolve_fft if fft else convolve
        result = interpolate_replace_nans(
            data, kernel, convolve=method, boundary=boundary, fill_value=fill_value,
        )
        header = [str(len(shape))] + [str(n) for n in shape + kernel_shape] + [
            boundary, text(fill_value), str(int(fft)),
        ]
        lines.append(" ".join(header))
        lines.append(" ".join(text(v) for v in data.ravel()))
        lines.append(" ".join(text(v) for v in kernel.ravel()))
        lines.append(" ".join(text(v) for v in result.ravel()))
    return lines


def main():
    """Write the four files."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    sample = np.random.default_rng(0).uniform(0, 1, 10000)
    assert all(sample**4 == [math.pow(x, 4.0) for x in sample]), "turn off NumPy's AVX-512"
    assert all(np.exp(-sample) == [math.exp(-x) for x in sample]), "turn off NumPy's AVX-512"
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(4294)
    (HERE / "shapes.txt").write_text("\n".join(shape_cases(rng)) + "\n")
    (HERE / "sums.txt").write_text("\n".join(sum_cases(rng)) + "\n")
    (HERE / "fft.txt").write_text("\n".join(fft_cases(rng)) + "\n")
    (HERE / "replace.txt").write_text("\n".join(replace_cases(rng)) + "\n")


if __name__ == "__main__":
    main()
