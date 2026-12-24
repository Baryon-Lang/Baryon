"""Records Photutils 3.1.1's `Background2D` on random images for `background.byn`.

Run it with Photutils 3.1.1, AstroPy 8.0.2, SciPy 1.18.1 and NumPy 2.5.5 installed and NumPy's
AVX-512 code turned off, so its `exp` and `pow` are glibc's:

    NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python record.py

It writes `background.txt`, ten lines a case:

1. `case k shape=HxW box=RxC square=0|1 fill=F exclude=E filter=RxC threshold=T|none
   clip=default|none|S,L,U,M,cenfunc,stdfunc bkg=name[,a,b] rms=name[,c,m]`, where a biweight
   `m` of `none` means the median and a clipper's `M` of 0 means no limit on passes, and,
   for a case Photutils accepts, `ties=2` when a filled box's 10th and 11th nearest known boxes
   lie at the same distance, `ties=1` when only boxes among its 10 nearest do, and `ties=0` when
   none do;
2. the image, row by row, `nan` and `inf` included;
3. the mask as `0` and `1`, or `-`;
4. the coverage mask, or `-`;
5. the background mesh; 6. the RMS mesh; 7. the counts of each box;
8. the background and RMS medians;
9. and 10. the background and RMS maps at 25 pixels, as `row,column,value`.

Every float is written with `repr`, so it reads back to the same bits. A case Photutils
refuses writes its error message on line 5 as `error: message`, with NumPy 2's `np.int64(7)`
written `7`, and `-` on lines 6 to 10. The number of pixels in the message of a mesh without a good box is that of
Photutils 3.2.0, which works it out without a rounding error (roadmap 4.7.64).

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import pathlib
import re
import warnings

import numpy as np
import photutils
from astropy.stats import SigmaClip
from photutils.background import (
    Background2D, BiweightLocationBackground, BiweightScaleBackgroundRMS, MADStdBackgroundRMS,
    MeanBackground, MedianBackground, MMMBackground, ModeEstimatorBackground,
    SExtractorBackground, StdBackgroundRMS,
)

HERE = pathlib.Path(__file__).resolve().parent
CASES = 120


def floats(values):
    """Space-separated reprs of `values`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def estimators(rng):
    """A random background and RMS estimator, with their header fields."""
    kind = rng.integers(0, 6)
    if kind == 0:
        bkg, text = MeanBackground(sigma_clip=None), "mean"
    elif kind == 1:
        bkg, text = MedianBackground(sigma_clip=None), "median"
    elif kind == 2:
        a, b = float(rng.choice([3.0, 2.5])), float(rng.choice([2.0, 1.5]))
        bkg, text = ModeEstimatorBackground(median_factor=a, mean_factor=b, sigma_clip=None), \
            f"mode,{a!r},{b!r}"
    elif kind == 3:
        bkg, text = MMMBackground(sigma_clip=None), "mmm"
    elif kind == 4:
        bkg, text = SExtractorBackground(sigma_clip=None), "sextractor"
    else:
        c = float(rng.choice([6.0, 9.0]))
        m = None if rng.random() < 0.7 else float(np.round(rng.normal(10.0, 1.0), 3))
        bkg = BiweightLocationBackground(c=c, M=m, sigma_clip=None)
        text = f"biweight,{c!r},{'none' if m is None else repr(m)}"
    kind = rng.integers(0, 3)
    if kind == 0:
        rms, rtext = StdBackgroundRMS(sigma_clip=None), "std"
    elif kind == 1:
        rms, rtext = MADStdBackgroundRMS(sigma_clip=None), "mad_std"
    else:
        c = float(rng.choice([9.0, 6.0]))
        m = None if rng.random() < 0.7 else float(np.round(rng.normal(10.0, 1.0), 3))
        rms = BiweightScaleBackgroundRMS(c=c, M=m, sigma_clip=None)
        rtext = f"biweight,{c!r},{'none' if m is None else repr(m)}"
    return bkg, text, rms, rtext


def tied(counts, threshold):
    """How ties among the known boxes nearest a box `Background2D` fills change the fill: 2
    when two known boxes lie at exactly the distance of a filled box's 10th nearest, so which
    10 it takes depends on how ties are broken; 1 when only boxes among its 10 nearest tie, so
    only the order its weights are summed in does; 0 when no distance ties."""
    known = np.argwhere((counts >= threshold) & (counts > 0))
    worst = 0
    for row, column in np.argwhere((counts < threshold) | (counts == 0)):
        squares = np.sort(((known - (row, column)) ** 2).sum(axis=1))
        if len(squares) > 10 and squares[9] == squares[10]:
            return 2
        nearest = squares[:10]
        if len(np.unique(nearest)) < len(nearest):
            worst = 1
    return worst


def image(rng, rows, columns):
    """A sky with a gradient, noise, a few stars and a few NaN or infinite pixels."""
    y, x = np.mgrid[0:rows, 0:columns]
    data = 10.0 + 0.02 * x - 0.01 * y + rng.normal(0.0, 1.0, (rows, columns))
    for _ in range(rng.integers(0, 6)):
        cy, cx = rng.uniform(0, rows), rng.uniform(0, columns)
        data += rng.uniform(5, 60) * np.exp(-((x - cx) ** 2 + (y - cy) ** 2) / 4.0)
    if rng.random() < 0.3:
        for _ in range(rng.integers(1, 5)):
            data[rng.integers(0, rows), rng.integers(0, columns)] = rng.choice([np.nan, np.inf])
    if rng.random() < 0.1:
        data[: rows // 2, :] = np.nan
    return data


def main():
    assert photutils.__version__ == "3.1.1", photutils.__version__
    rng = np.random.default_rng(4731)
    lines = []
    for case in range(CASES):
        rows, columns = int(rng.integers(12, 48)), int(rng.integers(12, 48))
        data = image(rng, rows, columns)
        box = (int(rng.integers(3, 16)), int(rng.integers(3, 16)))
        square = rng.random() < 0.3
        if square:
            box = (box[0], box[0])
        if case % 17 == 5:
            box = (rows + 5, columns + 3)
        mask = rng.random((rows, columns)) < 0.1 if rng.random() < 0.3 else None
        coverage = None
        if rng.random() < 0.2:
            coverage = np.zeros((rows, columns), bool)
            coverage[:, : int(rng.integers(1, columns // 2))] = True
        fill = float(rng.choice([0.0, -1.5]))
        exclude = float(rng.choice([10.0, 10.0, 25.0, 50.0, 100.0, 0.0] if case % 9 else [0.0]))
        filter_size = (int(rng.choice([1, 3, 5])), int(rng.choice([1, 3])))
        threshold = None if rng.random() < 0.7 else float(np.round(rng.uniform(8.0, 12.0), 2))
        clip_kind = rng.integers(0, 3)
        if clip_kind == 0:
            clip, ctext = None, "default"
        elif clip_kind == 1:
            clip, ctext = "none", "none"
        else:
            s, lo, hi = float(rng.choice([2.5, 3.0])), float(rng.choice([0.0, 2.0])), \
                float(rng.choice([0.0, 4.0]))
            m = int(rng.choice([0, 1, 5, 10]))
            cen, std = str(rng.choice(["median", "mean"])), str(rng.choice(["std", "mad_std"]))
            clip = SigmaClip(sigma=s, sigma_lower=lo or None, sigma_upper=hi or None,
                             maxiters=m or None, cenfunc=cen, stdfunc=std)
            ctext = f"{s!r},{lo!r},{hi!r},{m},{cen},{std}"
        bkg_est, btext, rms_est, rtext = estimators(rng)
        if case % 23 == 7:
            filter_size = (2, 3)
        kwargs = {
            "mask": mask, "coverage_mask": coverage, "fill_value": fill,
            "exclude_percentile": exclude, "filter_size": filter_size,
            "filter_threshold": threshold, "bkg_estimator": bkg_est,
            "bkg_rms_estimator": rms_est,
        }
        if clip == "none":
            kwargs["sigma_clip"] = None
        elif clip is not None:
            kwargs["sigma_clip"] = clip
        size = box[0] if square else box
        header = (f"case {case} shape={rows}x{columns} box={box[0]}x{box[1]} "
                  f"square={int(square)} fill={fill!r} exclude={exclude!r} "
                  f"filter={filter_size[0]}x{filter_size[1]} "
                  f"threshold={'none' if threshold is None else repr(threshold)} "
                  f"clip={ctext} bkg={btext} rms={rtext}")
        lines += [header, floats(data),
                  "-" if mask is None else "".join("1" if v else "0" for v in mask.ravel()),
                  "-" if coverage is None else "".join("1" if v else "0" for v in coverage.ravel())]
        try:
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                bkg = Background2D(data, size, **kwargs)
                background, rms = bkg.background, bkg.background_rms
        except ValueError as error:
            message = re.sub(r"np\.int64\((\d+)\)", r"\1", str(error))
            lines += [f"error: {message}", "-", "-", "-", "-", "-"]
            continue
        points = [(int(rng.integers(0, rows)), int(rng.integers(0, columns))) for _ in range(25)]
        threshold = (1.0 - exclude / 100.0) * bkg.box_size[0] * bkg.box_size[1]
        lines[-4] += f" ties={tied(bkg.n_pixels_mesh, threshold)}"
        lines += [
            floats(bkg.background_mesh), floats(bkg.background_rms_mesh),
            " ".join(str(int(v)) for v in np.ravel(bkg.n_pixels_mesh)),
            f"{float(bkg.background_median)!r} {float(bkg.background_rms_median)!r}",
            " ".join(f"{i},{j},{float(background[i, j])!r}" for i, j in points),
            " ".join(f"{i},{j},{float(rms[i, j])!r}" for i, j in points),
        ]
    (HERE / "background.txt").write_text("\n".join(lines) + "\n")
    print(f"{CASES} cases")


if __name__ == "__main__":
    main()
