"""Records Photutils 3.2.0's adaptive moments for the tests of `photutils_adaptive.byn` and
`photutils_adapterr.byn` (roadmap 4.7.80).

    python3 -I record.py

Run it with Photutils 3.2.0 and NumPy 2.5.5, with NumPy on correctly rounded functions, as
`../rounded/README.md` says. It writes, every float by `repr`:

- `image.txt`, the 60 rows of an image of 90 columns: 14 elliptical sources, some touching, some at
  the edge, on noise; then as many rows of errors, of the mask (0 or 1) and of the labels;
- `fits.txt`, a line per fit: the method (`mask` 1, `correct` 4), the label, the local background,
  the start `x y sigma`, the limits `steps drift moment`; then `x y xx yy xy rho4`, the status, the
  steps, the flux, the masked fraction, the variance of the flux and the 25 covariances.
"""

import pathlib

import numpy as np
import photutils
from photutils.segmentation._batch_catalog import (batch_adaptive_flux,
                                                   batch_adaptive_masked_fraction,
                                                   batch_adaptive_moments)
from photutils.utils._moments import adaptive_moments_errors

HERE = pathlib.Path(__file__).resolve().parent
LIMITS = ((400, 15.0, 8000.0), (400, 15.0, 8000.0), (6, 15.0, 8000.0), (400, 0.3, 8000.0),
          (400, 15.0, 6.0))


def images(rng):
    """The image, its errors, its mask and its labels."""
    y, x = np.mgrid[0:60, 0:90].astype(float)
    data = rng.normal(0.0, 1.0, (60, 90))
    best = np.full((60, 90), 4.0)
    segm = np.zeros((60, 90), dtype=int)
    for label in range(1, 15):
        x0, y0 = rng.uniform(-1.0, 91.0), rng.uniform(-1.0, 61.0)
        a, turn = rng.uniform(0.6, 4.0), rng.uniform(0.0, np.pi)
        b = a * rng.uniform(0.4, 1.0)
        along = (x - x0) * np.cos(turn) + (y - y0) * np.sin(turn)
        across = (y - y0) * np.cos(turn) - (x - x0) * np.sin(turn)
        light = rng.uniform(20.0, 400.0) * np.exp(-0.5 * ((along / a)**2 + (across / b)**2))
        data += light
        segm[light > best] = label
        best = np.maximum(best, light)
    error = np.sqrt(1.0 + np.abs(data) / 5.0)
    return data, error, (rng.random((60, 90)) < 0.01).astype(np.uint8), segm


def starts(data, segm, rng):
    """Every source's label, centroid, moved a little, and size."""
    y, x = np.mgrid[0:60, 0:90]
    out = []
    for label in range(1, 15):
        inside = segm == label
        if inside.sum() < 5:
            continue
        light = data * inside
        out.append((label, (light * x).sum() / light.sum() + rng.uniform(-0.3, 0.3),
                    (light * y).sum() / light.sum() + rng.uniform(-0.3, 0.3),
                    np.sqrt(inside.sum() / 20.0)))
    return out


def main():
    """Writes the two files."""
    assert photutils.__version__ == "3.2.0", photutils.__version__
    rng = np.random.default_rng(20261224)
    data, error, mask, segm = images(rng)
    rows = [" ".join(repr(value) for value in row)
            for part in (data, error, mask, segm) for row in part.tolist()]
    (HERE / "image.txt").write_text("\n".join(rows) + "\n")
    lines = []
    for number, limits in enumerate(LIMITS):
        found = starts(data, segm, rng)
        labels = np.array([one[0] for one in found], dtype=np.int64)
        x0, y0, sigma = (np.array([one[k] for one in found]) for k in (1, 2, 3))
        method = 1 if number == 0 else 4
        background = rng.uniform(-0.5, 0.5, len(found))
        shared = {"mask": mask, "segm": segm, "seg_method": method, "labels": labels}
        steps, drift, moment = limits
        moments, status, n_iter = batch_adaptive_moments(
            data, xcen0=x0, ycen0=y0, sigma0=sigma, local_bkg=background,
            skip=np.zeros(len(found), dtype=np.uint8), max_iter=steps, max_shift=drift,
            max_moment=moment, **shared)
        forced = {"xcen": moments[:, 0].copy(), "ycen": moments[:, 1].copy(),
                  "mxx": moments[:, 2].copy(), "myy": moments[:, 3].copy(),
                  "mxy": moments[:, 4].copy(), "xmirror": x0, "ymirror": y0}
        flux = batch_adaptive_flux(data, error=error, local_bkg=background, **forced, **shared)
        masked = batch_adaptive_masked_fraction(data, **forced, **shared)
        shape = moments[:, [2, 4, 4, 3]].reshape(-1, 2, 2)
        variance, covariance = adaptive_moments_errors(flux[:, 2:17], flux[:, 17:], shape)
        for k, label in enumerate(labels):
            values = [background[k], x0[k], y0[k], sigma[k], float(steps), drift, moment,
                      *moments[k], float(status[k]), float(n_iter[k]), flux[k, 0], masked[k],
                      variance[k], *covariance[k].ravel()]
            lines.append(f"{method} {label} " + " ".join(repr(float(one)) for one in values))
    (HERE / "fits.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
