"""Writes `stacks.txt`: small stacks made with AstroPy 8.0.3's `sigma_clip(axis=0)` and NumPy, by
the steps of ccdproc's `Combiner`, whose results they are where it has the same options.

`stacks.byn` draws the same frames and prints the same lines.
"""

import pathlib
import warnings

import numpy as np
from astropy.stats import sigma_clip
from ccdproc import Combiner
from astropy.nddata import CCDData

HERE = pathlib.Path(__file__).resolve().parent
FRAMES, ROWS, COLUMNS = 13, 5, 6
# name, then sigma below, above, passes, centre and spread, or None for no clipping
CLIPS = {
    "all": None,
    "defaults": (3, 3, 5, "median", "std"),
    "one side": (4, 1.5, 1, "mean", "std"),
    "mad": (3, 3, None, "median", "mad_std"),
    "mean, mad": (2, 2.5, 2, "mean", "mad_std"),
}


def frames(kind):
    """Frames with outliers and holes; no frame reaches the first pixel, and one the second."""
    k, row, column = np.meshgrid(*map(np.arange, (FRAMES, ROWS, COLUMNS)), indexing="ij")
    drawn = (k * 7919 + row * 104729 + column * 1299709 + k * k * row * 31 + k * column * 77) % 1009
    out = 100.0 + drawn / 37.0
    out[drawn % 11 == 0] += 300.0
    out[drawn % 13 == 0] = np.nan
    out[:, 0, 0] = np.nan
    out[np.arange(FRAMES) != 1, 0, 1] = np.inf
    return out.astype(kind).astype(float)


def main():
    """Makes every stack and writes it."""
    warnings.simplefilter("ignore")
    lines = []
    weights = 0.5 + np.arange(FRAMES) % 4
    for kind in ("f64", "f32"):
        for changed in (False, True):
            stack = frames(kind.replace("f64", "f8").replace("f32", "f4"))
            if changed:
                stack = (stack * (1.0 + 0.1 * np.arange(FRAMES))[:, None, None]
                         + (-3.0 * np.arange(FRAMES))[:, None, None])
            for name, clip in CLIPS.items():
                out = ~np.isfinite(stack)
                if clip:
                    low, high, passes, centre, spread = clip
                    out = sigma_clip(stack, sigma_lower=low, sigma_upper=high, maxiters=passes,
                                     cenfunc=centre, stdfunc=spread, axis=0).mask
                used = (~out).sum(axis=0)
                left = np.where(out, np.nan, stack)
                shares = np.where(out, 0, weights[:, None, None])
                made = {
                    "mean": np.add.reduce(np.where(out, 0, stack), axis=0) / used,
                    "weighted": np.add.reduce(np.where(out, 0, stack) * shares, axis=0)
                    / np.add.reduce(shares, axis=0),
                    "median": np.nanmedian(left, axis=0),
                }
                if not clip:
                    by_ccdproc = Combiner(
                        [CCDData(frame, unit="adu", mask=~np.isfinite(frame)) for frame in stack])
                    assert np.array_equal(by_ccdproc.average_combine().data[used > 0],
                                          made["mean"][used > 0])
                    assert np.array_equal(by_ccdproc.median_combine().data[used > 0],
                                          made["median"][used > 0])
                for what, image in made.items():
                    lines.append(f"{kind}, {name}, {what}{', changed' if changed else ''}")
                    lines.append(" ".join(repr(float(v)) for v in image.ravel()))
                lines.append(" ".join(map(str, used.ravel())))
    (HERE / "stacks.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
