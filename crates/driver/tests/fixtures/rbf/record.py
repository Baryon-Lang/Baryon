"""Records what SciPy's `RBFInterpolator` gives for `surfaces.byn`: run `python3 record.py` here
to write `surfaces.txt`. Recorded with SciPy 1.18.1."""

import warnings
from pathlib import Path

import numpy as np
from scipy.interpolate import RBFInterpolator

KERNELS = [
    "linear", "thin_plate_spline", "cubic", "quintic", "multiquadric",
    "inverse_multiquadric", "inverse_quadratic", "gaussian",
]


def points(count: int, dimensions: int, state: int) -> np.ndarray:
    """The points `surfaces.byn` makes."""
    made = np.zeros((count, dimensions))
    for i in range(count):
        for k in range(dimensions):
            state = (state * 1103515245 + 12345) % 2147483648
            made[i, k] = state / 2147483648 * 10 - 3
    return made


def main() -> None:
    """Writes one value to a line, in the program's order."""
    warnings.simplefilter("ignore")  # a degree below a kernel's least
    values: list[float] = []
    for dimensions in [2, 3]:
        y = points(40, dimensions, 17)
        x = points(6, dimensions, 5)
        d = np.sin(y[:, 0]) + y[:, dimensions - 1] * 0.3
        for kernel in KERNELS:
            for degree in [-1, 0, 1, 2, 3]:
                for smoothing in [0.0, 0.5]:
                    values += RBFInterpolator(
                        y, d, smoothing=smoothing, kernel=kernel, epsilon=1.3, degree=degree
                    )(x).tolist()
        values += RBFInterpolator(y, d)(x).tolist()
    Path("surfaces.txt").write_text("".join(f"{value!r}\n" for value in values))


if __name__ == "__main__":
    main()
