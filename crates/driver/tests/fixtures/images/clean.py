"""Records what the filters of `images_clean.byn` should give, for `clean.byn` to compare with.

Run from this folder with NumPy and SciPy: `python3 clean.py`. The wavelets are smoothed by SciPy's
`convolve1d`, and the other filters are written here in the plainest way from their papers, so that
nothing is shared with the library.
"""

import numpy as np
from scipy.ndimage import convolve1d

LEVELS = 5


def smoothed(picture: np.ndarray, apart: int) -> np.ndarray:
    """The B3 spline with holes, along rows and columns, mirrored about the edge pixels."""
    kernel = np.zeros(4 * apart + 1)
    kernel[::apart] = [1 / 16, 1 / 4, 3 / 8, 1 / 4, 1 / 16]
    down = convolve1d(picture, kernel, axis=0, mode="mirror")
    return convolve1d(down, kernel, axis=1, mode="mirror")


def planes(picture: np.ndarray, levels: int) -> np.ndarray:
    """The wavelet planes, and what is left."""
    result = []
    for level in range(levels):
        smooth = smoothed(picture, 2**level)
        result.append(picture - smooth)
        picture = smooth
    return np.array([*result, picture])


def quietened(picture: np.ndarray, levels: int, strength: float) -> np.ndarray:
    """Soft thresholding of the planes."""
    dot = np.zeros((513, 513, 1))
    dot[256, 256] = 1
    shares = np.sqrt((planes(dot, levels)[:-1] ** 2).sum((1, 2, 3)))
    split = planes(picture, levels)
    noise = np.median(np.abs(split[0]), axis=(0, 1)) / 0.6744897501960817 / shares[0]
    for level in range(levels):
        most = strength * noise * shares[level]
        split[level] = np.sign(split[level]) * np.maximum(np.abs(split[level]) - most, 0)
    return split.sum(0)


def neighbors_mean(picture: np.ndarray, radius: int) -> np.ndarray:
    """Symmetric nearest neighbour, on colours multiplied by alpha."""
    rows, columns, _ = picture.shape
    source = picture.copy()
    source[:, :, :3] *= picture[:, :, 3:]
    wide = np.pad(source, ((radius, radius), (radius, radius), (0, 0)), mode="edge")
    result = np.zeros_like(picture)
    for row in range(rows):
        for column in range(columns):
            window = wide[row : row + 2 * radius + 1, column : column + 2 * radius + 1]
            window = window.reshape(-1, 4)
            middle, half = source[row, column], len(window) // 2
            one, other = window[:half], window[::-1][:half]
            far = ((one - middle) ** 2).sum(1), ((other - middle) ** 2).sum(1)
            picked = np.where((far[0] < far[1])[:, None], one, other)
            picked[far[0] == far[1]] = ((one + other) / 2)[far[0] == far[1]]
            result[row, column] = (picked.sum(0) + middle) / (half + 1)
    result[:, :, :3] /= result[:, :, 3:]
    return result


picture = np.random.default_rng(4883).uniform(0.05, 1.0, (11, 14, 4))
picture[3:7, 4:9, :3] += 1.0  # a brighter block, whose edges the filters should see
np.save("clean_in.npy", picture)
np.save("clean_planes.npy", planes(picture, LEVELS))
np.save("clean_quiet.npy", quietened(picture, LEVELS, 1.5))
np.save("clean_neighbors.npy", neighbors_mean(picture, 2))
