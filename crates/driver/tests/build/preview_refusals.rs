//! Preview features given crafted inputs that hung or panicked in 0.4.2 (issues #1964, #1965,
//! #1985, #2027, #2028 and #2039): isophotes, Lomb-Scargle and box least-squares periodograms,
//! histograms and time bins now refuse them with an error a program can catch.

use super::examples::prints;

/// The program of [`inputs_past_any_grid_raise`].
const PROGRAM: &str = r#"from math import inf
from astrobaryon import units as u
from astrobaryon.stats import histogram
from astrobaryon.time import Time
from astrobaryon.timeseries import BoxLeastSquares, LombScargle, aggregate_downsample
from linalg import LinAlgError
from photutils.isophote import Ellipse, EllipseGeometry


def isophotes(sma: f64, eps: f64, step: f64) -> Raises[None, ValueError]:
    image = Array.zeros((32, 32))
    for r in range(32):
        for c in range(32):
            dy = f64(r) - 16.0
            dx = f64(c) - 16.0
            image[r, c] = 100.0 / (1.0 + 0.1 * (dx * dx + dy * dy))
    ellipse = Ellipse(image, EllipseGeometry(16.0, 16.0, sma, eps, 0.0))
    try:
        found = ellipse.fit_image(step=step, linear=False, maxsma=10.0)
        print(len(found.isophotes))
    except ValueError as error:
        print(error.message)
    except IndexError as error:
        print(error.message)


def fast(t: list[f64], algorithm: str, oversampling: int) -> Raises[None, ValueError]:
    search = LombScargle(Array(t), Array([1.0, 2.0, 3.0]))
    try:
        grid = Array([1.0, 2.0, 3.0, 4.0])
        power = search.power(
            grid, method="fast", algorithm=algorithm, oversampling=oversampling,
        )
        print(power[0])
    except ValueError as error:
        print(error.message)
    except LinAlgError as error:
        print(error.message)


def boxes() -> Raises[None, ValueError]:
    try:
        far = BoxLeastSquares(Array([-9.0e18, 0.0, 9.0e18]), Array([1.0, 0.0, 1.0]))
        print(len(far.compute_stats(1.004, 0.502, 0.0).transit_times))
    except ValueError as error:
        print(error.message)
    except LinAlgError as error:
        print(error.message)
    times = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    search = BoxLeastSquares(times, Array([1.0, 0.5, 1.0, 1.0, 1.0]))
    for method in ["fast", "slow"]:
        try:
            print(search.power(Array([inf]), 0.2, method=method).power)
        except ValueError as error:
            print(error.message)


def counts() -> Raises[None, ValueError]:
    try:
        print(len(histogram(Array([0.0, 1.0]), 9223372036854775807)[0]))
    except ValueError as error:
        print(error.message)
    times = Time(Array([2458000.0, 2458001.0]), format="jd", scale="tdb")
    for size in [-86400.0, -1e-20]:
        try:
            made = aggregate_downsample(times, Array([1.0, 2.0]), time_bin_size=size * u.s)
            print(len(made.values))
        except ValueError as error:
            print(error.message)
        except IndexError as error:
            print(error.message)


def main() -> Raises[None, ValueError]:
    isophotes(-5.0, 0.2, -0.5)
    isophotes(5.0, -1e100, 0.2)
    isophotes(5.0, -1.0, 0.2)
    fast([0.0, 1e308, 2.0], "lra", 5)
    fast([0.0, 1e308, 2.0], "fasper", 5)
    fast([0.0, 1e300, 2.0], "lra", 5)
    fast([0.0, 1e300, 2.0], "fasper", 5)
    fast([0.0, 1.0, 2.0], "fasper", 9223372036854775807)
    boxes()
    counts()
"#;

/// What [`PROGRAM`] prints. An isophote with an ellipticity of -1e100 has no sample on the image,
/// so the first fit gives `Photutils`' `IndexError`.
const PRINTED: &str = "\
the first sma must not be negative, got -5.0
list index out of range
17
the fast methods cannot place t = 1e+308 on their grid, counted from 0.0
the fast methods cannot place t = 1e+308 on their grid, counted from 0.0
inf
inf
Maximum allowed dimension exceeded
array is too big; the data span more transits than an array holds
a period of inf has more bins than an array holds
Maximum allowed size exceeded
Maximum allowed dimension exceeded
negative dimensions are not allowed
negative dimensions are not allowed
";

/// Each input ran for ever or stopped the program (roadmap 1.9.1353, 1.9.1354, 1.9.1367, 1.9.1391,
/// 1.9.1392 and 1.9.1396). `AstroPy` and `Photutils` raise `ValueError`, `OverflowError`,
/// `MemoryError` or `IndexError` for them, give NaN, or never return.
#[test]
fn inputs_past_any_grid_raise() {
    prints("preview-refusals", PROGRAM, PRINTED).unwrap();
}
