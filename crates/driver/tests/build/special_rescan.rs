//! `special` against mpmath at the arguments the pre-tag re-scan found wrong (findings P18 to
//! P26, roadmap 1.9.226 to 1.9.234): wrong values at arguments a program could
//! reasonably pass. Each true value is mpmath's at 40 digits, or `SciPy`'s where mpmath does not
//! converge (the incomplete gamma function at a shape past 1e10); each test fails without its
//! fix. The extreme-argument findings are in `special_rescan_ends`.

use super::special_sweep::matches;
use std::io;

/// `betainc` and the functions built on it at a huge shape beside a small one (roadmap
/// 1.9.226): above the mean the mirrored continued fraction cancelled, so `betainc(1, 1e16, x)`
/// was 1.6e-2 off and from 1e17 it was huge or negative; `stdtr` and `fdtr` followed.
#[test]
fn betainc_beside_a_huge_shape() -> io::Result<()> {
    let program = "\
from special import betainc, betaincc, betaincinv, bdtr, fdtr, stdtr


def main():
    print(betainc(1.0, 1e12, 2e-12))
    print(betainc(1.0, 1e16, 2e-16))
    print(betainc(3.0, 1e18, 1.5e-17))
    print(betaincc(3.0, 1e18, 1.5e-17))
    print(betainc(9.5, 1e18, 5e-18))
    print(fdtr(2.0, 1e18, 3.0))
    print(bdtr(0.0, 1e18, 2e-18))
    print(stdtr(1e18, -2.0))
    print(betaincinv(1.0, 1e21, 0.9))
";
    matches(
        "special-rescan-betainc",
        program,
        &[
            (0.864_664_716_763_658, 1e-14),
            (0.864_664_716_763_387_3, 1e-14),
            (0.999_960_691_551_815_6, 1e-14),
            (3.930_844_818_448_461e-5, 1e-13),
            (0.047_054_202_413_378_15, 1e-13),
            (0.950_212_931_632_136, 1e-14),
            (0.135_335_283_236_612_7, 1e-14),
            (0.022_750_131_948_179_21, 1e-13),
            (2.302_585_092_994_046e-21, 1e-14),
        ],
    )
}

/// `gammainc` and its followers at a shape past 1e10 near the mean (roadmap 1.9.227): the
/// series stopped after a million terms where it needs several √a, so `gammainc(1e12, 1e12)`
/// was 0.341 where it is 0.5000001; from 1e16 x < a + 1 could not tell the sides apart.
#[test]
fn gammainc_at_a_huge_shape() -> io::Result<()> {
    let program = "\
from special import gammainc, gammaincc, gammaincinv, pdtr


def main():
    print(gammainc(1e11, 1e11))
    print(gammainc(1e16, 1e16))
    print(gammaincc(1e12, 1e12))
    print(gammainc(1e17, 0.99999999e17))
    print(pdtr(1e12, 1e12))
    print(gammaincinv(1e12, 0.5))
";
    matches(
        "special-rescan-gammainc",
        program,
        &[
            (0.500_000_420_522_087, 1e-14),
            (0.500_000_001_329_807_6, 1e-14),
            (0.499_999_867_019_239_9, 1e-14),
            (7.827_011_035_001_748e-4, 1e-12),
            (0.500_000_265_961_520_3, 1e-14),
            (999_999_999_999.666_6, 1e-15),
        ],
    )
}

/// `beta`, `betaln` and `binom` with one huge argument and one negative non-whole one
/// (roadmap 1.9.228): two huge log-gammas were subtracted, so `beta(1e17, -1.5)` was 1.0, and
/// `binom(0.5, 1e16)` went through B of two huge arguments of opposite signs and was 0.
#[test]
fn beta_beside_a_negative_argument() -> io::Result<()> {
    let program = "\
from special import beta, betaln, binom


def main():
    print(beta(1e12, -1.5))
    print(beta(1e17, -1.5))
    print(betaln(1e16, -1.5))
    print(binom(1e15, -1.5))
    print(binom(0.5, 1e15))
    print(binom(0.5, 1e16))
    print(binom(-0.5, 1e12))
";
    matches(
        "special-rescan-beta",
        program,
        &[
            (2.363_271_801_202_923_6e18, 1e-14),
            (7.473_321_621_863_905e25, 1e-14),
            (56.122_089_247_233_577, 1e-15),
            (-8.920_620_580_763_84e-24, 1e-14),
            (-8.920_620_580_763_859e-24, 1e-14),
            (-2.820_947_917_738_781_5e-25, 1e-14),
            (5.641_895_835_476_857e-7, 1e-14),
        ],
    )
}

/// `rgamma` above 709.78 (roadmap 1.9.230), where eˣ overflowed and the quotient was ∞/∞, and
/// `zeta` below −405.4 (roadmap 1.9.232), where (2π)ˣ underflowed and the value, past the
/// largest `f64`, came out as 0.
#[test]
fn rgamma_and_zeta_past_their_range() -> io::Result<()> {
    let program = "\
from special import rgamma, zeta, zetac


def main():
    print(rgamma(709.8))
    print(rgamma(1e300))
    print(rgamma(170.0))
    print(zeta(-405.5))
    print(zeta(-406.5))
    print(zeta(-1000000000.5))
    print(zetac(-405.5))
    print(zeta(-259.5))
";
    matches(
        "special-rescan-rgamma-zeta",
        program,
        &[
            (0.0, 0.0),
            (0.0, 0.0),
            (2.342_431_645_246_01e-305, 1e-14),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (3.982_766_118_112_322e307, 1e-13),
        ],
    )
}

/// The hypergeometric series at a large negative lower parameter (roadmap 1.9.231): they took
/// 3,000, 5,000 and 20,000 terms at most, and accepted a sum only once the index passed −b, so
/// from there they gave ∞ or NaN.
#[test]
fn hypergeometric_series_past_a_negative_parameter() -> io::Result<()> {
    let program = "\
from special import hyp0f1, hyp1f1, hyp2f1


def main():
    print(hyp0f1(-3000.5, 0.5))
    print(hyp0f1(-5000.5, -2.0))
    print(hyp1f1(0.5, -5000.5, 30.0))
    print(hyp1f1(2.5, -100000.5, 0.3))
    print(hyp2f1(0.5, 1.0, -20000.5, 0.3))
";
    matches(
        "special-rescan-hypergeometric",
        program,
        &[
            (0.999_833_374_994_599_6, 1e-14),
            (1.000_400_040_014_671_3, 1e-14),
            (0.997_013_732_802_634, 1e-14),
            (0.999_992_500_076_874_7, 1e-14),
            (0.999_992_500_356_239, 1e-14),
        ],
    )
}

/// `hyp0f1(b, x)` with b within 1e-4 of 0 and x near −b (roadmap 1.9.234): the Bessel form's
/// order b − 1 rounded away the low digits of b, so `hyp0f1(1e-12, -9e-13)` was 2e-5 off.
#[test]
fn hyp0f1_near_a_tiny_parameter() -> io::Result<()> {
    let program = "\
from special import hyp0f1


def main():
    print(hyp0f1(1e-6, -9e-7))
    print(hyp0f1(1e-10, -9e-11))
    print(hyp0f1(1e-12, -9e-13))
    print(hyp0f1(1e-12, -1.1e-12))
";
    matches(
        "special-rescan-hyp0f1",
        program,
        &[
            (0.100_000_404_999_534_25, 1e-14),
            (0.100_000_000_040_500_04, 1e-14),
            (0.100_000_000_000_404_98, 1e-14),
            (-0.099_999_999_999_394_98, 1e-14),
        ],
    )
}

/// `obl_rad2` at c from about 50 to 400 below ξ = 1 (roadmap 1.9.233): the Bessel series of the
/// second kind was summed at ξ itself, where its terms fall until the last coefficient kept and
/// so looked settled, and `obl_rad2(1, 2, 250, 0.5)` was −7.4e72 where it is 7.8e-5. The true
/// values are this module's own, carried inward by the radial equation from ξ = 3, where the
/// series converges; they meet the Wronskian to 1e-15.
#[test]
fn obl_rad2_inside_one_at_a_large_c() -> io::Result<()> {
    let program = "\
from special import obl_rad2


def main():
    print(obl_rad2(0.0, 7.0, 129.76713800446586, 0.02323533765779658)[0])
    print(obl_rad2(10.0, 19.0, 200.0, 0.5)[0])
    print(obl_rad2(1.0, 2.0, 250.0, 0.5)[0])
";
    matches(
        "special-rescan-obl-rad2",
        program,
        &[
            (0.007_589_779_855_751_547, 1e-10),
            (0.004_647_347_978_099_539, 1e-10),
            (7.830_575_561_835_886e-5, 1e-10),
        ],
    )
}

/// `hyp0f1(b, x)` at a huge negative x (roadmap 1.9.245): the rounding δ of 2√|x| was put back by
/// the step J + δ J′, and past |x| = 10¹⁵ δ is not small, so `hyp0f1(0.5, -1e34)`, which is
/// cos(2√|x|), was 5.05 and at −1e300 it was 9e133. True values are mpmath's at 400 digits.
#[test]
fn hyp0f1_at_a_huge_negative_x() -> io::Result<()> {
    let program = "\
from special import hyp0f1


def main():
    print(hyp0f1(0.5, -1e20))
    print(hyp0f1(0.5, -1e34))
    print(hyp0f1(2.5, -1e34))
    print(hyp0f1(1.5, -1e40))
";
    matches(
        "special-rescan-hyp0f1-far",
        program,
        &[
            (0.524_675_751_006_750_8, 1e-14),
            (-0.233_931_969_826_624_6, 1e-14),
            (1.754_489_773_699_684_6e-35, 1e-14),
            (4.970_717_090_880_180_6e-21, 1e-13),
        ],
    )
}

/// `polygamma(n, x)` of an even order at a negative half number (roadmap 1.9.246): ζ(n + 1, x)
/// there sums terms of both signs near 2ⁿ⁺¹ to a value up to 10⁴⁰ times smaller, so
/// `polygamma(4, -1000.5)` was 0.7% off, and `polygamma(20, -126.5)` 10³³ times too large. True
/// values are mpmath's at 150 digits (at 60 it is itself wrong at `polygamma(20, -355.5)`).
#[test]
fn polygamma_at_a_negative_half_number() -> io::Result<()> {
    let program = "\
from special import polygamma


def main():
    print(polygamma(4, -1000.5))
    print(polygamma(2, -27231.5))
    print(polygamma(20, -126.5))
    print(polygamma(4, -1000.5000001))
    print(polygamma(3, -2.25))
";
    matches(
        "special-rescan-polygamma-reflected",
        program,
        &[
            (-5.976_054_910_111_020e-12, 1e-14),
            (-1.348_468_863_852_416_6e-9, 1e-14),
            (-1.019_880_215_452_565_5e-25, 1e-14),
            (-0.001_538_222_187_186_306_4, 1e-14),
            (1_558.455_023_188_714_3, 1e-14),
        ],
    )
}
