"""Record AstroPy 8.0.3's `LinearLSQFitter` with 999 to 5,000 points for `many_points.byn`
(roadmap 4.2.14.22).

Usage: python3 -I record_many_points.py > many_points.txt

Run it with AstroPy 8.0.3 and NumPy 2.5.5 installed. It prints what `many_points.byn` prints: the
derivatives of three surfaces at points with zeros, NaN and infinities, then per fit the
coefficients, the rank, the residual and the singular values, and two entries of the covariance.
"""

import warnings

import numpy as np
from astropy.modeling.fitting import LinearLSQFitter
from astropy.modeling.models import (
    Chebyshev1D,
    Chebyshev2D,
    Legendre2D,
    Linear1D,
    Planar2D,
    Polynomial2D,
)


def show(count, name, model, fitter):
    """Print the fitted `model` and the `fitter`'s `fit_info`."""
    print(count, name, " ".join(f"{value:.10g}" for value in model.parameters))
    info = fitter.fit_info
    sizes = " ".join(f"{value:.10g}" for value in info["singular_values"])
    print(info["rank"], f"{info['residuals'][0]:.10g}", sizes)
    covariance = model.cov_matrix.cov_matrix
    print(f"{covariance[0, 0]:.8g} {covariance[1, 0]:.8g}")


def main():
    """Print every line."""
    warnings.simplefilter("ignore")
    x = np.array([0.0, -0.0, 0.3, -1.7, 1e200, np.nan, np.inf, -np.inf, 0.9])
    y = np.array([1.5, -0.0, np.nan, 0.2, 0.1, 0.4, 0.6, -0.7, -np.inf])
    print(True)
    print(Chebyshev2D(2, 1).fit_deriv(x[2:7], y[2:7]))
    print(Legendre2D(1, 2).fit_deriv(x[:4], y[:4]))
    print(Polynomial2D(3).fit_deriv(x[2:4], y[3:5]))
    for count in [999, 1000, 1024, 1025, 5000]:
        i = np.arange(count)
        a = (i * 7919) % 8209 / 4096.0 - 1.0
        b = (i * 104729) % 7919 / 4096.0 - 1.0
        z = 3.0 + a / 4.0 - b * b / 2.0 + ((i * 31) % 17) / 128.0
        w = 1.0 + (i % 5) / 4.0
        held = Chebyshev1D(4)
        held.c1 = 0.5
        held.c1.fixed = True
        fitter = LinearLSQFitter(calc_uncertainties=True)
        show(count, "series", fitter(held, a, z, weights=w), fitter)
        show(count, "surface", fitter(Legendre2D(2, 1), a, b, z), fitter)
        show(count, "plane", fitter(Planar2D(1.0, 1.0, 0.0), a, b, z, weights=w), fitter)
        show(count, "line", fitter(Linear1D(1.0, 0.0), a * 1e6 + 3e6, z), fitter)


if __name__ == "__main__":
    main()
