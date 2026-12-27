//! Fits of many points, which `AstroBaryon`'s fitters take a block of rows at a time and on every
//! core (roadmap 4.2.14.19), and polynomials at many points (roadmap 4.2.14.20).

use super::examples::prints;
use std::io;

/// The best fit to forty copies of 600 points is the best fit to one copy, to 1e-12, for every
/// polynomial, with weights and a fixed coefficient too; a small star is found on an image most of
/// whose rows its slopes do not reach; and a NaN among many points gives the error it gives among
/// few.
#[test]
fn fits_of_many_points_match_fits_of_few() -> io::Result<()> {
    prints(
        "astrobaryon-large-fits",
        r#"import math

from astrobaryon.modeling.fitting import LinearLSQFitter, NonFiniteValueError, TRFLSQFitter
from astrobaryon.modeling.models import (
    Chebyshev1D, Chebyshev2D, Gaussian2D, Legendre1D, Legendre2D, Polynomial1D, Polynomial2D,
)
from linalg import LinAlgError


def repeated(values: Array[f64, 1], times: int) -> Array[f64, 1]:
    """`values`, one copy after another."""
    out: Array[f64, 1] = Array.zeros(len(values) * times)
    for k in range(len(out)):
        out[k] = values[k % len(values)]
    return out


def close(few: Array[f64, 1], many: Array[f64, 1]) -> bool:
    """Whether two fits found the same coefficients to rounding."""
    return len(few) == len(many) and abs(few - many).max() < 1e-12


def main() -> Raises[None, ValueError | LinAlgError | NonFiniteValueError]:
    # The best fit to forty copies of the points is the best fit to one.
    x = Array.linspace(-3.0, 4.0, 600)
    y = math.sin(x * 7.0)
    z = math.cos(x * 5.0) + x * 0.3
    weights = 1.0 + math.sin(x * 11.0) ** 2
    many_x, many_y, many_z = (repeated(x, 40), repeated(y, 40), repeated(z, 40))
    many_weights = repeated(weights, 40)
    fit = LinearLSQFitter()
    held = Chebyshev1D(5)
    held.coefficients[1].value = 0.25
    held.coefficients[1].fixed = True
    print(
        close(
            fit(held, x, z, weights).parameters,
            fit(held, many_x, many_z, many_weights).parameters,
        ),
        close(fit(Legendre1D(4), x, z).parameters, fit(Legendre1D(4), many_x, many_z).parameters),
        close(
            fit(Polynomial1D(3), x, z).parameters, fit(Polynomial1D(3), many_x, many_z).parameters,
        ),
        close(
            fit(Chebyshev2D(2, 1), x, y, z).parameters,
            fit(Chebyshev2D(2, 1), many_x, many_y, many_z).parameters,
        ),
        close(
            fit(Legendre2D(1, 2), x, y, z).parameters,
            fit(Legendre2D(1, 2), many_x, many_y, many_z).parameters,
        ),
        close(
            fit(Polynomial2D(3), x, y, z).parameters,
            fit(Polynomial2D(3), many_x, many_y, many_z).parameters,
        ),
    )
    # A small star on a large image, whose slopes are 0 over most of the blocks of rows.
    size = 200
    columns: Array[f64, 2] = Array.zeros((size, size))
    rows: Array[f64, 2] = Array.zeros((size, size))
    for i in range(size):
        for j in range(size):
            columns[i, j] = f64(j)
            rows[i, j] = f64(i)
    image = Gaussian2D(5.0, 61.25, 140.5, 1.5, 2.5, 0.4)(columns, rows)
    star = TRFLSQFitter()(Gaussian2D(4.0, 62.0, 140.0, 2.0, 2.0, 0.3), columns, rows, image)
    print([f"{value:.9f}" for value in star.parameters])
    # A NaN stops a fit of many points as it stops one of a few.
    y[3] = math.nan
    many_y[20000] = math.nan
    for few in [True, False]:
        try:
            if few:
                print(fit(Legendre2D(1, 1), x, y, z).parameters[0])
            else:
                print(fit(Legendre2D(1, 1), many_x, many_y, many_z).parameters[0])
        except ValueError as error:
            print(error)
        except LinAlgError as error:
            print(error)
"#,
        "\
True True True True True True
['5.000000000', '61.250000000', '140.500000000', '1.500000000', '2.500000000', '0.400000000']
SVD did not converge
SVD did not converge
",
    )
}

/// The seven polynomials at 1, 300 and 20,000 points, of degrees 0, 1 and 4, with a domain, NaN,
/// infinity and a negative zero among them, hold the bits each point has alone.
#[test]
fn polynomials_at_many_points_give_the_bits_of_one_point() -> io::Result<()> {
    prints(
        "astrobaryon-large-polynomials",
        r#"import math

from astrobaryon.modeling.models import (
    Chebyshev1D, Chebyshev2D, Hermite1D, Legendre1D, Legendre2D, Polynomial1D, Polynomial2D,
)


def differing(many: Array[f64, 1], one: list[f64]) -> int:
    """How many of `many` have other bits than `one`; two NaN are the same."""
    count = 0
    for k in range(len(one)):
        same = many[k] == one[k] and math.copysign(1.0, many[k]) == math.copysign(1.0, one[k])
        count += int(not (same or (math.isnan(many[k]) and math.isnan(one[k]))))
    return count


def main() -> None:
    for n in [1, 300, 20000]:
        x = math.sin(Array.linspace(0.5, 90.0, n)) * 3.0
        y = math.cos(Array.linspace(0.2, 70.0, n)) * 2.0
        x[n // 3] = math.nan
        y[n // 2] = math.inf
        x[n // 5] = -0.0
        apart = 0
        for degree in [0, 1, 4]:
            c = [math.cos(f64(i * 5)) for i in range(degree + 1)]
            line = Polynomial1D(degree, coefficients=c)
            apart += differing(line(x), [line(v) for v in x])
            first = Chebyshev1D(degree, (-3.0, 4.0), coefficients=c)
            apart += differing(first(x), [first(v) for v in x])
            second = Legendre1D(degree, coefficients=c)
            apart += differing(second(x), [second(v) for v in x])
            third = Hermite1D(degree, coefficients=c)
            apart += differing(third(x), [third(v) for v in x])
            c = [math.sin(f64(i * 7 + 1)) for i in range((degree + 1) * (degree + 2) // 2)]
            surface = Polynomial2D(degree, coefficients=c)
            apart += differing(surface(x, y), [surface(x[k], y[k]) for k in range(n)])
            c = [math.sin(f64(i * 3 + 1)) for i in range((degree + 1) * 3)]
            wide = Chebyshev2D(degree, 2, (-3.0, 4.0), coefficients=c)
            apart += differing(wide(x, y), [wide(x[k], y[k]) for k in range(n)])
            tall = Legendre2D(2, degree, coefficients=c)
            apart += differing(tall(x, y), [tall(x[k], y[k]) for k in range(n)])
        print(n, apart)
"#,
        "1 0\n300 0\n20000 0\n",
    )
}
