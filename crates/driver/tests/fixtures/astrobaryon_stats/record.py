"""Record AstroPy 8.0.2's sigma clipping, robust statistics and convolution for the tests of
`astrobaryon.stats` and `astrobaryon.convolution` (roadmap 4.2.9.1).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

`clip.txt` was recorded again with AstroPy 8.0.3, which keeps the bounds of a pass that rejects
every value, so every value is clipped, where 8.0.2 ran one more pass on no values, got NaN
bounds and clipped none (roadmap 1.9.1043). `robust.txt` was too: 8.0.3's `biweight_location` is
NaN where the median absolute deviation is NaN, where 8.0.2 gave `M` (roadmap 1.9.2000), which
changed one case, with an infinite `M`. The other files are 8.0.2's, and 8.0.3 gives the same.

Run it with AstroPy 8.0.2 or 8.0.3 and NumPy 2.5.5 installed, and without the optional `bottleneck`
package, whose medians and sums `astropy.stats` would use instead of NumPy's. The variable
turns off NumPy's AVX-512 code, whose `power`, `exp`, `sin` and `cos` can round the last bit
differently from the C library's, so the biweight midvariance and the Gaussian kernels are what
NumPy gives on any other processor; the script checks that it is off. It writes, beside itself:

- `clip.txt`: 120 cases of `sigma_clip` on random data with outliers, ties, NaN and infinite
  values, one-dimensional or 2 to 7 by 2 to 9 images, with random settings. Per case five lines:
  `ndim n` or `ndim rows columns`, then `sigma sigma_lower sigma_upper maxiters cenfunc stdfunc
  axis ddof mask_value` on the same line, `None` where not given; the data in C order; the
  clipped data, NaN where clipped, as `sigma_clip(...).filled(nan)` with no axis and
  `sigma_clip(..., masked=False)` with one; the mask, `0` or `1` per element; and
  `sigma_clipped_stats` of the data with no axis, the mask and `mask_value` given and
  `std_ddof=ddof`, then the final bounds `SigmaClip(...)(data, axis, return_bounds=True)` gives,
  for one-dimensional data only.
- `robust.txt`: 80 cases of the robust statistics of a whole array. Per case three lines: `ndim
  n` or `ndim rows columns`, then `ignore_nan c_location c_scale M modify_sample_size`; the data;
  `median_absolute_deviation`, `mad_std`, `biweight_location`, `biweight_midvariance` and
  `biweight_scale` of the data with those settings.
- `kernels.txt`: 100 kernels, 20 of each of `Gaussian1DKernel`, `Gaussian2DKernel`,
  `Box1DKernel`, `Box2DKernel` and `Tophat2DKernel`, of random sizes and sampling modes. Per
  kernel two lines: `kind a b theta x_size y_size mode factor`, `a` the standard deviation,
  width or radius, `b` the second standard deviation, `None` where not given; the weights in C
  order, with the shape first.
- `convolve.txt`: 150 cases of `convolve` with random odd-sized kernels, some with negative
  weights, on random lines and images with NaN values, with each boundary and NaN treatment.
  Per case five lines: `ndim shape... kernel_shape... boundary fill_value nan_treatment
  normalize_kernel preserve_nan`; the data; the kernel; the mask, `0` or `1` per element, or
  `None`; the result.

Every float is written with `repr`, so it reads back to the same bits.
"""

import math
import warnings
from pathlib import Path

import astropy
import numpy as np
from astropy.stats import (
    SigmaClip,
    biweight_location,
    biweight_midvariance,
    biweight_scale,
    mad_std,
    median_absolute_deviation,
    sigma_clip,
    sigma_clipped_stats,
)
from astropy.convolution import (
    Box1DKernel,
    Box2DKernel,
    Gaussian1DKernel,
    Gaussian2DKernel,
    Tophat2DKernel,
    convolve,
)
from astropy.utils.compat.optional_deps import HAS_BOTTLENECK

HERE = Path(__file__).resolve().parent


def text(value):
    """A float as `repr` writes it, `nan`, `inf` and `-inf` as Python prints them."""
    return repr(float(value))


def data_values(rng, size, special):
    """Normal data with a few far outliers, some values rounded to quarters so ties occur, and,
    with `special`, a few NaN and infinite values."""
    values = rng.normal(rng.uniform(-50, 50), rng.uniform(0.1, 20), size)
    for _ in range(rng.integers(0, 1 + size // 6)):
        values[rng.integers(size)] += rng.choice([-1, 1]) * rng.uniform(5, 60) * values.std()
    if rng.random() < 0.4:
        values = np.round(values * 4) / 4
    if special:
        for _ in range(rng.integers(1, 4)):
            values[rng.integers(size)] = rng.choice([np.nan, np.inf, -np.inf])
    return values


def shape_of(rng):
    """A random shape: a line of 1 to 60 values or an image of up to 7 by 9."""
    if rng.random() < 0.6:
        return (int(rng.integers(1, 61)),)
    return (int(rng.integers(2, 8)), int(rng.integers(2, 10)))


def optional(rng, chance, draw):
    """`draw()` with probability `chance`, None otherwise."""
    return draw() if rng.random() < chance else None


def clip_cases(rng):
    """The lines of `clip.txt`."""
    lines = []
    for _ in range(120):
        shape = shape_of(rng)
        data = data_values(rng, int(np.prod(shape)), rng.random() < 0.4).reshape(shape)
        sigma = float(rng.choice([1.5, 2.0, 2.5, 3.0, 3.5]))
        lower = optional(rng, 0.3, lambda: float(rng.choice([1.0, 2.0, 4.0])))
        upper = optional(rng, 0.3, lambda: float(rng.choice([1.0, 2.0, 4.0])))
        maxiters = int(rng.choice([5, 5, 1, 2, 10])) if rng.random() < 0.85 else None
        cenfunc = str(rng.choice(["median", "mean"]))
        stdfunc = str(rng.choice(["std", "mad_std"]))
        axis = None
        if rng.random() < 0.5:
            axis = int(rng.integers(-len(shape), len(shape)))
        ddof = int(rng.integers(0, 2))
        mask = rng.random(shape) < 0.1
        mask_value = None
        if rng.random() < 0.3:
            mask_value = float(data.flat[rng.integers(data.size)])
            if not np.isfinite(mask_value):
                mask_value = None
        settings = dict(
            sigma=sigma, sigma_lower=lower, sigma_upper=upper, maxiters=maxiters,
            cenfunc=cenfunc, stdfunc=stdfunc,
        )
        if axis is None:
            clipped = sigma_clip(data, axis=None, **settings).filled(np.nan)
        else:
            clipped = sigma_clip(data, axis=axis, masked=False, **settings)
        stats = sigma_clipped_stats(
            data, mask=mask, mask_value=mask_value, std_ddof=ddof, **settings,
        )
        header = [str(len(shape))] + [str(n) for n in shape] + [
            text(sigma), str(lower and text(lower)), str(upper and text(upper)),
            str(maxiters), cenfunc, stdfunc, str(axis), str(ddof),
            str(mask_value if mask_value is None else text(mask_value)),
        ]
        last = [text(v) for v in np.ma.filled(np.ma.array(stats, dtype=float), np.nan)]
        if len(shape) == 1:
            _, low, high = SigmaClip(**settings)(data, axis=axis, return_bounds=True)
            last += [text(low), text(high)]
        lines.append(" ".join(header))
        lines.append(" ".join(text(v) for v in data.ravel()))
        lines.append(" ".join(text(v) for v in clipped.ravel()))
        lines.append(" ".join(str(int(v)) for v in mask.ravel()))
        lines.append(" ".join(last))
    return lines


def robust_cases(rng):
    """The lines of `robust.txt`."""
    lines = []
    for case in range(80):
        shape = shape_of(rng)
        data = data_values(rng, int(np.prod(shape)), rng.random() < 0.3).reshape(shape)
        if case % 10 == 9:
            data = np.full(shape, 2.5)  # a median absolute deviation of 0
        ignore_nan = bool(rng.random() < 0.5)
        c_location = float(rng.choice([6.0, 6.0, 4.5]))
        c_scale = float(rng.choice([9.0, 9.0, 6.0]))
        # A NumPy float: AstroPy 8.0.2 calls `M.squeeze()`, which a Python float lacks.
        centre = optional(rng, 0.2, lambda: np.float64(np.nanmedian(data) + rng.normal(0, 1)))
        modify = bool(rng.random() < 0.3)
        values = [
            median_absolute_deviation(data, ignore_nan=ignore_nan),
            mad_std(data, ignore_nan=ignore_nan),
            biweight_location(data, c=c_location, M=centre, ignore_nan=ignore_nan),
            biweight_midvariance(
                data, c=c_scale, M=centre, modify_sample_size=modify, ignore_nan=ignore_nan,
            ),
            biweight_scale(
                data, c=c_scale, M=centre, modify_sample_size=modify, ignore_nan=ignore_nan,
            ),
        ]
        header = [str(len(shape))] + [str(n) for n in shape] + [
            str(int(ignore_nan)), text(c_location), text(c_scale),
            str(centre if centre is None else text(centre)), str(int(modify)),
        ]
        lines.append(" ".join(header))
        lines.append(" ".join(text(v) for v in data.ravel()))
        lines.append(" ".join(text(v) for v in values))
    return lines


def kernel_cases(rng):
    """The lines of `kernels.txt`."""
    lines = []
    for case in range(100):
        kind = ["gaussian1d", "gaussian2d", "box1d", "box2d", "tophat2d"][case // 20]
        a = float(rng.uniform(0.3, 4.0))
        b = None
        theta = None
        mode = str(rng.choice(["center", "linear_interp", "oversample"]))
        factor = int(rng.choice([10, 10, 3, 4, 7]))
        x_size = optional(rng, 0.4, lambda: int(rng.integers(1, 12)))
        y_size = None
        if kind == "gaussian1d":
            kernel = Gaussian1DKernel(a, x_size=x_size, mode=mode, factor=factor)
        elif kind == "gaussian2d":
            b = optional(rng, 0.6, lambda: float(rng.uniform(0.3, 4.0)))
            theta = float(rng.uniform(-np.pi, np.pi)) if rng.random() < 0.6 else 0.0
            y_size = optional(rng, 0.3, lambda: int(rng.integers(1, 12)))
            kernel = Gaussian2DKernel(
                a, b, theta, x_size=x_size, y_size=y_size, mode=mode, factor=factor,
            )
        elif kind == "box1d":
            mode = "linear_interp"
            kernel = Box1DKernel(a, x_size=x_size, factor=factor)
        elif kind == "box2d":
            mode = "linear_interp"
            y_size = optional(rng, 0.3, lambda: int(rng.integers(1, 12)))
            kernel = Box2DKernel(a, x_size=x_size, y_size=y_size, factor=factor)
        else:
            y_size = optional(rng, 0.3, lambda: int(rng.integers(1, 12)))
            kernel = Tophat2DKernel(a, x_size=x_size, y_size=y_size, mode=mode, factor=factor)
        header = [kind, text(a), str(b if b is None else text(b)),
                  str(theta if theta is None else text(theta)), str(x_size), str(y_size), mode,
                  str(factor)]
        weights = kernel.array
        lines.append(" ".join(header))
        lines.append(" ".join([str(n) for n in weights.shape] + [text(v) for v in weights.ravel()]))
    return lines


def convolve_cases(rng):
    """The lines of `convolve.txt`."""
    lines = []
    while len(lines) < 5 * 150:
        if rng.random() < 0.5:
            shape = (int(rng.integers(1, 25)),)
            kernel_shape = (int(rng.choice([1, 3, 5, 7])),)
        else:
            shape = (int(rng.integers(1, 9)), int(rng.integers(1, 9)))
            kernel_shape = (int(rng.choice([1, 3, 5])), int(rng.choice([1, 3, 5])))
        data = data_values(rng, int(np.prod(shape)), rng.random() < 0.6).reshape(shape)
        data[np.isinf(data)] = np.nan
        if rng.random() < 0.1:
            data[...] = np.nan  # nothing to interpolate from
        kernel = rng.uniform(0, 1, kernel_shape)
        if rng.random() < 0.2:
            kernel -= 0.3  # some negative weights
        boundary = [None, "fill", "wrap", "extend"][int(rng.integers(4))]
        fill_value = float(rng.choice([0.0, 0.0, 1.5, -2.0, np.nan]))
        nan_treatment = str(rng.choice(["interpolate", "fill"]))
        normalize = bool(rng.random() < 0.7)
        preserve = bool(rng.random() < 0.3)
        mask = rng.random(shape) < 0.15 if rng.random() < 0.3 else None
        try:
            result = convolve(
                data, kernel, boundary=boundary, fill_value=fill_value,
                nan_treatment=nan_treatment, normalize_kernel=normalize, mask=mask,
                preserve_nan=preserve,
            )
        except Exception:
            continue  # a kernel too large for no boundary, or a sum near 0: errors.rs checks
        header = [str(len(shape))] + [str(n) for n in shape + kernel_shape] + [
            str(boundary), text(fill_value), nan_treatment, str(int(normalize)),
            str(int(preserve)),
        ]
        lines.append(" ".join(header))
        lines.append(" ".join(text(v) for v in data.ravel()))
        lines.append(" ".join(text(v) for v in kernel.ravel()))
        lines.append("None" if mask is None else " ".join(str(int(v)) for v in mask.ravel()))
        lines.append(" ".join(text(v) for v in result.ravel()))
    return lines


def main():
    """Write both files."""
    assert astropy.__version__ in ("8.0.2", "8.0.3"), astropy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    assert not HAS_BOTTLENECK, "uninstall bottleneck: AstroPy would use it instead of NumPy"
    sample = np.random.default_rng(0).uniform(0, 1, 10000)
    assert all(sample**4 == [math.pow(x, 4.0) for x in sample]), "turn off NumPy's AVX-512"
    assert all(np.exp(-sample) == [math.exp(-x) for x in sample]), "turn off NumPy's AVX-512"
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(4291)
    (HERE / "clip.txt").write_text("\n".join(clip_cases(rng)) + "\n")
    (HERE / "robust.txt").write_text("\n".join(robust_cases(rng)) + "\n")
    (HERE / "kernels.txt").write_text("\n".join(kernel_cases(rng)) + "\n")
    (HERE / "convolve.txt").write_text("\n".join(convolve_cases(rng)) + "\n")


if __name__ == "__main__":
    main()
