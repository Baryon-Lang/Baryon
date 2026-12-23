"""Records what Photutils' nine PSF and PRF models give, for the Baryon test to check against.

Run with Python 3.13, NumPy 2, SciPy 1.18, AstroPy 8.0.3 and Photutils 3.1.1:
`python record.py > models.txt`. Each case is five lines: the model's name and its bounding
box, its parameters, the points' x, the points' y, and the values and then the derivatives,
one parameter after another.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import numpy as np
from photutils import psf

SEED = 4711
POINTS = 9


def numbers(values):
    """The values as text that reads back to the same bits."""
    return " ".join(repr(float(value)) for value in np.ravel(values))


def record(name, parameters, x, y):
    """Prints one case."""
    model = getattr(psf, name)(**parameters)
    (y_low, y_high), (x_low, x_high) = model.bounding_box.bounding_box()
    print(name, numbers([y_low, y_high, x_low, x_high]))
    print(numbers(model.parameters))
    print(numbers(x))
    print(numbers(y))
    derivatives = model.fit_deriv(x, y, *model.parameters)
    print(numbers(np.concatenate([model(x, y), *derivatives])))


def main():
    """Prints every case: the centre, a pixel whose corner is the centre, and random points."""
    rng = np.random.default_rng(SEED)
    widths = {
        "GaussianPSF": lambda: {
            "x_fwhm": rng.uniform(0.8, 5.0), "y_fwhm": rng.uniform(0.8, 5.0),
            "theta": rng.uniform(-90.0, 180.0),
        },
        "CircularGaussianPSF": lambda: {"fwhm": rng.uniform(0.8, 5.0)},
        "CircularGaussianSigmaPRF": lambda: {"sigma": rng.uniform(0.4, 2.0)},
        "MoffatPSF": lambda: {"alpha": rng.uniform(0.8, 4.0), "beta": rng.uniform(1.2, 5.0)},
        "AiryDiskPSF": lambda: {"radius": rng.uniform(0.8, 5.0)},
    }
    widths["GaussianPRF"] = widths["GaussianPSF"]
    widths["CircularGaussianPRF"] = widths["CircularGaussianPSF"]
    widths["MoffatPRF"] = widths["MoffatPSF"]
    widths["AiryDiskPRF"] = widths["AiryDiskPSF"]
    for name, width in sorted(widths.items()):
        for case in range(4):
            parameters = {
                "flux": rng.uniform(1.0, 1e5), "x_0": rng.uniform(0.0, 50.0),
                "y_0": rng.uniform(0.0, 50.0), **width(),
            }
            if case == 0 and "theta" in parameters:
                parameters["theta"] = 0.0
            if case == 1:
                parameters["x_0"] = 7.5
                parameters["y_0"] = 11.5
            x = np.round(parameters["x_0"] + rng.uniform(-6.0, 6.0, POINTS))
            y = np.round(parameters["y_0"] + rng.uniform(-6.0, 6.0, POINTS))
            x[:3] = [parameters["x_0"], 8.0, parameters["x_0"] + 0.5]
            y[:3] = [parameters["y_0"], 12.0, parameters["y_0"] + 2.0]
            record(name, parameters, x, y)


if __name__ == "__main__":
    main()
