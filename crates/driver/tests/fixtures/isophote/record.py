"""Record Photutils 3.1.1's elliptical isophote sampling for the tests of `photutils.isophote`
(roadmap 4.7.13).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with Photutils 3.1.1, SciPy 1.18.1 and NumPy 2.5.5 installed. The variable turns off
NumPy's AVX-512 code, whose `exp`, `sin` and `cos` can round the last bit differently from the
C library's, so the values are the same on any processor; the script checks that it is off. It
writes `sample.txt` beside itself: 60 cases of `EllipseSample` on random images, 16 to 48
pixels a side, of one or two elliptical galaxies, Gaussian or exponential, on a noisy sky,
rounded to 0.001, a mask in one case of four. Each ellipse has a semimajor axis from 0.5 to 25
pixels, an ellipticity from 0 to 0.8, a position angle from -1 to 4 radians, a step from 0.05
to 0.5 (in pixels or as a fraction), a centre near the image's or anywhere, sometimes off the
image, one of the four integrators in turn, and 0 to 3 passes of clipping at 1.5 to 4
standard deviations.

Per case seven lines: `sample rows columns`; the image in row order; the mask, `0` or `1` per
pixel, or `None`; the settings `sma x0 y0 astep eps pa sclip n_clip linear_growth integrmode`;
after `update()`, `total_points actual_points mean gradient gradient_err gradient_rel_err
sector_area`, a missing value `None`; the samples, angles then radii then intensities; and the
three harmonic fits of the samples, separated by `|`: the first and second harmonics, then the
third and the fourth, each its coefficients then `leastsq`'s `cov_x` in row order, `None` for a
missing `cov_x`, or `error` when the fit raises.

Every float is written with `repr`, so it reads back to the same bits.
"""

import os
import warnings
from pathlib import Path

import numpy as np
import photutils
from photutils.isophote import (
    EllipseSample,
    fit_first_and_second_harmonics,
    fit_upper_harmonic,
)

HERE = Path(__file__).parent


def text(value):
    """A float as `repr` writes it, or `None`."""
    return "None" if value is None else repr(float(value))


def floats(values):
    """The floats of `values`, in C order."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def galaxy(rng):
    """A random image of one or two galaxies on a noisy sky, and its size."""
    rows = int(rng.integers(16, 49))
    columns = int(rng.integers(16, 49))
    y, x = np.mgrid[0:rows, 0:columns].astype(float)
    data = rng.normal(rng.uniform(0, 5), rng.uniform(0.01, 2), (rows, columns))
    for _ in range(int(rng.integers(1, 3))):
        x0 = rng.uniform(0.3, 0.7) * columns
        y0 = rng.uniform(0.3, 0.7) * rows
        q = rng.uniform(0.3, 1.0)
        theta = rng.uniform(0, np.pi)
        u = (x - x0) * np.cos(theta) + (y - y0) * np.sin(theta)
        v = -(x - x0) * np.sin(theta) + (y - y0) * np.cos(theta)
        r = np.sqrt(u * u + (v / q) ** 2)
        scale = rng.uniform(2, 12)
        if rng.random() < 0.5:
            data = data + rng.uniform(50, 2000) * np.exp(-0.5 * (r / scale) ** 2)
        else:
            data = data + rng.uniform(50, 2000) * np.exp(-r / scale)
    return np.round(data, 3)


def harmonics(values):
    """The three harmonic fits' fields."""
    out = []
    for order in (0, 3, 4):
        try:
            if order == 0:
                coeffs, cov = fit_first_and_second_harmonics(values[0], values[2])
            else:
                coeffs, cov = fit_upper_harmonic(values[0], values[2], order)
        except Exception:
            out.append("error")
            continue
        cov_text = "None" if cov is None else floats(cov)
        out.append(floats(coeffs) + " " + cov_text)
    return " | ".join(out)


def sample_case(rng, mode):
    """One `sample` case's seven lines."""
    data = galaxy(rng)
    rows, columns = data.shape
    mask = None
    image = data
    if rng.random() < 0.25:
        mask = rng.random(data.shape) < 0.05
        image = np.ma.masked_array(data, mask=mask)
    sma = round(float(rng.uniform(0.5, 25)), 2)
    if rng.random() < 0.7:
        x0 = round(columns / 2 + float(rng.uniform(-3, 3)), 2)
        y0 = round(rows / 2 + float(rng.uniform(-3, 3)), 2)
    else:
        x0 = round(float(rng.uniform(-5, columns + 5)), 2)
        y0 = round(float(rng.uniform(-5, rows + 5)), 2)
    astep = round(float(rng.uniform(0.05, 0.5)), 3)
    eps = round(float(rng.choice([0.0, rng.uniform(0, 0.8)])), 3)
    pa = round(float(rng.uniform(-1, 4)), 3)
    sclip = round(float(rng.uniform(1.5, 4)), 2)
    n_clip = int(rng.integers(0, 4))
    linear = bool(rng.random() < 0.3)
    sample = EllipseSample(image, sma, x0=x0, y0=y0, astep=astep, eps=eps,
                           position_angle=pa, sclip=sclip, n_clip=n_clip,
                           linear_growth=linear, integrmode=mode)
    sample.update()
    mask_text = "None" if mask is None else " ".join("1" if m else "0" for m in mask.ravel())
    values = sample.values
    found = " ".join([str(sample.total_points), str(sample.actual_points), text(sample.mean),
                      text(sample.gradient), text(sample.gradient_err),
                      text(sample.gradient_rel_err), text(sample.sector_area)])
    return [f"sample {rows} {columns}", floats(data), mask_text,
            f"{sma!r} {x0!r} {y0!r} {astep!r} {eps!r} {pa!r} {sclip!r} {n_clip} {int(linear)} "
            f"{mode}", found, floats(values), harmonics(values)]


def main():
    """Writes `sample.txt`."""
    assert os.environ.get("NPY_DISABLE_CPU_FEATURES"), "turn off AVX-512 (see the docstring)"
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261223)
    modes = ["bilinear", "nearest_neighbor", "mean", "median"]
    lines = []
    for k in range(60):
        lines += sample_case(rng, modes[k % 4])
    (HERE / "sample.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
