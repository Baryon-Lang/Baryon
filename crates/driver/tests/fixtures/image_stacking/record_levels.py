"""Writes `levels.txt`: the scale, offset, weight and noise of the frames that `levels.byn` makes,
by the published methods in NumPy.

Run with NumPy installed: `python3 record_levels.py`.
"""

from pathlib import Path

import numpy as np

HERE = Path(__file__).parent
HEIGHT, WIDTH = 70, 90
STARS = np.array(
    [
        [20.2, 18.7], [45.0, 21.5], [70.4, 19.1], [22.9, 48.3], [47.6, 50.0], [68.8, 47.2],
        [4.0, 40.0],
    ]
)
ROWS, COLUMNS = np.mgrid[0:HEIGHT, 0:WIDTH]


def drawn(k):
    """Frame `k`, as `levels.byn` draws it."""
    number = (k + 1) * 7919 + ROWS * 104729 + COLUMNS * 1299709 + ROWS * COLUMNS * (31 + k)
    noise = (number * number + k) % 100003 / 50001.0 - 1.0
    frame = 100.0 + 10.0 * k + (2.0 + k % 3) * noise
    for i, (x, y) in enumerate(STARS):
        peak = 400.0 + 150.0 * i + (900.0 if i == 2 and k == 1 else 0.0)
        far = 1.0 + ((COLUMNS - x) ** 2 + (ROWS - y) ** 2) / 4.0
        frame += peak / (1.0 + 0.25 * k) / far**3
    if k == 2:
        frame[48, 23] = np.nan
        frame[0:5, :] = np.nan
    if k == 3:
        frame[50, 48] = 60000.0
    return frame


def flux(frame, x, y, radius):
    """A star's flux: the sum in a circle, less the median of a ring; NaN when not measurable."""
    reach = 2.0 * radius
    if min(x, y) < reach or x + reach > WIDTH - 1 or y + reach > HEIGHT - 1:
        return np.nan
    far = np.hypot(COLUMNS - x, ROWS - y)
    inside = frame[far <= radius]
    if inside.max() >= 50000.0 or not np.isfinite(frame[far <= reach]).all():
        return np.nan
    ring = frame[(far >= 1.5 * radius) & (far <= reach)]
    total = inside.sum() - len(inside) * np.median(ring)
    return total if total > 0.0 else np.nan


def noise_of(frame):
    """DER_SNR's noise, of the means of 8 by 8 pixels."""
    rows, columns = HEIGHT // 8, WIDTH // 8
    means = frame[: rows * 8, : columns * 8].reshape(rows, 8, columns, 8).mean(axis=(1, 3))
    bends = abs(2.0 * means[:, 1:-1] - means[:, :-2] - means[:, 2:])
    return 8.0 * 1.482602218505602 / np.sqrt(6.0) * np.nanmedian(bends)


def levels(frames, stars, radius, reference):
    """The lines of `levels.txt` for one call."""
    found = []
    for frame in frames:
        scale = 1.0
        if stars is not None:
            ours = np.array([flux(frames[reference], x, y, radius) for x, y in stars])
            theirs = np.array([flux(frame, x, y, radius) for x, y in stars])
            good = np.isfinite(ours / theirs)
            ratios, shares = (ours / theirs)[good], np.sqrt(ours[good])
            order = np.argsort(ratios)
            half = np.searchsorted(np.cumsum(shares[order]), 0.5 * shares.sum())
            scale = ratios[order][half]
        offset = np.nanmedian(frames[reference] - scale * frame)
        found.append((scale, offset, scale * noise_of(frame)))
    least = min(noise for _, _, noise in found)
    return [f"{s} {o} {(least / n) ** 2} {n}" for s, o, n in found]


def main():
    frames = [drawn(k) for k in range(5)]
    lines = levels(frames, STARS, 7.0, 0) + levels(frames, STARS, 5.5, 3)
    lines += levels(frames, None, 0.0, 0)
    (HERE / "levels.txt").write_text("\n".join(lines) + "\n")


main()
