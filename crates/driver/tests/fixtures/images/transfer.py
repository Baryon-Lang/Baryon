"""Writes the reference files of `transfer.byn` with NumPy: a picture, a sample, and the picture with
the sample's colours. Run it here: `python3 transfer.py`.
"""

import numpy as np

FORWARD = np.array([[0.3811, 0.5783, 0.0402], [0.1967, 0.7244, 0.0782], [0.0241, 0.1288, 0.8444]])
AXES = np.array([[1, 1, 1], [1, 1, -2], [1, -1, 0]]) / np.sqrt([[3], [6], [2]])


def opponents(picture):
    """The three channels of Reinhard and others, a row for each pixel."""
    return np.log(np.maximum(1 / 65535, picture[:, :, :3].reshape(-1, 3) @ FORWARD.T)) @ AXES.T


source = np.random.default_rng(4858)
y, x = np.mgrid[0:150, 0:20]
edge = np.where(x + y < 80, 0.03, 0.6)[:, :, None]
picture = np.clip(edge * source.uniform(0.7, 1.3, (150, 20, 4)), 0, 1)
sample = source.uniform(0, 1, (12, 9, 3)) ** [1, 2, 3]
np.save("transfer_in.npy", picture)
np.save("transfer_sample.npy", sample)

ours, theirs = opponents(picture), opponents(sample)
moved = (ours - ours.mean(0)) / ours.std(0) * theirs.std(0) + theirs.mean(0)
colors = np.exp(moved @ AXES) @ np.linalg.inv(FORWARD).T
np.save("transfer_colors.npy", np.dstack([colors.reshape(150, 20, 3), picture[:, :, 3]]))
