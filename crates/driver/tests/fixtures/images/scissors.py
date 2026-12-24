"""Records how cheap the ways of `images_scissors.byn` can be, for `scissors.byn` to compare with.

Run from this folder with NumPy and SciPy: `python3 scissors.py`. The costs of all steps are worked
out here from the paper, and SciPy's `dijkstra` adds up the cheapest ones. Two ways can cost the
same, so what each costs is compared, and not which pixels it takes.
"""

import numpy as np
from scipy.ndimage import gaussian_filter
from scipy.sparse import csr_array
from scipy.sparse.csgraph import dijkstra

ROWS, COLUMNS = 24, 31
SCALES = [0.0, 0.7, 1.5]


def steps(picture: np.ndarray, scale: float) -> csr_array:
    """The cost of the step between any two neighbours."""
    planes = [gaussian_filter(picture[:, :, k], scale, mode="nearest") for k in range(3)]
    padded = [np.pad(plane, 1, mode="edge") for plane in planes]
    x = np.array([(p[1:-1, 2:] - p[1:-1, :-2]) / 2 for p in padded])
    y = np.array([(p[2:, 1:-1] - p[:-2, 1:-1]) / 2 for p in padded])
    sizes = np.hypot(x, y)
    band = sizes.argmax(0)[None]
    size = np.take_along_axis(sizes, band, 0)[0]
    along = [np.take_along_axis(v, band, 0)[0] / size for v in (y, -x)]
    bends = [
        p[1:-1, 2:] + p[1:-1, :-2] + p[2:, 1:-1] + p[:-2, 1:-1] - 4 * p[1:-1, 1:-1] for p in padded
    ]
    costs, places = [], ([], [])
    for row, column in np.ndindex(ROWS, COLUMNS):
        crosses = False
        for i, j in [(1, 0), (-1, 0), (0, 1), (0, -1)]:
            if 0 <= row + i < ROWS and 0 <= column + j < COLUMNS:
                for bend in bends:
                    here, there = bend[row, column], bend[row + i, column + j]
                    crosses |= here * there < 0 and abs(here) <= abs(there)
        for i, j in np.ndindex(3, 3):
            step = np.array([j - 1, i - 1])
            before = row - step[1], column - step[0]
            if not step.any() or not (0 <= before[0] < ROWS and 0 <= before[1] < COLUMNS):
                continue
            way = step / np.hypot(*step)
            at_p = way @ [along[0][before], along[1][before]]
            at_q = way @ [along[0][row, column], along[1][row, column]]
            at_q = at_q if at_p >= 0 else -at_q
            turn = np.arccos(min(abs(at_p), 1)) + np.arccos(np.clip(at_q, -1, 1))
            slope = 1 - size[row, column] / size.max()
            slope *= 1 if step.all() else np.sqrt(0.5)
            cost = [0 if crosses else 440, 440 * turn * 2 / (3 * np.pi), 143 * slope]
            costs.append(sum(int(part + 0.5) for part in cost))
            places[0].append(before[0] * COLUMNS + before[1])
            places[1].append(row * COLUMNS + column)
    count = ROWS * COLUMNS
    # Costs of 0 stay in, as a step that costs nothing.
    return csr_array((np.array(costs, float), places), shape=(count, count))


def main() -> None:
    """Writes the picture, and the costs from the first pixel of the third row to each other."""
    source = np.random.default_rng(48133)
    y, x = np.mgrid[:ROWS, :COLUMNS]
    shape = np.where((x - 14) ** 2 + (y - 12) ** 2 < 64, 0.7, 0.3)
    picture = shape[:, :, None] + source.normal(0, 0.06, (ROWS, COLUMNS, 3))
    np.save("scissors_in.npy", picture.astype(np.float32))
    picture = picture.astype(np.float32).astype(float)
    start = 2 * COLUMNS
    known = [dijkstra(steps(picture, scale), indices=start) for scale in SCALES]
    np.save("scissors_costs.npy", np.array(known).reshape(-1, ROWS, COLUMNS).astype(np.int64))


if __name__ == "__main__":
    main()
