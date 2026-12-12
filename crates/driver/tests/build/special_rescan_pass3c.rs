//! `special` at the third pre-tag re-scan's findings P49, P56 and P60 (roadmap 1.9.287, 1.9.294
//! and 1.9.298) and at a `binom` overflow found while sweeping their fixes (roadmap 1.9.304).
//! Each true value is mpmath's at 60 digits or more; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// `betainc` with both shapes large, near the mean (roadmap 1.9.287, issue #995). The
/// continued fraction's prefix lost about 1e-16 times a shape, 3.7e-8 at shapes of 2.1e12
/// and 1e15; the expansion in the distance from the mean keeps every digit from shapes of 100.
#[test]
fn incomplete_beta_near_the_mean_of_large_shapes() -> io::Result<()> {
    let program = "\
from special import betainc, betaincc


def main():
    print(betainc(2.1e6, 1e9, 0.0020966104509836042))
    print(betainc(2.1e9, 1e12, 0.002095631218841323))
    print(betainc(2.1e12, 1e15, 0.002095600252802046))
    print(betainc(1e13, 1e15, 0.009900992279810608))
    print(betainc(3e8, 1e14, 3.000112243037936e-06))
    print(betainc(1e6, 1e13, 1.0029998995500101e-07))
    print(betainc(1e7, 1e12, 1e7 / (1e7 + 1e12)))
    print(betainc(1e10, 1e15, 1e10 / (1e10 + 1e15)))
    print(betainc(150.0, 250.0, 0.37))
    print(betaincc(150.0, 250.0, 0.38))
    print(betainc(5000.0, 5000.0, 0.497))
";
    matches(
        "special-rescan3-incomplete-beta-near-the-mean-of-large-shapes",
        program,
        &[
            (0.758_072_868_853_768_8, 1e-13),
            (0.758_037_502_506_867, 1e-13),
            (0.758_036_384_256_068_6, 1e-13),
            (0.758_036_364_266_099_6, 1e-13),
            (0.758_039_412_560_322_4, 1e-13),
            (0.998_638_259_355_565_4, 1e-13),
            (0.500_042_051_578_039_6, 1e-13),
            (0.500_001_329_790_668_5, 1e-13),
            (0.421_448_217_929_952_7, 1e-14),
            (0.415_010_045_511_099_5, 1e-14),
            (0.274_256_316_647_886_66, 1e-14),
        ],
    )
}

/// The derivative of `pbdv` at an order next to 0 and a negative x (roadmap 1.9.294, issue
/// #1003). D_{v+1} was taken at the rounded v + 1, and its terms in proportion to v lost the
/// digits the rounding dropped: 2.6e-6 off at v = 1e-12. Where `D_v` overflows far below 0, the
/// derivative is the infinity of the other sign, not NaN.
#[test]
fn pbdv_derivative_at_an_order_next_to_zero() -> io::Result<()> {
    let program = "\
from special import pbdv


def main():
    print(pbdv(1e-9, -8.571480712542048)[1])
    print(pbdv(1e-12, -8.571480712542048)[1])
    print(pbdv(1e-16, -8.571480712542048)[1])
    print(pbdv(1e-9, -40.0)[1])
    print(pbdv(1e-12, -40.0)[1])
    print(pbdv(1.5812693690964584e-12, -5.567774463310634e-12)[1])
    print(pbdv(1e-5, -60.0)[1])
";
    matches(
        "special-rescan3-pbdv-derivative-at-an-order-next-to-zero",
        program,
        &[
            (0.117_160_056_170_860_13, 1e-13),
            (0.000_117_205_206_399_197_08, 1e-13),
            (5.691_110_462_826_797e-8, 1e-13),
            (6.540_043_970_243_98e164, 1e-12),
            (6.540_043_998_118_584e161, 1e-12),
            (4.765_714_486_854_06e-12, 1e-13),
            (f64::INFINITY, 0.0),
        ],
    )
}

/// `jvp` and `ivp` at an order next to a whole number and a derivative order from 15
/// (roadmap 1.9.298, issue #1007). The sum's orders v − n + 2k rounded a small v away, and the
/// reflection of a negative order multiplies the sine of that rounding by Y or K, 1e30 times J
/// here: no digit was right at v = 1e-15 and n = 31.
#[test]
fn bessel_derivatives_at_an_order_next_to_a_whole_number() -> io::Result<()> {
    let program = "\
from special import ivp, jvp


def main():
    x = 2.851884782183584
    print(jvp(-3.2608651052551524e-12, x, 31))
    print(jvp(1e-15, x, 31))
    print(ivp(1e-15, x, 31))
    print(ivp(1e-9, x, 20))
    print(jvp(1.000000000001, x, 31))
    print(ivp(-1.999999999999, x, 20))
";
    matches(
        "special-rescan3-bessel-derivatives-at-an-order-next-to-a-whole-number",
        program,
        &[
            (-6_697_044.267_300_652, 1e-12),
            (2_053.809_555_206_399_6, 1e-12),
            (2_074.229_487_901_681, 1e-12),
            (1.340_728_506_143_060_5, 1e-12),
            (-97_351.824_717_058_03, 1e-12),
            (1.301_462_635_386_584_4, 1e-12),
        ],
    )
}

/// `binom(n, k)` at a whole k below 1,000 with n far below k (roadmap 1.9.304, issue #1020).
/// The product of the ratios (n − k + i)/i climbs to a central binomial coefficient on the
/// way, past the largest `f64` from k − n of about 1,026, so the result was ±∞.
#[test]
fn binom_with_n_far_below_a_whole_k() -> io::Result<()> {
    let program = "\
from special import binom


def main():
    print(binom(-112.5, 914.0))
    print(binom(-112.5, 999.0))
    print(binom(-300.5, 900.0))
    print(binom(-398.45248506514577, 683.0))
    print(binom(-112.5, 800.0))
    print(binom(60.0, 30.0))
";
    matches(
        "special-rescan3-binom-with-n-far-below-a-whole-k",
        program,
        &[
            (5.501_638_084_889_035e151, 1e-13),
            (-6.474_624_409_517_085e155, 1e-13),
            (1.536_930_338_388_895_4e291, 1e-13),
            (-1.163_664_503_360_991_7e307, 1e-13),
            (4.790_115_459_966_935e145, 1e-13),
            (1.182_645_815_648_614_2e17, 1e-15),
        ],
    )
}
