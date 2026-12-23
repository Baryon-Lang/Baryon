"""Writes the `motion_*.npy` files that `fast_blurs.byn` compares `images_motion.byn` with: a soft
picture of random numbers with alpha, and what Zoom and Circular Motion Blur make of it, worked out
the slow way, as the mean of 4000 bilinear samples along each line or arc.

Run it in this folder: `python3 motion.py`. It needs NumPy and SciPy and takes a few seconds.
"""

import numpy as np
from scipy.ndimage import gaussian_filter

ROWS, COLUMNS, SAMPLES = 40, 56, 4000


def sample(source, y, x):
    """The bilinear mean of four pixels, clear outside. `source` has one clear pixel around it."""
    y, x = np.clip(y, -1, ROWS), np.clip(x, -1, COLUMNS)
    top = np.minimum(np.floor(y), ROWS - 1).astype(int)
    left = np.minimum(np.floor(x), COLUMNS - 1).astype(int)
    down, right = (y - top)[..., None], (x - left)[..., None]
    i, j = top + 1, left + 1
    return (
        (1 - down) * (1 - right) * source[i, j]
        + (1 - down) * right * source[i, j + 1]
        + down * (1 - right) * source[i + 1, j]
        + down * right * source[i + 1, j + 1]
    )


def main():
    """Works out four cases and saves them."""
    noise = np.random.default_rng(4).uniform(0, 1, (ROWS, COLUMNS, 4))
    picture = gaussian_filter(noise, (2, 2, 0), mode="nearest")
    low, high = picture.min((0, 1)), picture.max((0, 1))
    picture = (0.2 + 0.8 * (picture - low) / (high - low)).astype(np.float32)
    padded = np.zeros((ROWS + 2, COLUMNS + 2, 5))
    padded[1:-1, 1:-1, :3] = picture[..., :3] * picture[..., 3:]
    padded[1:-1, 1:-1, 3] = picture[..., 3]
    padded[1:-1, 1:-1, 4] = 1.0
    y, x = np.mgrid[0:ROWS, 0:COLUMNS].astype(float)
    results = []
    for kind, setting, center in [
        ("zoom", 0.6, (0.5, 0.5)),
        ("zoom", -0.8, (0.3, 0.6)),
        ("turn", 90.0, (0.5, 0.5)),
        ("turn", 360.0, (0.4, 0.7)),
    ]:
        middle, across = center[1] * ROWS, center[0] * COLUMNS
        total = np.zeros((ROWS, COLUMNS, 5))
        for part in (np.arange(SAMPLES) + 0.5) / SAMPLES:
            if kind == "zoom":
                way = setting * part
                total += sample(padded, y + way * (middle - y), x + way * (across - x))
            else:
                turn = np.radians(setting) * (part - 0.5)
                sine, cosine = np.sin(turn), np.cos(turn)
                down = middle + (x - across) * sine + (y - middle) * cosine
                total += sample(padded, down, across + (x - across) * cosine - (y - middle) * sine)
        colors = total[..., :3] / total[..., 3:4]
        alpha = total[..., 3:4] / (SAMPLES if kind == "zoom" else total[..., 4:])
        results.append(np.concatenate([colors, alpha], axis=2))
    np.save("motion_in.npy", picture)
    np.save("motion_out.npy", np.array(results).astype(np.float32))


if __name__ == "__main__":
    main()
