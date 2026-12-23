"""Writes the reference files of `focus.byn` with NumPy and SciPy: a picture of light with alpha,
how much each pixel is to be blurred, and the picture after Variable Blur and after Tileable Blur.
Run it here: `python3 focus.py`.
"""

import numpy as np
from scipy.ndimage import gaussian_filter1d

RADIUS = 4.0
MARGIN = 60


def blurred(picture, down, across, mode):
    """`picture`, with its colours multiplied by the alpha, after a Gaussian blur."""
    for axis, size in [(0, down), (1, across)]:
        if size > 0:
            reach = int(np.ceil(5 * size - 0.5))
            picture = gaussian_filter1d(picture, size, axis=axis, mode=mode, radius=reach)
    return picture


def parted(picture):
    """`picture` with its colours not multiplied by the alpha."""
    return np.dstack([picture[:, :, :3] / picture[:, :, 3:], picture[:, :, 3]])


source = np.random.default_rng(4874)
picture = source.uniform(0, 1, (41, 33, 4))
picture[:, :, 3] = np.maximum(picture[:, :, 3], 0.1)
shares = np.linspace(-0.1, 1.1, 41 * 33).reshape(41, 33)
picture, shares = picture.astype(np.float32), shares.astype(np.float32)
np.save("focus_in.npy", picture)
np.save("focus_shares.npy", shares)

solid = picture.astype(float)
solid[:, :, :3] *= solid[:, :, 3:]
# A wide margin, so that nothing the blurs carry over the edges is lost between them.
around = np.pad(solid, ((MARGIN, MARGIN), (MARGIN, MARGIN), (0, 0)), mode="edge")
sizes = [0, 0.5]
while sizes[-1] < RADIUS:
    sizes.append(min(RADIUS, sizes[-1] * 2**0.5))
steps = [around]
for low, high in zip(sizes, sizes[1:]):
    more = np.sqrt(high**2 - low**2)
    steps.append(blurred(steps[-1], more, more, "nearest"))
wanted = (RADIUS * np.clip(shares.astype(float), 0, 1)) ** 2
mixed = np.zeros_like(solid)
for channel in range(4):
    levels = [step[MARGIN:-MARGIN, MARGIN:-MARGIN, channel] for step in steps]
    levels = np.array(levels)
    for place in np.ndindex(shares.shape):
        known = levels[(slice(None), *place)]
        mixed[(*place, channel)] = np.interp(wanted[place], np.square(sizes), known)
np.save("focus_varied.npy", parted(mixed).astype(np.float32))
np.save("focus_tiled.npy", parted(blurred(solid, 3.0, 1.5, "wrap")).astype(np.float32))
