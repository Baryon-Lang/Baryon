"""Records what `images_matting.byn` should give, for `matting.byn` to compare with.

Run from this folder with NumPy and SciPy: `python3 matting.py`. The matrix is built here entry by
entry from equation 12 of the paper, and SciPy solves it directly.
"""

import numpy as np
from scipy.ndimage import gaussian_filter
from scipy.sparse import coo_array
from scipy.sparse.linalg import spsolve

ROWS, COLUMNS = 40, 52
EPSILON = 1e-5


def laplacian(picture: np.ndarray) -> coo_array:
    """The matting Laplacian of windows of 3 by 3 pixels."""
    places = np.arange(ROWS * COLUMNS).reshape(ROWS, COLUMNS)
    values, down, across = [], [], []
    for row in range(1, ROWS - 1):
        for column in range(1, COLUMNS - 1):
            part = np.s_[row - 1 : row + 2, column - 1 : column + 2]
            colors, here = picture[part].reshape(9, 3), places[part].ravel()
            apart = colors - colors.mean(0)
            spread = apart.T @ apart / 9 + EPSILON / 9 * np.eye(3)
            values.append(np.eye(9) - (1 + apart @ np.linalg.solve(spread, apart.T)) / 9)
            down.append(np.repeat(here, 9))
            across.append(np.tile(here, 9))
    indices = np.concatenate(down), np.concatenate(across)
    return coo_array((np.concatenate(values).ravel(), indices), shape=(places.size,) * 2).tocsr()


def main() -> None:
    """Writes the picture, what is known of it, the shares it was made with and the solution."""
    source = np.random.default_rng(48134)
    y, x = np.mgrid[:ROWS, :COLUMNS]
    true = np.clip((15 - np.hypot(x - 25, y - 20)) / 8 + 0.5, 0, 1)
    smooth = [gaussian_filter(source.normal(0, 1, (ROWS, COLUMNS)), 6) for _ in range(6)]
    thing = np.stack([0.8 + smooth[0], 0.5 + smooth[1], 0.2 + smooth[2]], 2)
    behind = np.stack([0.2 + smooth[3], 0.4 + smooth[4], 0.7 + smooth[5]], 2)
    picture = true[:, :, None] * thing + (1 - true[:, :, None]) * behind
    picture = np.clip(picture + source.normal(0, 0.002, picture.shape), 0, 1)
    known = np.where(true >= 1, 1.0, np.where(true <= 0, 0.0, -1.0))
    matrix = laplacian(picture)
    wanted = np.flatnonzero(known.ravel() < 0)
    given = np.flatnonzero(known.ravel() >= 0)
    shares = known.ravel().copy()
    shares[wanted] = spsolve(matrix[wanted][:, wanted], -matrix[wanted][:, given] @ shares[given])
    np.save("matting_in.npy", picture)
    np.save("matting_shares.npy", np.array([known, true, shares.reshape(ROWS, COLUMNS)]))


if __name__ == "__main__":
    main()
