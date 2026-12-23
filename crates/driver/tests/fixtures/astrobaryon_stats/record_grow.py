"""Record AstroPy 8.0.3's sigma clipping with `grow` for `grow.byn` (roadmap 4.7.27).

Run it with AstroPy 8.0.3 and NumPy 2.5.5, without `bottleneck`, and with NumPy on correctly
rounded functions, as `../rounded/README.md` says.

It writes `grow.txt`, five lines a case, for 120 cases on random lines and images with outliers,
ties, NaN and infinite values:

1. `rows columns ndim axis sigma sigma_lower sigma_upper maxiters cenfunc stdfunc grow ddof
   mask_value`, `None` where not given; `rows` is 1 for a line;
2. the data in C order;
3. the clipped data, NaN where clipped, `sigma_clip(..., axis=axis, masked=False)`;
4. the mask given to `sigma_clipped_stats`, `0` or `1` per element;
5. `sigma_clipped_stats` with no axis, the mask, `mask_value` and `std_ddof=ddof`, then the
   bounds `SigmaClip(...)(data, axis, return_bounds=True)` gives, for a line only.

Every float is written with `repr`, so it reads back to the same bits.
"""

import warnings
from pathlib import Path

import astropy
import numpy as np
from astropy.stats import SigmaClip, sigma_clip, sigma_clipped_stats

HERE = Path(__file__).resolve().parent
CASES = 120


def text(values):
    """The floats of `values` in C order, as `repr` writes them."""
    return " ".join(repr(float(value)) for value in np.ravel(values))


def main():
    assert astropy.__version__ == "8.0.3", astropy.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(4727)
    lines = []
    for case in range(CASES):
        ndim = int(rng.integers(1, 3))
        shape = (1, int(rng.integers(1, 80)))
        if ndim == 2:
            shape = (int(rng.integers(1, 14)), int(rng.integers(1, 14)))
        data = rng.normal(10.0, 2.0, shape)
        data[rng.random(shape) < 0.08] += rng.choice([-1.0, 1.0]) * 40.0
        if rng.random() < 0.3:
            data = np.round(data * 4.0) / 4.0
        if rng.random() < 0.4:
            data[rng.random(shape) < 0.1] = rng.choice([np.nan, np.inf, -np.inf])
        if case % 40 == 7:
            data[:] = np.nan
        settings = {
            "sigma": float(rng.choice([1.5, 2.0, 2.5, 3.0])),
            "sigma_lower": [None, 2.2][rng.integers(0, 2)],
            "sigma_upper": [None, 1.8][rng.integers(0, 2)],
            "maxiters": [None, 1, 2, 5, 10, -1][rng.integers(0, 6)],
            "cenfunc": str(rng.choice(["median", "mean"])),
            "stdfunc": str(rng.choice(["std", "mad_std"])),
            "grow": float(rng.choice([0.5, 1.0, 1.5, 2.0, 2.3, 3.0, 100.0], p=[0.1] + [0.17] * 5
                                     + [0.05])),
        }
        axis = [None, 0, 1, -1][rng.integers(0, 4 if ndim == 2 else 2)]
        ddof = int(rng.integers(0, 3))
        mask_value = [None, float(data.flat[0])][rng.integers(0, 2)]
        if mask_value is not None and not np.isfinite(mask_value):
            mask_value = None
        given = data if ndim == 2 else data[0]
        clipped = sigma_clip(given, axis=axis, masked=False, **settings)
        mask = rng.random(given.shape) < 0.1
        stats = sigma_clipped_stats(given, mask=mask, mask_value=mask_value, std_ddof=ddof,
                                    **settings)
        stats = [np.nan if value is np.ma.masked else value for value in stats]
        bounds = []
        if ndim == 1:
            _, low, high = SigmaClip(**settings)(given, axis=axis, return_bounds=True)
            bounds = [np.ravel(low)[0], np.ravel(high)[0]]
        fields = [shape[0], shape[1], ndim, axis, *settings.values(), ddof, mask_value]
        lines += [" ".join(str(field) for field in fields), text(data), text(clipped),
                  " ".join("1" if m else "0" for m in np.ravel(mask)), text([*stats, *bounds])]
    (HERE / "grow.txt").write_text("\n".join(lines) + "\n")
    print(f"{CASES} cases")


if __name__ == "__main__":
    main()
