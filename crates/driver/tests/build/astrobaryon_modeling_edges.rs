//! Edge cases of `AstroBaryon`'s fitters, kernels and the models' special functions that Neon
//! found before 0.4.2 (roadmap 1.9.1196 to 1.9.1205): each raises `AstroPy`'s or `SciPy`'s error,
//! or gives their value, where it used to panic, loop past its inputs or give another value.

use super::examples::prints;
use super::library_warnings::prints_and_warns;
use std::io;

/// `TRFLSQFitter` with no free parameter, equal bounds, no evaluations or a start outside its
/// bounds; the fitters on empty data, on weights and grids of the wrong shape, with a zero
/// `maxiter` or a negative `acc`; and `LinearLSQFitter` on columns of extreme scale or a NaN
/// `rcond` each give `AstroPy` 8.0.3's message or values. `AstroPy`'s `IndexError` for TRF on
/// no data is a `ValueError` with its message, as the fitters raise no `IndexError`.
#[test]
fn fitter_edges_raise_astropy_s_errors() -> io::Result<()> {
    prints_and_warns(
        "astrobaryon-fitting-edges",
        FIT,
        FIT_PRINTED,
        "AstropyUserWarning: The fit may be poorly conditioned\n\n\
         AstropyUserWarning: The fit may be unsuccessful; check fit_info['message'] for \
         more information.\n",
    )
}

/// `Ring2DKernel` refuses a negative radius or width with `AstroPy`'s message, and the inverse
/// incomplete gamma functions at a shape of 0 are `SciPy`'s NaN, so a Sersic profile of index 0
/// is NaN, as `AstroPy`'s is.
#[test]
fn ring_and_sersic_edges_match_astropy() -> io::Result<()> {
    prints("astrobaryon-shape-edges", SHAPES, SHAPES_PRINTED)
}

/// The program `fitter_edges_raise_astropy_s_errors` runs.
const FIT: &str = r#"from astrobaryon.modeling.fitting import (
    LevMarLSQFitter, LinearLSQFitter, NonFiniteValueError, TRFLSQFitter,
)
from astrobaryon.modeling.models import (
    Chebyshev1D, Chebyshev2D, Gaussian1D, Gaussian2D, Linear1D, Polynomial1D,
)
from linalg import LinAlgError
from math import nan


def trf(model: Gaussian1D, x: Array[f64, 1], y: Array[f64, 1], maxiter: int) -> None:
    try:
        print(TRFLSQFitter()(model, x, y, maxiter=maxiter).parameters)
    except ValueError as e:
        print("ValueError:", e.message)
    except NonFiniteValueError as e:
        print("NonFiniteValueError:", e.message)


def linear(x: Array[f64, 1], y: Array[f64, 1], weights: Array[f64, 1]) -> None:
    try:
        print(LinearLSQFitter()(Linear1D(), x, y, weights=weights).parameters)
    except ValueError as e:
        print("ValueError:", e.message)
    except LinAlgError as e:
        print("LinAlgError:", e.message)


def levmar(x: Array[f64, 1], y: Array[f64, 1], weights: Array[f64, 1]) -> None:
    try:
        print(LevMarLSQFitter()(Gaussian1D(1.0, 2.0, 1.0), x, y, weights=weights).parameters)
    except ValueError as e:
        print("ValueError:", e.message)
    except NonFiniteValueError as e:
        print("NonFiniteValueError:", e.message)


def grids(gx: Array[f64, 2], gy: Array[f64, 2], gz: Array[f64, 2]) -> None:
    try:
        print(LevMarLSQFitter()(Gaussian2D(), gx, gy, gz).parameters)
    except ValueError as e:
        print("ValueError:", e.message)
    except NonFiniteValueError as e:
        print("NonFiniteValueError:", e.message)
    try:
        print(TRFLSQFitter()(Gaussian2D(), gx, gy, gz).parameters)
    except ValueError as e:
        print("ValueError:", e.message)
    except NonFiniteValueError as e:
        print("NonFiniteValueError:", e.message)
    try:
        print(LinearLSQFitter()(Chebyshev2D(1, 1), gx, gy, gz).parameters)
    except ValueError as e:
        print("ValueError:", e.message)
    except LinAlgError as e:
        print("LinAlgError:", e.message)


def empty() -> None:
    none: Array[f64, 1] = Array.zeros(0)
    try:
        print(LinearLSQFitter()(Chebyshev1D(1), none, none).parameters)
    except ValueError as e:
        print("ValueError:", e.message)
    except LinAlgError as e:
        print("LinAlgError:", e.message)
    try:
        print(LinearLSQFitter()(Polynomial1D(1), none, none).parameters)
    except ValueError as e:
        print("ValueError:", e.message)
    except LinAlgError as e:
        print("LinAlgError:", e.message)
    try:
        print(LinearLSQFitter()(Chebyshev2D(1, 1), none, none, none).parameters)
    except ValueError as e:
        print("ValueError:", e.message)
    except LinAlgError as e:
        print("LinAlgError:", e.message)
    trf(Gaussian1D(), none, none, 100)


def counts(maxiter: int, acc: f64) -> None:
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y = Array([0.1, 0.9, 2.0, 0.9, 0.1])
    try:
        fitter = LevMarLSQFitter()
        fitted = fitter(Gaussian1D(1.0, 2.0, 1.0), x, y, maxiter=maxiter, acc=acc)
        info = fitter.fit_info
        if info is not None:
            print(fitted.parameters, info.ierr, info.nfev == 0)
    except ValueError as e:
        print("ValueError:", e.message)
    except NonFiniteValueError as e:
        print("NonFiniteValueError:", e.message)


def scaled() -> None:
    try:
        f1 = LinearLSQFitter()(
            Polynomial1D(3),
            Array([1e50, 2e50, 3e50, 4e50, 5e50]),
            Array([1.0, 2.0, 3.0, 4.0, 5.0]),
        )
        print(round(f1.parameters[0], 12))
        f2 = LinearLSQFitter()(
            Linear1D(), Array([1e-160, 2e-160, 3e-160]), Array([1.0, 2.0, 3.0]),
        )
        print(f2.parameters[0])
        fitter = LinearLSQFitter()
        fitter(
            Polynomial1D(2), Array([0.0, 1.0, 2.0, 3.0]), Array([1.0, 2.0, 5.0, 10.0]),
            rcond=nan,
        )
        info = fitter.fit_info
        if info is not None:
            print(info.rank)
    except ValueError as e:
        print("ValueError:", e.message)
    except LinAlgError as e:
        print("LinAlgError:", e.message)


def main() -> None:
    x = Array([0.0, 1.0, 2.0, 3.0])
    y = Array([0.1, 1.0, 0.5, 0.1])
    held = Gaussian1D(1.0, 1.0, 1.0)
    held.amplitude.fixed = True
    held.mean.fixed = True
    held.stddev.fixed = True
    trf(held, x, y, 100)
    pinned = Gaussian1D(1.0, 1.0, 1.0)
    pinned.mean.min = 1.0
    pinned.mean.max = 1.0
    trf(pinned, x, y, 100)
    trf(Gaussian1D(1.0, 1.0, 1.0), x, y, 0)
    outside = Gaussian1D(1.0, 1.0, 1.0)
    outside.mean.min = 2.0
    trf(outside, x, y, 100)
    empty()
    three = Array([0.0, 1.0, 2.0])
    linear(three, Array([1.0, 3.0, 5.0]), Array([1.0, 1.0, 1.0, 999.0]))
    linear(three, Array([1.0, 3.0, 5.0]), Array([1.0]))
    five = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    bump = Array([0.1, 0.9, 2.0, 0.9, 0.1])
    levmar(five, bump, Array([2.0]))
    levmar(five, bump, Array([1.0, 2.0]))
    grids(
        Array([[0.0, 1.0, 2.0], [0.0, 1.0, 2.0]]),
        Array([[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]]),
        Array([[1.0, 0.5], [0.5, 1.0], [0.2, 0.5]]),
    )
    counts(0, 1e-7)
    counts(100, -1.0)
    scaled()
"#;

/// What `FIT` prints, as `AstroPy` 8.0.3 prints it.
const FIT_PRINTED: &str = r"ValueError: `bounds` must contain 2 elements.
ValueError: Each lower bound must be strictly less than each upper bound.
ValueError: `max_nfev` must be None or positive integer.
ValueError: Initial guess is outside of provided bounds
ValueError: zero-size array to reduction operation minimum which has no identity
[nan nan]
ValueError: zero-size array to reduction operation minimum which has no identity
ValueError: index 0 is out of bounds for axis 0 with size 0
ValueError: x and y should have the same shape
ValueError: x and y should have the same shape
[1.99608858 2.         0.79546406]
ValueError: operands could not be broadcast together with shapes (2,) (5,) 
ValueError: x, y and z should have the same shape
ValueError: x, y and z should have the same shape
ValueError: x, y and z should have the same shape
[1.99608858 2.         0.79546406] 1 False
[1. 2. 1.] 0 True
3.0
1.0000000000000002e+160
3
";

/// The program `ring_and_sersic_edges_match_astropy` runs.
const SHAPES: &str = r#"from astrobaryon.convolution import Ring2DKernel
from astrobaryon.modeling.models import Sersic1D, Sersic2D
from special import gammainccinv, gammaincinv


def ring(radius_in: f64, width: f64) -> None:
    try:
        print(Ring2DKernel(radius_in, width).shape)
    except ValueError as e:
        print("ValueError:", e.message)


def main() -> None:
    ring(2.0, -3.0)
    ring(2.0, -1.0)
    ring(-1.0, 3.0)
    ring(-1.0, 2.0)
    ring(1.0, 1.0)
    print(gammaincinv(0.0, 0.5), gammaincinv(0.0, 0.0), gammaincinv(0.0, 1.0))
    print(gammainccinv(0.0, 0.5), gammainccinv(0.0, 0.0), gammainccinv(0.0, 1.0))
    print(Sersic1D(amplitude=2.0, r_eff=3.0, n=0.0)(Array([0.0, 1.0, 3.0, 6.0])))
    print(Sersic2D(amplitude=2.0, r_eff=3.0, n=0.0)(Array([0.0, 1.0, 3.0]), Array([0.0, 0.0, 0.0])))
"#;

/// What `SHAPES` prints, as `AstroPy` 8.0.3 and `SciPy` 1.18.1 print it.
const SHAPES_PRINTED: &str = r"ValueError: r_in=2.0 and width=-3.0 must both be >=0
ValueError: r_in=2.0 and width=-1.0 must both be >=0
ValueError: r_in=-1.0 and width=3.0 must both be >=0
ValueError: the ring's area must not be 0
(5, 5)
nan 0.0 inf
nan inf 0.0
[nan nan nan nan]
[nan nan nan]
";
