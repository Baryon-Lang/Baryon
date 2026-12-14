"""Record AstroPy 8.0.2's sigma clipping and robust statistics for `astrobaryon.stats`'s tests
(roadmap 4.2.9.1).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with AstroPy 8.0.2 and NumPy 2.5.5 installed, and without the optional `bottleneck`
package, whose medians and sums `astropy.stats` would use instead of NumPy's. The variable
turns off NumPy's AVX-512 code, whose `power` can round the last bit differently from the C
library's `pow`, so the biweight midvariance is what NumPy gives on any other processor; the
script checks that it is off. It writes, beside itself:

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


def main():
    """Write both files."""
    assert astropy.__version__ == "8.0.2", astropy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    assert not HAS_BOTTLENECK, "uninstall bottleneck: AstroPy would use it instead of NumPy"
    sample = np.random.default_rng(0).uniform(0, 1, 10000)
    assert all(sample**4 == [math.pow(x, 4.0) for x in sample]), "turn off NumPy's AVX-512"
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(4291)
    (HERE / "clip.txt").write_text("\n".join(clip_cases(rng)) + "\n")
    (HERE / "robust.txt").write_text("\n".join(robust_cases(rng)) + "\n")


if __name__ == "__main__":
    main()
