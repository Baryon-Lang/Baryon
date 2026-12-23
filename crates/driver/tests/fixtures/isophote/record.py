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

It also writes `fit.txt`: 40 cases of `Ellipse.fit_image` on random images of one bright
galaxy (see `fit_galaxy`), a mask in one case of four, from a first ellipse near the galaxy's
own, with random settings: a first and least semimajor axis, a largest one, a step in pixels or
as a fraction, 5 or 10 to 20 or 50 iterations, clipping, the integrators in turn, a radius past
which isophotes are only measured (always with a largest axis, as Photutils never stops
otherwise) and each of centre, angle and ellipticity sometimes fixed. Per case: `fit rows
columns`; the image; the mask or `None`; the settings `x0 y0 sma eps pa sma0 minsma maxsma step
minit maxit sclip n_clip integrmode linear maxrit fix_center fix_pa fix_eps`, `None` where not
given; then the count of isophotes and one line each of the 34 quantities in `QUANTITIES`, or
`error` and the exception's class.

Every fifth fit, where SciPy's splines take its isophotes, also goes to `model.txt` as
`build_ellipse_model` of it with a random fill, high harmonics or not, and a random interval:
two lines, `model case fill high_harmonics sma_interval` and the model image in row order.

Each fit's image also goes to `EllipseGeometry.find_center` from five starts about the fit's
first centre (see `CENTRE_STARTS`), some near or past the edge, which Photutils refuses; five
lines per case in `centre.txt`, the centre found or `error` and the message.

Last, `names.txt` holds what `names.byn` prints: a sample by each integrator's name and
`IsophoteList.get_names`.

Every float is written with `repr`, so it reads back to the same bits.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import os
import warnings
from pathlib import Path

import numpy as np
import photutils
from photutils.isophote import (
    BILINEAR,
    MEAN,
    MEDIAN,
    NEAREST_NEIGHBOR,
    Ellipse,
    EllipseGeometry,
    EllipseSample,
    IsophoteList,
    build_ellipse_model,
    fit_first_and_second_harmonics,
    fit_upper_harmonic,
)

HERE = Path(__file__).parent
FIT_CASES = 40  # the `fit` cases recorded


def text(value):
    """A float as `repr` writes it, or `None`; NumPy's masked constant reads as NaN."""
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


def fit_galaxy(rng):
    """A random image, 40 to 60 pixels a side, of one bright elliptical galaxy, Gaussian or
    exponential, near the middle of a noisy sky, rounded to 0.01; with its centre, axis ratio
    and angle."""
    rows = int(rng.integers(40, 61))
    columns = int(rng.integers(40, 61))
    y, x = np.mgrid[0:rows, 0:columns].astype(float)
    data = rng.normal(rng.uniform(0, 5), rng.uniform(0.2, 3), (rows, columns))
    x0 = rng.uniform(0.45, 0.55) * columns
    y0 = rng.uniform(0.45, 0.55) * rows
    q = rng.uniform(0.4, 0.95)
    theta = rng.uniform(0.1, 3.0)
    u = (x - x0) * np.cos(theta) + (y - y0) * np.sin(theta)
    v = -(x - x0) * np.sin(theta) + (y - y0) * np.cos(theta)
    r = np.sqrt(u * u + (v / q) ** 2)
    scale = rng.uniform(3, 9)
    if rng.random() < 0.5:
        data = data + rng.uniform(500, 3000) * np.exp(-0.5 * (r / scale) ** 2)
    else:
        data = data + rng.uniform(500, 3000) * np.exp(-r / scale)
    return np.round(data, 2), (float(x0), float(y0)), float(q), float(theta)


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


QUANTITIES = (
    "sma intens int_err eps ellip_err pa pa_err x0 x0_err y0 y0_err rms pix_stddev grad "
    "gradient_err gradient_rel_err sarea n_data n_flag n_iter valid stop_code tflux_e tflux_c "
    "npix_e npix_c a3 b3 a4 b4 a3_err b3_err a4_err b4_err"
).split()


def optional(rng, low, high, chance):
    """A float from `low` to `high` rounded to 0.01, or None with chance `1 - chance`."""
    return round(float(rng.uniform(low, high)), 2) if rng.random() < chance else None


def model_lines(rng, case, shape, isolist):
    """One `model` case's two lines for the fit of case `case`, or none where SciPy's splines
    refuse the isophotes."""
    fill = round(float(rng.uniform(-5, 5)), 2)
    high = bool(rng.random() < 0.5)
    interval = round(float(rng.uniform(0.05, 0.5)), 3)
    try:
        model = build_ellipse_model(shape, isolist, fill=fill, high_harmonics=high,
                                    sma_interval=interval)
    except ValueError:
        return []
    return [f"model {case} {fill!r} {int(high)} {interval!r}", floats(model)]


CENTRE_STARTS = ((0, 0, 0.1), (3, -2, 0.1), (-4, 4, 2.0), (-20, 0, 0.1), (None, 0, 0.1))


def centre_lines(data, x0, y0):
    """`find_center` of `data` from five starts about (`x0`, `y0`): the centre found, or the
    error's message. A start's x of None is one past the image's right edge."""
    lines = []
    for dx, dy, threshold in CENTRE_STARTS:
        x = data.shape[1] + x0 if dx is None else x0 + dx
        geometry = EllipseGeometry(x, y0 + dy, 5.0, 0.2, 0.0)
        try:
            geometry.find_center(data, threshold=threshold, verbose=False)
            lines.append(f"{geometry.x0!r} {geometry.y0!r}")
        except np.ma.MaskError as error:
            lines.append(f"error {error}")
    return lines


def fit_case(rng, mode, case, models, centres):
    """One `fit` case: its image, mask, ellipse and settings, then each isophote's quantities
    or the error raised; every fifth successful fit also adds its model to `models`, and every
    case its centres to `centres`."""
    data, centre, q, theta = fit_galaxy(rng)
    rows, columns = data.shape
    mask = None
    image = data
    if rng.random() < 0.25:
        mask = rng.random(data.shape) < 0.03
        image = np.ma.masked_array(data, mask=mask)
    x0 = round(centre[0] + float(rng.uniform(-1.5, 1.5)), 2)
    y0 = round(centre[1] + float(rng.uniform(-1.5, 1.5)), 2)
    sma = round(float(rng.uniform(3, 8)), 2)
    eps = round(min(max(1 - q + float(rng.uniform(-0.1, 0.1)), 0.02), 0.8), 3)
    pa = round(theta + float(rng.uniform(-0.3, 0.3)), 3)
    linear = [None, True, False][int(rng.integers(0, 3))]
    if linear:
        step = round(float(rng.uniform(0.5, 2)), 2)
    else:
        step = round(float(rng.uniform(0.05, 0.25)), 3)
    sma0 = optional(rng, 3, 10, 0.4)
    minsma = 0.0 if rng.random() < 0.7 else round(float(rng.uniform(0.5, 3)), 2)
    maxsma = optional(rng, 8, 30, 0.4)
    maxrit = optional(rng, 6, 20, 0.2)
    if maxrit is not None and maxsma is None:
        maxsma = round(maxrit + 8.0, 2)  # Photutils never stops measuring past maxrit else
    minit = int(rng.choice([5, 10]))
    maxit = int(rng.choice([20, 50]))
    sclip = round(float(rng.uniform(2, 3.5)), 2)
    n_clip = int(rng.integers(0, 3))
    fixes = [bool(rng.random() < 0.15) for _ in range(3)]
    settings = [x0, y0, sma, eps, pa, sma0, minsma, maxsma, step, minit, maxit, sclip, n_clip,
                mode, linear, maxrit, *fixes]
    centres += centre_lines(data, x0, y0)
    geometry = EllipseGeometry(x0, y0, sma, eps, pa)
    try:
        isolist = Ellipse(image, geometry).fit_image(
            sma0=sma0, minsma=minsma, maxsma=maxsma, step=step, minit=minit, maxit=maxit,
            sclip=sclip, n_clip=n_clip, integrmode=mode, linear=linear, maxrit=maxrit,
            fix_center=fixes[0], fix_pa=fixes[1], fix_eps=fixes[2])
        found = [" ".join(text(getattr(iso, q)) for q in QUANTITIES) for iso in isolist]
        result = [str(len(found)), *found]
        if case % 5 == 0 and len(found) > 0:
            models += model_lines(rng, case, data.shape, isolist)
    except Exception as error:  # the error is the recorded result
        result = [f"error {type(error).__name__}"]
    mask_text = "None" if mask is None else " ".join("1" if m else "0" for m in mask.ravel())
    return [f"fit {rows} {columns}", floats(data), mask_text,
            " ".join(str(v) for v in settings), *result]


def name_lines():
    """What `names.byn` prints: a sample by each integrator's name, then the names of an
    `IsophoteList`'s properties."""
    i, j = np.mgrid[:40, :40]
    image = ((7 * i + 3 * j) % 11).astype(float)
    lines = []
    for mode in [NEAREST_NEIGHBOR, BILINEAR, MEAN, MEDIAN]:
        sample = EllipseSample(image, 14.0, astep=0.3, eps=0.25, integrmode=mode)
        sample.update(np.array([False] * 4))
        lines.append(f"{mode} {sample.total_points} {float(sample.mean)!r}")
    return [*lines, " ".join(IsophoteList([]).get_names())]


def main():
    """Writes `sample.txt`, `fit.txt`, `model.txt`, `centre.txt` and `names.txt`."""
    assert os.environ.get("NPY_DISABLE_CPU_FEATURES"), "turn off AVX-512 (see the docstring)"
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261223)
    modes = ["bilinear", "nearest_neighbor", "mean", "median"]
    lines = []
    for k in range(60):
        lines += sample_case(rng, modes[k % 4])
    (HERE / "sample.txt").write_text("\n".join(lines) + "\n")
    rng = np.random.default_rng(20261224)
    lines = []
    models = []
    centres = []
    for k in range(FIT_CASES):
        lines += fit_case(rng, modes[k % 4], k, models, centres)
    (HERE / "fit.txt").write_text("\n".join(lines) + "\n")
    (HERE / "model.txt").write_text("\n".join(models) + "\n")
    (HERE / "centre.txt").write_text("\n".join(centres) + "\n")
    (HERE / "names.txt").write_text("\n".join(name_lines()) + "\n")


if __name__ == "__main__":
    main()
