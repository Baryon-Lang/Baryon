"""Writes `drizzle.npy`: what STScI's `drizzle` package makes of the frames of `drizzle.byn`. For each
case the picture, 0 where nothing fell, and the weight.

The package leaves out part of the drops at the edge of a frame and of the picture, so both get a
margin here, of pixels without weight and of pixels that are cut off again.

Run with NumPy and `drizzle` 3.1.0 installed: `python3 record_drizzle.py`.
"""

from pathlib import Path

import numpy as np
from drizzle.resample import Drizzle

HERE = Path(__file__).parent
HEIGHT, WIDTH = 16, 20
MARGIN = 12
ROWS, COLUMNS = np.mgrid[0:HEIGHT, 0:WIDTH]
MATRICES = [
    [[1.0, 0.0, 0.3], [0.0, 1.0, -0.6]],
    [[0.9996, -0.03, 1.1], [0.03, 0.9996, 0.2]],
    [[0.4, -0.95, 12.0], [0.95, 0.4, -4.0]],
    [[-1.02, 0.1, 18.4], [0.05, 0.97, 0.4]],
]
WEIGHTS = [1.0, 0.5, 2.0, 0.7]
SCALES = [1.0, 2.0, 1.0, 0.5]
OFFSETS = [0.0, -3.0, 0.0, 10.0]
CASES = [(2.0, 1.0, False), (2.0, 0.6, False), (0.5, 1.0, False), (1.5, 0.8, True)]


def drawn(k):
    """Frame `k`, as `drizzle.byn` draws it, with a missing pixel in one."""
    frame = 100.0 + ((ROWS * 37 + COLUMNS * 101 + k * 53) * (k + 3)) % 97
    if k == 2:
        frame[5, 7] = np.nan
    return frame


def made(scale, pixfrac, is_green):
    """The picture and the weight of one case. With `is_green` the frames have the mosaic GRBG."""
    shape = (round(HEIGHT * scale), round(WIDTH * scale))
    whole = (shape[0] + 2 * MARGIN, shape[1] + 2 * MARGIN)
    job = Drizzle(kernel="square", out_shape=whole, fillval=0.0)
    rows, columns = np.mgrid[0 : HEIGHT + 6, 0 : WIDTH + 6] - 3.0
    for k, matrix in enumerate(np.array(MATRICES)):
        frame = drawn(k) * SCALES[k] + OFFSETS[k]
        weight = np.where(np.isfinite(frame), WEIGHTS[k], 0.0)
        if is_green:
            weight[(ROWS + COLUMNS) % 2 == 1] = 0.0
        x = matrix[0, 0] * columns + matrix[0, 1] * rows + matrix[0, 2]
        y = matrix[1, 0] * columns + matrix[1, 1] * rows + matrix[1, 2]
        places = np.dstack([(x + 0.5) * scale - 0.5, (y + 0.5) * scale - 0.5]) + MARGIN
        job.add_image(
            np.pad(np.nan_to_num(frame), 3).astype("f4"), 1.0, places,
            weight_map=np.pad(weight, 3).astype("f4"), pixfrac=pixfrac, in_units="cps",
            iscale=1.0, pixel_scale_ratio=1.0,
        )
    inner = slice(MARGIN, -MARGIN)
    return job.out_img[inner, inner], job.out_wht[inner, inner] * scale * scale


results = [np.concatenate([part.ravel() for part in made(*case)]) for case in CASES]
np.save(HERE / "drizzle.npy", np.concatenate(results).astype("f4"))
