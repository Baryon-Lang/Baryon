"""Records Photutils 3.1.1's background estimators called along an axis, and with a clipper that
has `grow`, for `axis.byn` (roadmap 4.7.27).

Run it with Photutils 3.1.1, AstroPy 8.0.3 and NumPy 2.5.5, and with NumPy on correctly rounded
functions, as `../rounded/README.md` says.

It writes `axis.txt`, three lines a case for 240 cases:

1. `case k shape=RxC axis=A estimator=name[,a,b] clip=CLIP`, `A` an axis or `none`, and the
   estimator and clipper as in `record_local.py`, a clipper with `grow` having it last;
2. the image, row by row, `nan` and `inf` included;
3. the estimates.

Every float is written with `repr`, so it reads back to the same bits.
"""

import pathlib
import sys
import warnings

import numpy as np
import photutils

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from record_local import estimator, floats  # noqa: E402

CASES = 240


def with_grow(rng, est, ctext):
    """`est` with `grow` set on its clipper half the time it has one of its own."""
    if ctext in ("default", "none") or rng.random() < 0.5:
        return ctext
    est.sigma_clip.grow = float(rng.choice([1.0, 1.5, 2.0]))
    from scipy.ndimage import binary_dilation
    est.sigma_clip._binary_dilation = binary_dilation
    return f"{ctext},{est.sigma_clip.grow!r}"


def main():
    assert photutils.__version__ == "3.1.1", photutils.__version__
    rng = np.random.default_rng(4727)
    lines = []
    for case in range(CASES):
        shape = (int(rng.integers(1, 26)), int(rng.integers(1, 26)))
        if case % 10 == 0:
            shape = (int(rng.integers(1, 9)), 1)
        data = np.round(rng.normal(10.0, 2.0, shape) + rng.exponential(1.0, shape)
                        * (rng.random(shape) < 0.05) * 30.0, 3)
        if rng.random() < 0.2:
            data = np.round(data)
        if rng.random() < 0.4:
            data[rng.random(shape) < 0.05] = rng.choice([np.nan, np.inf, -np.inf])
        if rng.random() < 0.2:
            data[:, rng.integers(0, shape[1])] = np.nan
        est, etext, ctext = estimator(rng)
        ctext = with_grow(rng, est, ctext)
        axis = [None, 0, 1, 0, 1, -1, -2][rng.integers(0, 7)]
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            found = est(data, axis=axis)
        lines += [f"case {case} shape={shape[0]}x{shape[1]} "
                  f"axis={'none' if axis is None else axis} estimator={etext} clip={ctext}",
                  floats(data), floats(found)]
    (HERE / "axis.txt").write_text("\n".join(lines) + "\n")
    print(f"{CASES} cases")


if __name__ == "__main__":
    main()
