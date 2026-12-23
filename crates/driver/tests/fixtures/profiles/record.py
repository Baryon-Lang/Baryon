"""Records Photutils 3.1.1's `RadialProfile`, `CurveOfGrowth`, `EllipticalCurveOfGrowth` and
`EnsquaredCurveOfGrowth` results for `profiles.byn` to check Baryon's against, into
`profiles.txt`.

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

One case per line, its kind first, then its inputs, `=>` and the results, every float written
with `repr` so it reads back to the same bits and every image in row order after its shape:

- common inputs: `rows columns data error|None mask|None x y method subpixels n sizes norm`,
  `norm` being `max`, `sum` or `none` (no call of `normalize`)
- `radial <inputs> => normalization radius area profile profile_error count data_radius
  data_profile`
- `circle|square <inputs> m at k ee => normalization area profile profile_error ee_at size_at`
  and `ellipse` the same with `axis_ratio theta` after the sizes; `ee_at` and `size_at` are
  `error` when Photutils raises for fewer than two finite values
- `fit <inputs> => none`, or `amplitude stddev fwhm profile` of the Gaussian fit then
  `amplitude gamma alpha fwhm profile` of the Moffat fit

`profile_error` is the word `empty` without an error image.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import warnings
from pathlib import Path

import numpy as np
from photutils.profiles import (CurveOfGrowth, EllipticalCurveOfGrowth,
                                EnsquaredCurveOfGrowth, RadialProfile)

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def ints(values):
    """The whole numbers of `values`, in C order."""
    return " ".join(str(int(v)) for v in np.ravel(values))


def errors_text(values):
    """A profile error's line part."""
    return "empty" if len(values) == 0 else floats(values)


def inputs(rng, first_zero):
    """Random inputs, their line part and the keyword arguments."""
    rows, columns = int(rng.integers(8, 20)), int(rng.integers(8, 20))
    y, x = np.mgrid[0:rows, 0:columns]
    xc, yc = rng.uniform(-2, columns + 1), rng.uniform(-2, rows + 1)
    data = 80.0 * np.exp(-((x - xc) ** 2 + (y - yc) ** 2) / rng.uniform(2, 20))
    data += rng.normal(0.0, 1.0, data.shape)
    for _ in range(int(rng.integers(0, 3))):
        data[rng.integers(rows), rng.integers(columns)] = rng.choice([np.nan, np.inf])
    error = rng.uniform(0.5, 2.0, data.shape) if rng.random() < 0.6 else None
    if error is not None and rng.random() < 0.3:
        error[rng.integers(rows), rng.integers(columns)] = np.nan
    mask = rng.random(data.shape) < 0.1 if rng.random() < 0.4 else None
    method = str(rng.choice(["exact", "center", "subpixel"]))
    subpixels = int(rng.integers(1, 6))
    count = int(rng.integers(2, 9))
    sizes = np.cumsum(rng.uniform(0.3, 2.5, count))
    if first_zero and rng.random() < 0.5:
        sizes[0] = 0.0
    norm = str(rng.choice(["max", "sum", "none"]))
    text = (f"{rows} {columns} {floats(data)} "
            f"{'None' if error is None else floats(error)} "
            f"{'None' if mask is None else ints(mask)} {float(xc)!r} {float(yc)!r} "
            f"{method} {subpixels} "
            f"{count} {floats(sizes)} {norm}")
    keywords = {"error": error, "mask": mask, "method": method, "subpixels": subpixels}
    return text, data, (xc, yc), sizes, norm, keywords


def normalized(profile, norm):
    """Calls `normalize` as `norm` says."""
    if norm != "none":
        profile.normalize(method=norm)


def radial_case(rng):
    """One `RadialProfile` line."""
    text, data, xycen, sizes, norm, keywords = inputs(rng, True)
    rp = RadialProfile(data, xycen, sizes, **keywords)
    normalized(rp, norm)
    return (f"radial {text} => {float(rp.normalization_value)!r} {floats(rp.radius)} "
            f"{floats(rp.area)} {floats(rp.profile)} {errors_text(rp.profile_error)} "
            f"{len(rp.data_radius)} {floats(rp.data_radius)} {floats(rp.data_profile)}")


def growth_case(rng):
    """One curve-of-growth line."""
    kind = str(rng.choice(["circle", "ellipse", "square"]))
    text, data, xycen, sizes, norm, keywords = inputs(rng, False)
    if kind == "circle":
        cog = CurveOfGrowth(data, xycen, sizes, **keywords)
    elif kind == "square":
        cog = EnsquaredCurveOfGrowth(data, xycen, sizes, **keywords)
    else:
        ratio, theta = rng.uniform(0.2, 1.0), rng.uniform(-3, 3)
        text = text.replace(f" {norm}", f" {float(ratio)!r} {float(theta)!r} {norm}")
        cog = EllipticalCurveOfGrowth(data, xycen, sizes, ratio, theta=theta, **keywords)
    normalized(cog, norm)
    at = rng.uniform(-0.5, sizes[-1] + 1.0, int(rng.integers(1, 5)))
    finite = cog.profile[np.isfinite(cog.profile)]
    span = (finite.min(), finite.max()) if len(finite) else (0.0, 1.0)
    ee = rng.uniform(span[0] - 0.1 * abs(span[0]), span[1] * 1.05, int(rng.integers(1, 5)))
    if len(finite) and rng.random() < 0.3:
        ee[0] = finite[int(rng.integers(len(finite)))]
    try:
        found = f"{floats(cog._calc_ee(at))} {floats(cog._calc_size(ee))}"
    except ValueError:
        found = "error error"
    return (f"{kind} {text} {len(at)} {floats(at)} {len(ee)} {floats(ee)} => "
            f"{float(cog.normalization_value)!r} {floats(cog.area)} {floats(cog.profile)} "
            f"{errors_text(cog.profile_error)} {found}")


def fit_case(rng, blank):
    """One line of `RadialProfile`'s fits, to a star near the middle of the image, or to an
    image with no finite pixel when `blank`."""
    side = int(rng.integers(21, 32))
    y, x = np.mgrid[0:side, 0:side]
    xc, yc = side / 2 + rng.uniform(-1, 1, 2)
    squared, width = (x - xc) ** 2 + (y - yc) ** 2, rng.uniform(1.5, 4.0)
    if rng.random() < 0.5:
        data = 100.0 * np.exp(-squared / (2 * width**2))
    else:
        data = 100.0 * (1 + squared / width**2) ** -rng.uniform(1.5, 5.0)
    data = np.round(data + rng.normal(0.0, rng.choice([0.01, 0.3, 2.0]), data.shape), 2)
    mask = None
    if rng.random() < 0.3:
        mask = squared < 1.0
    if blank:
        data[:] = np.nan
    sizes = np.cumsum(np.full(int(rng.integers(6, 12)), rng.uniform(0.7, 1.1)))
    if rng.random() < 0.6:
        sizes = np.concatenate([[0.0], sizes])
    norm = str(rng.choice(["max", "sum", "none"]))
    rp = RadialProfile(data, (xc, yc), sizes, mask=mask)
    normalized(rp, norm)
    text = (f"fit {side} {side} {floats(data)} None {'None' if mask is None else ints(mask)} "
            f"{float(xc)!r} {float(yc)!r} exact 5 {len(sizes)} {floats(sizes)} {norm} => ")
    if rp.gaussian_fit is None:
        return text + "none"
    gaussian, moffat = rp.gaussian_fit, rp.moffat_fit
    return (f"{text}{floats([gaussian.amplitude.value, gaussian.stddev.value])} "
            f"{float(rp.gaussian_fwhm)!r} {floats(rp.gaussian_profile)} "
            f"{floats([moffat.amplitude.value, moffat.gamma.value, moffat.alpha.value])} "
            f"{float(rp.moffat_fwhm)!r} {floats(rp.moffat_profile)}")


def main():
    """Writes `profiles.txt`."""
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(4714)
    lines = [radial_case(rng) for _ in range(50)]
    lines += [growth_case(rng) for _ in range(90)]
    lines += [fit_case(rng, k == 0) for k in range(40)]
    (HERE / "profiles.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
