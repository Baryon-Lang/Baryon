"""Records what the filters of `images_noise.byn` should give, for `noise.byn` to compare with.

Run from this folder with NumPy: `python3 noise.py`. NumPy's `Philox` gives the same draws as
Baryon's, so the filters, written here in the plainest way from GIMP's manual, give the same
pictures.
"""

import numpy as np

SEED = 7


def draws(stream: int) -> np.random.Generator:
    """The draws of one row."""
    return np.random.Generator(np.random.Philox(key=SEED).jumped(stream))


def noisy(picture: np.ndarray, amounts: list, normal: bool, multiplied: bool) -> np.ndarray:
    """RGB Noise."""
    result = picture.copy()
    for (row, column, channel), number in np.ndenumerate(picture):
        if column == 0 and channel == 0:
            rng = draws(row)
        if normal:
            size, turn = rng.random(2)
            change = np.sqrt(-2 * np.log1p(-size)) * np.cos(2 * np.pi * turn) * amounts[channel] / 2
        else:
            change = rng.uniform(-1, 1) * amounts[channel]
        result[row, column, channel] += change * (number if multiplied else 1)
    result[:, :, 3] = result[:, :, 3].clip(0, 1)
    return result


def hurled(picture: np.ndarray, share: float) -> np.ndarray:
    """Hurl."""
    result = picture.copy()
    for row, line in enumerate(result):
        rng = draws(row)
        for pixel in line:
            if rng.random() < share:
                pixel[:] = rng.random(4)
    return result


def moved(picture: np.ndarray, share: float, times: int, slur: bool) -> np.ndarray:
    """Slur, or Pick."""
    rows, columns, _ = picture.shape
    for time in range(times):
        before = np.pad(picture, ((1, 1), (1, 1), (0, 0)), mode="edge")
        picture = picture.copy()
        for row in range(rows):
            rng = draws(time * rows + row)
            for column in range(columns):
                if rng.random() < share:
                    chance = rng.random()
                    place = np.searchsorted([0.8, 0.9], chance, side="right")
                    place = [1, 0, 2][place] if slur else int(9 * chance)
                    picture[row, column] = before[row + place // 3, column + place % 3]
    return picture


def scattered(picture: np.ndarray, across: int, down: int) -> np.ndarray:
    """Spread."""
    rows, columns, _ = picture.shape
    wide = np.pad(picture, ((down, down), (across, across), (0, 0)), mode="edge")
    result = picture.copy()
    for row in range(rows):
        rng = draws(row)
        for column in range(columns):
            i, j = int((2 * down + 1) * rng.random()), int((2 * across + 1) * rng.random())
            result[row, column] = wide[row + i, column + j]
    return result


picture = np.load("clean_in.npy")
picture[:, :, :3] /= 2
amounts = [0.1, 0.2, 0.3, 0.4]
kinds = [(True, False), (True, True), (False, False), (False, True)]
cases = [noisy(picture, amounts, normal, multiplied) for normal, multiplied in kinds]
cases += [hurled(picture, 0.4), moved(picture, 0.5, 3, False), moved(picture, 0.5, 3, True)]
cases += [scattered(picture, 3, 2)]
np.save("noise.npy", np.array(cases))
