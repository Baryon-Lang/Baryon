"""Writes the reference files of `relight.byn` with NumPy and SciPy: a picture, a sample, the
picture's brightness after the guided filter, the picture relit, and with the sample's colours.
Run it here: `python3 relight.py`.
"""

import numpy as np
from scipy.ndimage import uniform_filter

RADIUS = 5
WIDE = 90  # a square larger than the picture
FORWARD = np.array([[0.3811, 0.5783, 0.0402], [0.1967, 0.7244, 0.0782], [0.0241, 0.1288, 0.8444]])
AXES = np.array([[1, 1, 1], [1, 1, -2], [1, -1, 0]]) / np.sqrt([[3], [6], [2]])


def encoded(light):
    """The sRGB numbers of linear light."""
    return np.where(light <= 0.0031308, 12.92 * light, 1.055 * light ** (1 / 2.4) - 0.055)


def guided(plane, radius):
    """The guided filter of He, Sun and Tang, `plane` guiding itself."""

    def boxed(numbers):
        return uniform_filter(numbers, 2 * radius + 1, mode="nearest")

    middle = boxed(plane)
    spread = boxed(plane * plane) - middle * middle
    slope = spread / (spread + 0.01)
    return boxed(slope) * plane + boxed(middle * (1 - slope))


def opponents(picture):
    """The three channels of Reinhard and others, a row for each pixel."""
    return np.log(np.maximum(1 / 65535, picture[:, :, :3].reshape(-1, 3) @ FORWARD.T)) @ AXES.T


source = np.random.default_rng(4858)
y, x = np.mgrid[0:150, 0:20]
edge = np.where(x + y < 80, 0.03, 0.6)[:, :, None]
picture = np.clip(edge * source.uniform(0.7, 1.3, (150, 20, 4)), 0, 1)
sample = source.uniform(0, 1, (12, 9, 3)) ** [1, 2, 3]
np.save("relight_in.npy", picture)
np.save("relight_sample.npy", sample)

light = encoded(picture[:, :, :3] @ np.array([14581, 46983, 3972]) / 65536)
base = guided(light, RADIUS)
np.save("relight_base.npy", np.stack([base, guided(light, WIDE)]))
relit = picture.copy()
relit[:, :, :3] *= 2 ** (1.5 * (1 - base) ** 2 - 0.8 * base**2)[:, :, None]
np.save("relight_out.npy", relit)

ours, theirs = opponents(picture), opponents(sample)
moved = (ours - ours.mean(0)) / ours.std(0) * theirs.std(0) + theirs.mean(0)
colors = np.exp(moved @ AXES) @ np.linalg.inv(FORWARD).T
np.save("relight_colors.npy", np.dstack([colors.reshape(150, 20, 3), picture[:, :, 3]]))
