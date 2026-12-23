//! The functions of `special` that take a complex argument (roadmap 3.18.6), each an overload of
//! the real function's name (decision 0067), and the Faddeeva function `wofz` (4.2.7.3), built
//! and run and checked against the values mpmath records, as [`super::special`] checks the other
//! families, with its tolerances.

use super::special::check;

/// The program: reads `cases.txt`, one case a line, `loggamma_re` or `loggamma_im`, the
/// argument's real and imaginary parts, the size its error is measured against and the
/// reference, and prints that part of `loggamma` of the argument, one line each.
const LOGGAMMA: &str = "\
from special import loggamma


def main() -> Raises[None, OSError | ValueError]:
    with open(\"cases.txt\") as cases:
        for line in cases:
            fields = line.split()
            w = loggamma(complex(float(fields[1]), float(fields[2])))
            if fields[0] == \"loggamma_re\":
                print(w.real)
            else:
                print(w.imag)
";

/// The complex `loggamma` at the 312 cases of `loggamma_complex.txt`: around 1, 1.5 and 2,
/// near the poles 0 to −8, on both sides of the cut along the negative axis, far out to 10³,
/// and at the arguments that give NaN.
#[test]
fn complex_loggamma_matches_the_recorded_values() {
    check("special-loggamma-complex", LOGGAMMA, "loggamma_complex.txt").unwrap();
}

/// The program: reads `cases.txt`, one case a line, `cbessel_` and the function's name and
/// `_re` or `_im`, the order, the argument's real and imaginary parts, the size its error is
/// measured against and the reference, and prints that part of the function, one line each.
const BESSEL: &str = "\
from special import hankel1, hankel1e, hankel2, hankel2e, iv, ive, jv, jve, kv, kve, yv, yve


def main() -> Raises[None, OSError | ValueError]:
    with open(\"cases.txt\") as cases:
        for line in cases:
            fields = line.split()
            name = fields[0].copy()
            v = float(fields[1])
            z = complex(float(fields[2]), float(fields[3]))
            w = complex(0.0, 0.0)
            if name.startswith(\"cbessel_jve_\"):
                w = jve(v, z)
            elif name.startswith(\"cbessel_yve_\"):
                w = yve(v, z)
            elif name.startswith(\"cbessel_ive_\"):
                w = ive(v, z)
            elif name.startswith(\"cbessel_kve_\"):
                w = kve(v, z)
            elif name.startswith(\"cbessel_jv_\"):
                w = jv(v, z)
            elif name.startswith(\"cbessel_yv_\"):
                w = yv(v, z)
            elif name.startswith(\"cbessel_iv_\"):
                w = iv(v, z)
            elif name.startswith(\"cbessel_kv_\"):
                w = kv(v, z)
            elif name.startswith(\"cbessel_hankel1e_\"):
                w = hankel1e(v, z)
            elif name.startswith(\"cbessel_hankel2e_\"):
                w = hankel2e(v, z)
            elif name.startswith(\"cbessel_hankel1_\"):
                w = hankel1(v, z)
            else:
                w = hankel2(v, z)
            if name.endswith(\"_re\"):
                print(w.real)
            else:
                print(w.imag)
";

/// The Bessel functions of complex argument at the cases of `bessel_complex.txt`: every one of
/// `jv`, `yv`, `iv`, `kv`, `hankel1` and `hankel2` and their scaled forms at 96 points, orders
/// from −20 to 100 and arguments from 10⁻³ to 300 in every direction, on both real and both
/// imaginary half axes, and at the arguments that give NaN.
#[test]
fn complex_bessel_functions_match_the_recorded_values() {
    check("special-bessel-complex", BESSEL, "bessel_complex.txt").unwrap();
}

/// The program: reads `cases.txt`, one case a line, `wofz_re` or `wofz_im`, the argument's real
/// and imaginary parts, |w(z)| and the reference, and prints that part of `wofz` of the
/// argument, one line each.
const FADDEEVA: &str = "\
from special import wofz


def main() -> Raises[None, OSError | ValueError]:
    with open(\"cases.txt\") as cases:
        for line in cases:
            fields = line.split()
            w = wofz(complex(float(fields[1]), float(fields[2])))
            if fields[0] == \"wofz_re\":
                print(w.real)
            else:
                print(w.imag)
";

/// The Faddeeva function at the 206 arguments of `faddeeva.txt`: over the upper half plane from
/// 10⁻³ to 300, near the real axis out into the wings, across the boundaries |z| = 8 and
/// Im z = 0.8 between its three methods, and in the lower half plane down to Im z = −3.
#[test]
fn faddeeva_function_matches_the_recorded_values() {
    check("special-faddeeva", FADDEEVA, "faddeeva.txt").unwrap();
}

/// `wofz` where its value or its argument is not finite (roadmap 1.9.1280, Neon's issue
/// #1816): on the negative imaginary axis and off it past the overflow of e^(−z²), each part
/// infinite or finite on its own, at infinity and at NaN. The output is `SciPy` 1.18.1's, signs
/// of zero included; the one finite part is held to 1e-12 of `SciPy`'s.
#[test]
fn faddeeva_function_overflows_and_ends_as_scipy_s_does() -> std::io::Result<()> {
    super::examples::prints(
        "special-faddeeva-ends",
        "\
from math import inf, nan
from special import wofz


def main() -> None:
    for x in [0.0, -0.0, 1.0, -1.0, inf, -inf, nan]:
        w = wofz(complex(x, -30.0))
        print(w, wofz(complex(x, inf)), wofz(complex(x, nan)), wofz(complex(x, -inf)))
    print(wofz(complex(0.0, -26.7)), wofz(complex(0.0, -1.0e200)), wofz(complex(1.0, -1.0e200)))
    part = wofz(complex(0.5, -26.7))
    print(abs(part.real / 2.2148888514909026e+307 - 1.0) < 1.0e-12, part.imag)
    print(wofz(complex(inf, 1.0)), wofz(complex(-inf, 1.0)), wofz(complex(1.0e200, -26.0)).imag)
",
        "(inf+0j) 0j (nan+0j) (inf+0j)\n\
         (inf-0j) -0j (nan-0j) (inf-0j)\n\
         (-inf-infj) 0j (nan+nanj) (nan+nanj)\n\
         (-inf+infj) 0j (nan+nanj) (nan+nanj)\n\
         0j 0j (nan+nanj) (nan+nanj)\n\
         -0j 0j (nan+nanj) (nan+nanj)\n\
         (nan+nanj) (nan+nanj) (nan+nanj) (nan+nanj)\n\
         (inf+0j) (inf+0j) (inf-infj)\n\
         True inf\n\
         0j -0j 5.641895835477563e-201\n",
    )
}
