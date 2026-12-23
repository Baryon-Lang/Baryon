//! `special` at the extreme arguments the pre-tag re-scan found wrong (findings P27 to P34,
//! roadmap 1.9.235 to 1.9.242): NaN, ∞ or 0 where the value is finite, panics in a debug
//! build, and calls that took minutes. Each true value is mpmath's at 40 digits; each test
//! fails without its fix.

use super::special_sweep::matches;
use std::io;

/// The error function's family past 1.35e154, where x² overflowed into 0 · ∞ (roadmap
/// 1.9.235).
#[test]
fn error_functions_past_a_squared_overflow() -> io::Result<()> {
    let program = "\
from special import erfc, log_ndtr, ndtr, owens_t


def main():
    print(erfc(1.4e154))
    print(erfc(1e300))
    print(ndtr(-1e200))
    print(log_ndtr(-1e200))
    print(log_ndtr(1e200))
    print(owens_t(1.4e154, 0.5))
";
    let zero = (0.0, 0.0);
    let expected = [zero, zero, zero, (f64::NEG_INFINITY, 0.0), zero, zero];
    matches("special-rescan-error", program, &expected)
}

/// `jn` and `kn` at a whole order past 2²⁴ (roadmap 1.9.236), which stepped through every
/// order for up to hours and panicked negating the least `int`; `struve`, `hyperu` and
/// `smirnov` at huge arguments (roadmap 1.9.237), which panicked or took minutes.
#[test]
fn huge_orders_return_at_once() -> io::Result<()> {
    let program = "\
from special import hyperu, jn, kn, modstruve, smirnov, struve


def main():
    print(jn(1000000000000, 2.0))
    print(jn(-9223372036854775807 - 1, 2.0))
    print(kn(-9223372036854775807 - 1, 2.0))
    print(struve(-9.3e18, 0.5))
    print(modstruve(-1e19, 0.5))
    print(hyperu(2.5, 1e300, 0.3))
    print(hyperu(1.7976931348623157e308, -1.5, 30.0))
    print(smirnov(2147483648.5, 0.5))
";
    let zero = (0.0, 0.0);
    let nan = (f64::NAN, 0.0);
    let expected = [zero, zero, (f64::INFINITY, 0.0), zero, zero, nan, nan, zero];
    matches("special-rescan-orders", program, &expected)
}

/// `roots_gegenbauer`'s weights past α = 171 (roadmap 1.9.238), whose total subtracted two
/// large log-gammas, and `polygamma` and Hurwitz `zeta` at a huge argument (roadmap 1.9.240),
/// whose integral term went subnormal before it was scaled up.
#[test]
fn weights_and_polygamma_at_huge_arguments() -> io::Result<()> {
    let program = "\
from special import polygamma, roots_gegenbauer, zeta


def main():
    nodes, weights = roots_gegenbauer(3, 1e10)
    print(weights.sum())
    print(polygamma(1, 1e200))
    print(polygamma(3, 1e100))
    print(zeta(2.0, 1e160))
";
    matches(
        "special-rescan-weights",
        program,
        &[
            (1.772_453_850_883_360_4e-5, 1e-14),
            (1e-200, 1e-15),
            (2e-300, 1e-15),
            (1e-160, 1e-15),
        ],
    )
}

/// The Bessel functions at a tiny x, where the second kind overflowed and the first came out
/// as 0 · ∞ (roadmap 1.9.239), and at a subnormal order, which Temme's terms divided by
/// (roadmap 1.9.241).
#[test]
fn bessel_functions_at_tiny_arguments() -> io::Result<()> {
    let program = "\
from special import iv, jv, kn, kv, spherical_jn, yv


def main():
    print(jv(1.5, 1e-206))
    print(jv(3.0, 1e-300))
    print(iv(1.5, 1e-150))
    print(spherical_jn(3, 1e-200))
    print(kv(5e-324, 0.5))
    print(yv(5e-324, 0.5))
    print(kn(1, 5e-324))
    print(kv(0.5, 5e-324))
    print(yv(0.5, 5e-324))
";
    matches(
        "special-rescan-bessel-tiny",
        program,
        &[
            (2.659_615_202_676_22e-310, 1e-10),
            (0.0, 0.0),
            (2.659_615_202_676_22e-226, 1e-14),
            (0.0, 0.0),
            (0.924_419_071_227_665_9, 1e-15),
            (-0.444_518_733_506_706_56, 1e-15),
            (f64::INFINITY, 0.0),
            (5.638_552_261_264_71e161, 1e-14),
            (-3.589_613_857_049_05e161, 1e-14),
        ],
    )
}

/// Values at the far end of the `f64` range (roadmap 1.9.242): a doubled argument that
/// overflowed, a recurrence that went on to ∞ − ∞, a continued fraction that stopped short,
/// a Carlson integral whose products overflowed, and the edges of `hyperu`, `poch`, `erfcx`,
/// `ellipeinc` and `chdtri`.
#[test]
fn values_at_the_ends_of_the_range() -> io::Result<()> {
    let program = "\
from math import inf
from special import ber, bei, chdtri, ellipeinc, elliprg, elliprj, erfcx, eval_gegenbauer
from special import eval_jacobi, eval_laguerre, eval_legendre, hyperu, i0, i0e, j0, kei, poch


def main():
    print(i0(8e307))
    print(i0e(4e307))
    print(j0(8e307))
    print(elliprg(0.5, 1e307, 30.0))
    print(elliprg(1e-310, 0.0, 0.3))
    print(elliprj(2.5, 0.0, 0.3, 1e206))
    print(eval_legendre(5, 1e300))
    print(eval_laguerre(5, -1e300))
    print(eval_gegenbauer(1000, 0.5, -1.5))
    print(eval_jacobi(2, 1e77, 1.0, 10.0))
    print(ber(1e10))
    print(bei(1e10))
    print(kei(1e19))
    print(hyperu(0.5, -1.5, 1e-310))
    print(poch(-2.5, -1.5))
    print(erfcx(1.7976931348623157e308))
    print(ellipeinc(5e-324, 0.5))
    print(chdtri(inf, 0.5))
";
    let infinity = (f64::INFINITY, 0.0);
    matches(
        "special-rescan-ends",
        program,
        &[
            infinity,
            (6.307_831_305_050_401e-155, 1e-14),
            (-6.655_978_889_084_617e-155, 1e-13),
            (1.581_138_830_084_189_7e153, 1e-14),
            (0.273_861_278_752_583_05, 1e-15),
            (4.729_442_998_576_524e-206, 1e-14),
            infinity,
            infinity,
            infinity,
            (1.5125e155, 1e-14),
            infinity,
            infinity,
            (0.0, 0.0),
            (0.664_670_194_089_568_5, 1e-14),
            infinity,
            (3.138_408_733_985_445e-309, 1e-12),
            (5e-324, 0.0),
            (f64::NAN, 0.0),
        ],
    )
}

/// `smirnov` and `smirnovi` at a sample of 10⁸ and up: the sum took one term per j, about 1.5
/// seconds at n = 10⁸ and minutes near 10¹⁰, past which it was NaN, and `smirnovi` calls it
/// dozens of times. The middle of the sum is now an integral with Gregory's end corrections.
/// The true values at n = 10⁸ and 2 × 10⁷ are the term-by-term sum's; at 10¹² Smirnov's form
/// exp(−2nd²)(1 − 2d/3), whose next term is near 1/n, gives d.
#[test]
fn smirnov_at_a_huge_sample() -> io::Result<()> {
    let program = "\
from special import smirnov, smirnovi


def main():
    print(smirnov(1e8, 1e-4))
    print(smirnov(1e8, 2e-5))
    print(smirnov(20000000.0, 0.0003))
    print(smirnov(1e15, smirnovi(1e15, 0.3)))
    print(smirnovi(1e12, 0.5))
";
    matches(
        "special-rescan-smirnov-huge",
        program,
        &[
            (0.135_326_261_185_117_95, 1e-14),
            (0.923_104_038_408_296_2, 1e-14),
            (0.027_318_257_374_933_024, 1e-14),
            (0.3, 1e-14),
            (5.887_048_445_910_616e-7, 1e-12),
        ],
    )
}

/// `elliprj` with its largest argument past 1e205, or a principal value past 1e100 (roadmap
/// 1.9.244): the closing mean^(3/2) overflowed and gave NaN. The true values are mpmath's at
/// 120 digits, and for the principal values, which mpmath does not give, `R_J(1, 2, 3, −4)`
/// scaled by λ^(−3/2).
#[test]
fn elliprj_at_a_huge_or_tiny_scale() -> io::Result<()> {
    let program = "\
from special import elliprj


def main():
    print(elliprj(1e210, 0.5, 0.5, 1e19))
    print(elliprj(1e300, 0.5, 0.5, 1e100))
    print(elliprj(1e-200, 2e-200, 3e-200, 4e-200))
    print(elliprj(1e150, 2e150, 3e150, -4e150))
    print(elliprj(1e-150, 2e-150, 3e-150, -4e-150))
";
    matches(
        "special-rescan-elliprj-scale",
        program,
        &[
            (6.666_339_592_117_022e-123, 1e-14),
            (3.464_274_847_199_468e-248, 1e-14),
            (2.398_480_997_495_677_6e299, 1e-14),
            (-2.378_676_947_299_816e-226, 1e-14),
            (-2.378_676_947_299_816e224, 1e-14),
        ],
    )
}

/// The spherical Bessel functions of order 0 below 8.7e-309, where √(π/(2x)) overflows (roadmap
/// 1.9.1407, issue #2055): j₀ and i₀ gave ∞, and y₀ gave −∞ where it is finite.
#[test]
fn spherical_bessel_functions_at_a_subnormal_x() -> io::Result<()> {
    let program = "\
from special import spherical_in, spherical_jn, spherical_yn


def main():
    print(spherical_jn(0, 5e-324))
    print(spherical_jn(0, -1e-309))
    print(spherical_in(0, 5e-324))
    print(spherical_in(0, 1e-309))
    print(spherical_jn(1, 6e-309))
    print(spherical_yn(0, 6e-309))
    print(spherical_yn(0, 1e-309))
";
    let one = (1.0, 0.0);
    let expected = [
        one,
        one,
        one,
        one,
        (2e-309, 1e-15),
        (-1.666_666_666_666_666_4e308, 1e-15),
        (f64::NEG_INFINITY, 0.0),
    ];
    matches("special-rescan-spherical", program, &expected)
}

/// The spheroidal eigenvalue at m = n = c = 0 is exactly 0, and gave 2e-300, the stand-in for a
/// pivot of 0 (roadmap 1.9.1416, issue #2064). One that is as small and not 0 is kept.
#[test]
fn a_spheroidal_eigenvalue_of_zero_is_zero() -> io::Result<()> {
    let program = "\
from special import obl_cv, pro_cv


def main():
    print(pro_cv(0.0, 0.0, 0.0))
    print(obl_cv(0.0, 0.0, 0.0))
    print(pro_cv(0.0, 0.0, 1e-150))
";
    let zero = (0.0, 0.0);
    let expected = [zero, zero, (1.0e-300 / 3.0, 1e-14)];
    matches("special-rescan-spheroidal-zero", program, &expected)
}
