"""Records what Photutils 3.1.1 measures with a clipper that has `grow`, for `grown.byn` (roadmap
4.7.27): the meshes of `Background2D`, `LocalBackground`, `ApertureStats` and
`detect_threshold`.

Run it with Photutils 3.1.1, AstroPy 8.0.3 and NumPy 2.5.5, and with NumPy on correctly rounded
functions, as `../rounded/README.md` says.

It writes `grown.txt`, nine lines a case for 80 cases:

1. `case k shape=RxC box=HxW filter=N estimator=name[,a,b] rms=name[,a,b] ring=name[,a,b]
   clip=CLIP radii=IN,OUT`, the estimators and clipper as in `record_axis.py`;
2. the image, row by row, `nan` and `inf` included;
3. the background mesh of `Background2D(..., filter_size=N, exclude_percentile=100)`, row by row;
4. its RMS mesh;
5. its `n_pixels_mesh`;
6. `x,y` of each of 4 positions;
7. `LocalBackground(IN, OUT, ring)` there;
8. `ApertureStats` of circles of radius `IN` there: `sum`, `mean`, `median`, `std` and
   `center_aper_area` of the first, then of the next;
9. one pixel of `detect_threshold(image, 2.0)`.

A box clipped whole is filled from its neighbours, which may tie for the place, so an image with
one is drawn again.

Every float is written with `repr`, so it reads back to the same bits.
"""

import pathlib
import sys
import warnings

import numpy as np
import photutils
from astropy.stats import SigmaClip
from photutils.aperture import ApertureStats, CircularAperture
from photutils.background import Background2D, LocalBackground
from photutils.segmentation import detect_threshold

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from record_local import estimator, floats  # noqa: E402

CASES = 80


def pick(rng, clip, noise):
    """A random estimator of the noise, or of the level, clipped by `clip`. The noise about a
    centre far from the values is NaN and would be filled too, so none is about one."""
    while True:
        est, name, _ = estimator(rng)
        far = noise and getattr(est, "M", None) is not None
        if hasattr(est, "calc_background_rms") == noise and not far:
            est.sigma_clip = clip
            return est, name


def main():
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(47270)
    lines = []
    case = 0
    while case < CASES:
        shape = (int(rng.integers(6, 32)), int(rng.integers(6, 32)))
        data = np.round(rng.normal(10.0, 2.0, shape) + (rng.random(shape) < 0.06) * 30.0, 3)
        if rng.random() < 0.3:
            data[rng.random(shape) < 0.04] = rng.choice([np.nan, np.inf])
        box = (int(rng.integers(3, 12)), int(rng.integers(3, 12)))
        size = int(rng.choice([1, 3]))
        grow = float(rng.choice([1.0, 1.5, 2.0]))
        sigma, most = float(rng.choice([2.5, 3.0])), int(rng.choice([1, 5, 10]))
        cen, std = str(rng.choice(["median", "mean"])), str(rng.choice(["std", "mad_std"]))
        clip = SigmaClip(sigma=sigma, maxiters=most, cenfunc=cen, stdfunc=std, grow=grow)
        level, level_name = pick(rng, clip, False)
        noise, noise_name = pick(rng, clip, True)
        ring, ring_name = pick(rng, clip, rng.random() < 0.3)
        inner = float(np.round(rng.uniform(1.5, 4.0), 2))
        outer = float(np.round(inner + rng.uniform(1.5, 5.0), 2))
        bkg = Background2D(data, box, filter_size=size, exclude_percentile=100.0,
                           sigma_clip=clip, bkg_estimator=level, bkg_rms_estimator=noise)
        if np.min(bkg.n_pixels_mesh) == 0:
            continue  # filled from its neighbours, whose ties `background.txt` covers
        xs = np.round(rng.uniform(-3.0, shape[1] + 2.0, 4), 2)
        ys = np.round(rng.uniform(0.0, shape[0], 4), 2)
        sky = LocalBackground(inner, outer, ring)(data, xs, ys)
        stats = ApertureStats(data, CircularAperture(np.column_stack((xs, ys)), inner),
                              sigma_clip=clip)
        found = np.column_stack([
            np.asarray(getattr(stats.center_aper_area, "value", stats.center_aper_area))
            if name == "center_aper_area" else getattr(stats, name)
            for name in ("sum", "mean", "median", "std", "center_aper_area")])
        threshold = detect_threshold(data, 2.0, sigma_clip=clip)
        lines += [
            f"case {case} shape={shape[0]}x{shape[1]} box={box[0]}x{box[1]} filter={size} "
            f"estimator={level_name} rms={noise_name} ring={ring_name} "
            f"clip={sigma!r},0.0,0.0,{most},{cen},{std},{grow!r} radii={inner!r},{outer!r}",
            floats(data), floats(bkg.background_mesh), floats(bkg.background_rms_mesh),
            " ".join(str(n) for n in np.ravel(bkg.n_pixels_mesh)),
            " ".join(f"{float(x)!r},{float(y)!r}" for x, y in zip(xs, ys, strict=True)),
            floats(sky), floats(found), repr(float(threshold[0, 0]))]
        case += 1
    (HERE / "grown.txt").write_text("\n".join(lines) + "\n")
    print(f"{CASES} cases")


if __name__ == "__main__":
    main()
