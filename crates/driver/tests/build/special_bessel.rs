//! The Bessel functions of real order and the spherical Bessel functions of `special` (roadmap
//! 3.18.5), built and run and checked against the values mpmath records, as [`super::special`]
//! checks the other families, with its tolerances.

use super::special::check;
use super::special_sweep::matches;
use std::io;

/// The program: reads `cases.txt`, one case a line, the function's name, the order and the
/// argument, then the order of the derivative for `jvp`, `yvp`, `ivp` and `kvp`, or 1 for the
/// derivative of a spherical function and 0 for its value, then the size its error is measured
/// against and the reference, and prints what the function gives, one line each.
const BESSEL_REAL: &str = "\
from special import iv, ive, ivp, jv, jve, jvp, kv, kve, kvp, yv, yve, yvp
from special import spherical_in, spherical_jn, spherical_kn, spherical_yn


def main() -> Raises[None, OSError | ValueError]:
    with open(\"cases.txt\") as cases:
        for line in cases:
            fields = line.split()
            name = fields[0].copy()
            v = float(fields[1])
            x = float(fields[2])
            if name.startswith(\"spherical_\"):
                n = int(fields[1])
                derivative = fields[3] == \"1\"
                if name == \"spherical_jn\":
                    print(spherical_jn(n, x, derivative))
                elif name == \"spherical_yn\":
                    print(spherical_yn(n, x, derivative))
                elif name == \"spherical_in\":
                    print(spherical_in(n, x, derivative))
                else:
                    print(spherical_kn(n, x, derivative))
            elif name == \"jv\":
                print(jv(v, x))
            elif name == \"yv\":
                print(yv(v, x))
            elif name == \"iv\":
                print(iv(v, x))
            elif name == \"kv\":
                print(kv(v, x))
            elif name == \"jve\":
                print(jve(v, x))
            elif name == \"yve\":
                print(yve(v, x))
            elif name == \"ive\":
                print(ive(v, x))
            elif name == \"kve\":
                print(kve(v, x))
            elif name == \"jvp\":
                print(jvp(v, x, int(fields[3])))
            elif name == \"yvp\":
                print(yvp(v, x, int(fields[3])))
            elif name == \"ivp\":
                print(ivp(v, x, int(fields[3])))
            else:
                print(kvp(v, x, int(fields[3])))
";

/// `jv`, `yv`, `iv`, `kv`, their scaled forms and derivatives, and the four spherical functions
/// and their derivatives, at the 6,348 cases of `bessel_real.txt`: orders up to 60 of either
/// sign and from 60 to 250, arguments from 1e-3 to 1e8, and `SciPy`'s values, or the limits,
/// at the ends.
#[test]
fn real_order_bessel_functions_match_the_recorded_values() {
    check("special-bessel-real", BESSEL_REAL, "bessel_real.txt").unwrap();
}

/// `ivp` and `jvp` at an order next to 0 and a small x (roadmap 1.9.1424, issue #2104): Y and K
/// of the reflection formula passed the largest `f64` before the sine of the order brought them
/// back, giving ±∞ or NaN, and below x = 1e-300 that term was left out, giving the value at
/// order 0.
#[test]
fn derivatives_of_i_and_j_beside_order_0() -> io::Result<()> {
    let program = "\
from special import ivp, jvp


def main():
    print(ivp(1e-10, 1e-10, 28))
    print(jvp(1e-10, 1e-10, 28))
    print(ivp(1e-15, 1e-45, 7))
    print(jvp(1e-15, 1e-45, 7))
    print(ivp(1e-15, 1e-105, 3))
    print(jvp(1e-15, 1e-105, 3))
    print(ivp(1e-299, 1e-150, 3))
    print(jvp(1e-299, 1e-150, 3))
    print(ivp(1e-299, 1e-20, 20))
    print(jvp(1e-299, 1e-20, 20))
    print(ivp(1e-299, 1e-05, 60))
    print(jvp(1e-299, 1e-05, 60))
    print(ivp(1e-30, 1e-301, 2))
    print(jvp(1e-30, 1e-301, 2))
    print(ivp(1e-30, 5e-324, 2))
    print(jvp(1e-30, 1e-308, 3))
    print(ivp(-1e-280, 1e-301, 2))
    print(jvp(1e-280, 0.5, 180))
";
    matches(
        "special-bessel-beside-order-0",
        program,
        &[
            (-1.088_886_942_098_220_1e298, 1e-12),
            (-1.088_886_942_098_220_1e298, 1e-12),
            (7.199_999_999_999_236e302, 1e-12),
            (7.199_999_999_999_236e302, 1e-12),
            (1.999_999_999_999_513_6e300, 1e-12),
            (1.999_999_999_999_513_6e300, 1e-12),
            (2.0e151, 1e-12),
            (2.0e151, 1e-12),
            (-1.216_451_004_088_321_3e118, 1e-12),
            (-1.216_451_004_088_321_3e118, 1e-12),
            (-1.386_831_185_456_911_9e81, 1e-12),
            (-1.386_831_185_456_871_2e81, 1e-12),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (-1.710_395_067_387_053e101, 1e-12),
        ],
    )
}
