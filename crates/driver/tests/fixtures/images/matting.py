"""Records what `images_matting.byn` should give, for `matting.byn` to compare with.

Run from this folder with NumPy and SciPy: `python3 matting.py`. The matrix is built here entry by
entry from equation 12 of the paper, and SciPy solves it directly.
"""

from random import Random

import numpy as np
from scipy.ndimage import gaussian_filter
from scipy.sparse import coo_array
from scipy.sparse.linalg import spsolve

ROWS, COLUMNS = 40, 52
EPSILON = 1e-5
FEW = [52, 67]  # which of the pictures of `few_marks` to keep: 54 by 4 pixels and 13 by 45


def laplacian(picture: np.ndarray) -> coo_array:
    """The matting Laplacian of windows of 3 by 3 pixels."""
    rows, columns = picture.shape[:2]
    places = np.arange(rows * columns).reshape(rows, columns)
    values, down, across = [], [], []
    for row in range(1, rows - 1):
        for column in range(1, columns - 1):
            part = np.s_[row - 1 : row + 2, column - 1 : column + 2]
            colors, here = picture[part].reshape(9, 3), places[part].ravel()
            apart = colors - colors.mean(0)
            spread = apart.T @ apart / 9 + EPSILON / 9 * np.eye(3)
            values.append(np.eye(9) - (1 + apart @ np.linalg.solve(spread, apart.T)) / 9)
            down.append(np.repeat(here, 9))
            across.append(np.tile(here, 9))
    indices = np.concatenate(down), np.concatenate(across)
    return coo_array((np.concatenate(values).ravel(), indices), shape=(places.size,) * 2).tocsr()


def solved(picture: np.ndarray, known: np.ndarray) -> np.ndarray:
    """The shares in `picture`: those `known`, and the solution where that is less than 0."""
    matrix = laplacian(picture)
    wanted = np.flatnonzero(known.ravel() < 0)
    given = np.flatnonzero(known.ravel() >= 0)
    shares = known.ravel().copy()
    shares[wanted] = spsolve(matrix[wanted][:, wanted], -matrix[wanted][:, given] @ shares[given])
    return shares.reshape(known.shape)


def few_marks() -> None:
    """Writes two of 400 small noisy pictures with a mark or two far from most pixels, for which a
    search for the shares is easily ended too early: red, green and blue, what is known, and the
    solution."""
    source = Random(3)
    for number in range(max(FEW) + 1):
        columns, rows = source.randint(3, 60), source.randint(3, 60)
        picture = np.zeros((rows, columns, 3), np.uint8)
        low, high = source.randint(0, 200), source.randint(1, 255)
        for row, column, channel in np.ndindex(rows, columns, 3):
            slope = high * (row + column * channel) // (columns + rows)
            picture[row, column, channel] = (low + slope + source.randint(0, number % 60)) % 256
        known = np.full((rows, columns), -1.0)
        marks = []
        for _ in range(2):
            left, top = source.randint(0, columns - 1), source.randint(0, rows - 1)
            right = source.randint(left + 1, columns)
            marks.append(np.s_[top : source.randint(top + 1, rows), left:right])
        known[marks[1]] = 0.0
        known[marks[0]] = 1.0
        if number in FEW:
            shares = np.clip(solved(picture / 255, known), 0, 1)
            kept = np.dstack([picture, known, shares]).astype(np.float32)
            np.save(f"matting_few_{number}.npy", kept)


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
    np.save("matting_in.npy", picture)
    np.save("matting_shares.npy", np.array([known, true, solved(picture, known)]))
    few_marks()


if __name__ == "__main__":
    main()
