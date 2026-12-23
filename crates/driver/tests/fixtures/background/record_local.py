"""Records Photutils 3.1.1's `LocalBackground` on random images for `local.byn`.

Run it with Photutils 3.1.1, AstroPy 8.0.3 and NumPy 2.5.5 installed and NumPy's AVX-512 code
turned off, as for `record.py`:

    NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python record_local.py

It writes `local.txt`, five lines a case:

1. `case k shape=HxW radii=INNER,OUTER estimator=name[,a,b] clip=CLIP`, the clipper written
   `default`, `none` or `S,L,U,M,cenfunc,stdfunc` as in `record.py`, and the estimator's own;
2. the image, row by row, `nan` and `inf` included;
3. the mask as `0` and `1`, `-` for none, or `bad` for one of another shape;
4. the positions, `x,y` each;
5. the background in the ring about each position, or `error: message`.

Every float is written with `repr`, so it reads back to the same bits.
"""

import pathlib
import warnings

import numpy as np
import photutils
from astropy.stats import SigmaClip
from photutils.background import (
    BiweightLocationBackground, BiweightScaleBackgroundRMS, LocalBackground,
    MADStdBackgroundRMS, MeanBackground, MedianBackground, MMMBackground,
    ModeEstimatorBackground, SExtractorBackground, StdBackgroundRMS,
)

HERE = pathlib.Path(__file__).resolve().parent
CASES = 150


def floats(values):
    """Space-separated reprs of `values`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def clipper(rng):
    """A random clipper keyword and its header field."""
    kind = rng.integers(0, 3)
    if kind == 0:
        return {}, "default"
    if kind == 1:
        return {"sigma_clip": None}, "none"
    s, lo, hi = float(rng.choice([2.5, 3.0])), float(rng.choice([0.0, 2.0])), \
        float(rng.choice([0.0, 4.0]))
    m = int(rng.choice([0, 1, 5, 10]))
    cen, std = str(rng.choice(["median", "mean"])), str(rng.choice(["std", "mad_std"]))
    clip = SigmaClip(sigma=s, sigma_lower=lo or None, sigma_upper=hi or None,
                     maxiters=m or None, cenfunc=cen, stdfunc=std)
    return {"sigma_clip": clip}, f"{s!r},{lo!r},{hi!r},{m},{cen},{std}"


def estimator(rng):
    """A random background or RMS estimator, with its header field."""
    clip, ctext = clipper(rng)
    kind = rng.integers(0, 9)
    if kind == 0:
        return MeanBackground(**clip), "mean", ctext
    if kind == 1:
        return MedianBackground(**clip), "median", ctext
    if kind == 2:
        a, b = float(rng.choice([3.0, 2.5])), float(rng.choice([2.0, 1.5]))
        return ModeEstimatorBackground(median_factor=a, mean_factor=b, **clip), \
            f"mode,{a!r},{b!r}", ctext
    if kind == 3:
        return MMMBackground(**clip), "mmm", ctext
    if kind == 4:
        return SExtractorBackground(**clip), "sextractor", ctext
    if kind == 5:
        c = float(rng.choice([6.0, 6.0, 9.0]))
        m = None if rng.random() < 0.6 else float(np.round(rng.normal(10.0, 1.0), 3))
        return BiweightLocationBackground(c=c, M=m, **clip), \
            f"biweight,{c!r},{'none' if m is None else repr(m)}", ctext
    if kind == 6:
        return StdBackgroundRMS(**clip), "std", ctext
    if kind == 7:
        return MADStdBackgroundRMS(**clip), "mad_std", ctext
    c = float(rng.choice([9.0, 9.0, 6.0]))
    m = None if rng.random() < 0.6 else float(np.round(rng.normal(1.0, 0.3), 3))
    return BiweightScaleBackgroundRMS(c=c, M=m, **clip), \
        f"biweight_scale,{c!r},{'none' if m is None else repr(m)}", ctext


def image(rng, rows, columns):
    """A sky with a gradient, noise, a few stars and some NaN and infinite pixels, rounded to
    thousandths, or now and then to whole numbers so that many values tie, to keep the file
    small."""
    y, x = np.mgrid[0:rows, 0:columns]
    data = 10.0 + 0.02 * x - 0.01 * y + rng.normal(0.0, 1.0, (rows, columns))
    for _ in range(rng.integers(0, 5)):
        cy, cx = rng.uniform(0, rows), rng.uniform(0, columns)
        data += rng.uniform(5, 80) * np.exp(-((x - cx) ** 2 + (y - cy) ** 2) / 4.0)
    if rng.random() < 0.4:
        for _ in range(rng.integers(1, 8)):
            data[rng.integers(0, rows), rng.integers(0, columns)] = rng.choice([np.nan, np.inf])
    if rng.random() < 0.1:
        return np.round(data)
    return np.round(data, 3)


def main():
    assert photutils.__version__ == "3.1.1", photutils.__version__
    rng = np.random.default_rng(4733)
    lines = []
    for case in range(CASES):
        rows, columns = int(rng.integers(15, 45)), int(rng.integers(15, 45))
        data = image(rng, rows, columns)
        inner = float(np.round(rng.uniform(1.0, 8.0), 2))
        outer = float(np.round(inner + rng.uniform(0.5, 10.0), 2))
        if case % 31 == 4:
            inner = -1.0
        elif case % 31 == 9:
            outer = inner
        est, etext, ctext = estimator(rng)
        mask = rng.random((rows, columns)) < 0.3 if rng.random() < 0.4 else None
        mask_text = "-" if mask is None else "".join("1" if v else "0" for v in mask.ravel())
        if case % 37 == 11:
            mask, mask_text = np.zeros((rows + 1, columns), bool), "bad"
        count = int(rng.integers(1, 7))
        xs = rng.uniform(-12.0, columns + 12.0, count)
        ys = rng.uniform(-12.0, rows + 12.0, count)
        if rng.random() < 0.3:
            xs, ys = np.round(xs * 2.0) / 2.0, np.round(ys * 2.0) / 2.0
        lines += [f"case {case} shape={rows}x{columns} radii={inner!r},{outer!r} "
                  f"estimator={etext} clip={ctext}", floats(data), mask_text,
                  " ".join(f"{float(x)!r},{float(y)!r}" for x, y in zip(xs, ys))]
        try:
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                ring = LocalBackground(inner, outer, bkg_estimator=est)
                lines.append(floats(np.atleast_1d(ring(data, xs, ys, mask=mask))))
        except ValueError as error:
            lines.append(f"error: {error}")
    (HERE / "local.txt").write_text("\n".join(lines) + "\n")
    print(f"{CASES} cases")


if __name__ == "__main__":
    main()
