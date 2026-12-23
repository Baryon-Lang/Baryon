"""Writes `points.txt`: the best transforms between lists of places, found with SciPy's
`least_squares`, which searches for each number of the matrix or, for turns, for the angle.
"""

import numpy as np
from scipy.optimize import least_squares

KINDS = {"SHIFT": 2, "RIGID": 3, "SIMILAR": 4, "AFFINE": 6, "PERSPECTIVE": 8}


def matrix_of(kind, p):
    """The matrix of the free numbers `p`."""
    if kind == "SHIFT":
        return np.array([[1, 0, p[0]], [0, 1, p[1]], [0, 0, 1.0]])
    if kind in ("RIGID", "SIMILAR"):
        size = p[3] if kind == "SIMILAR" else 1.0
        cos, sin = size * np.cos(p[2]), size * np.sin(p[2])
        return np.array([[cos, -sin, p[0]], [sin, cos, p[1]], [0, 0, 1.0]])
    return np.array([*p, *[0, 0, 1][len(p) - 6 :]]).reshape(3, 3)


def moved(matrix, places):
    """Where `matrix` takes `places`."""
    out = np.c_[places, np.ones(len(places))] @ matrix.T
    return out[:, :2] / out[:, 2:]


def best(kind, old, new):
    """The best matrix, with both lists scaled to about 1 from (0, 0) for the search."""
    middle, center = old.mean(0), new.mean(0)
    size = np.abs(old - middle).max()
    source, target = (old - middle) / size, (new - center) / size
    start = {"SHIFT": [0, 0], "RIGID": [0, 0, 0.3], "SIMILAR": [0, 0, 0.3, 1]}.get(
        kind, [1, 0, 0, 0, 1, 0, 0, 0][: KINDS[kind]]
    )
    found = least_squares(
        lambda p: (moved(matrix_of(kind, p), source) - target).ravel(),
        start, jac="3-point", method="lm", xtol=1e-15, ftol=1e-15, gtol=1e-15,
    )
    before = np.diag([1 / size, 1 / size, 1.0])
    before[:2, 2] = -middle / size
    after = np.array([[size, 0, center[0]], [0, size, center[1]], [0, 0, 1]])
    out = after @ matrix_of(kind, found.x) @ before
    return out / out[2, 2]


def main():
    """Records every case."""
    random = np.random.default_rng(3)
    turn = np.radians(-12.5)
    truths = {
        "SHIFT": np.array([[1, 0, 12.25], [0, 1, -7.5], [0, 0, 1.0]]),
        "RIGID": matrix_of("RIGID", [31.0, -12.0, turn]),
        "SIMILAR": matrix_of("SIMILAR", [31.0, -12.0, turn, 1.37]),
        "AFFINE": np.array([[0.93, 0.21, 15.0], [-0.14, 1.12, 40.0], [0, 0, 1.0]]),
        "PERSPECTIVE": np.array([[0.93, 0.21, 15.0], [-0.14, 1.12, 40.0], [2e-4, -1e-4, 1.0]]),
    }
    lines = []
    for kind, free in KINDS.items():
        for count in [max((free + 1) // 2, 2), 9, 25]:
            for scatter in [0.0, 0.05, 2.0]:
                old = random.uniform(0, [2000, 1500], (count, 2)).round(3)
                new = moved(truths[kind], old) + random.normal(0, scatter, (count, 2))
                new = new.round(6)
                matrix = best(kind, old, new)
                numbers = [*old.ravel(), *new.ravel(), *matrix.ravel()]
                lines.append(f"{kind} {count} " + " ".join("%.15g" % v for v in numbers))
    with open("points.txt", "w") as file:
        file.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
