//! `special` at the arguments the second pre-tag re-scan found wrong (findings P35 to P46,
//! roadmap 1.9.259 to 1.9.271). Each true value is mpmath's at 300 digits or more; each test
//! fails without its fix.

use super::special_sweep::matches;
use std::io;

/// `elliprj` with arguments of mixed scale (roadmap 1.9.267). A `p` below −2.6e220 gave NaN;
/// scaling by 4^∓200 under- or overflowed an argument (NaN, ∞), or left a duplication loop
/// comparing infinities (no return); arguments more than 2^1000 apart could not be scaled at
/// all. The principal values come from Carlson's formula with mpmath's positive-`p` pieces.
#[test]
fn elliprj_at_mixed_scales() -> io::Result<()> {
    let program = "\
from special import elliprj


def main():
    print(elliprj(1.0, 2.0, 3.0, -1e300))
    print(elliprj(1e101, 2.0, 3.0, 1e-250))
    print(elliprj(1e221, 0.0, 3.0, -1e50))
    print(elliprj(1e300, 1.0, 2.5, -1.5))
    print(elliprj(8.046592573543756e-272, 3.5320181710354908e174, 1.923838193445891e-198, \
6.470034843391582e-48))
    print(elliprj(2.723563401362464e-131, 7.804458508409197e-68, 8.479452885802473e255, \
1.2078762505928798e-291))
    print(elliprj(1e300, 1e-150, 1e-90, 1e-300))
    print(elliprj(1e-50, 1e300, 1e50, -1e-250))
    print(elliprj(1e250, 1e-300, 0.0, -1.0))
    print(elliprj(1e-150, 1e300, 1e221, -1e-150))
    print(elliprj(1e-300, 2e-300, 3e-300, -1e-50))
";
    matches(
        "special-rescan2-elliprj",
        program,
        &[
            (-2.180_837_806_406_724_3e-300, 1e-14),
            (1.116_449_214_738_804_1e-48, 1e-14),
            (-5.474_706_009_023_03e-159, 1e-14),
            (2.434_699_291_909_795_2e-152, 1e-14),
            (4.292_754_894_391_298e-38, 1e-14),
            (4.140_834_221_915_478e-27, 1e-14),
            (5.201_610_874_653_401e-28, 1e-14),
            (6.928_549_694_398_935e-148, 1e-14),
            (-1.038_242_733_389_000_4e-122, 1e-14),
            (5.912_433_762_445_573e-186, 1e-14),
            (-2.180_837_806_406_724_3e200, 1e-14),
        ],
    )
}

/// `ber`, `bei`, `berp` and `beip` overflow with the signs of cos and sin of x/√2 ∓ π/8 at any
/// x (roadmap 1.9.269). From about 7e15 the phase, carried as two `f64`s, no longer gave the
/// cosine's sign, so `ber(1e18)` was +∞; it is now reduced exactly. Signs from mpmath at 800
/// digits.
#[test]
fn kelvin_overflow_signs_at_huge_x() -> io::Result<()> {
    let program = "\
from special import bei, beip, ber, berp


def main():
    for x in [7e15, 1e18, 1e19, 1e300, 1.7976931348623157e308]:
        print(ber(x))
        print(bei(x))
        print(berp(x))
        print(beip(x))
";
    let up = (f64::INFINITY, 0.0);
    let down = (f64::NEG_INFINITY, 0.0);
    matches(
        "special-rescan2-kelvin",
        program,
        &[
            down, down, up, down, // 7e15
            down, down, up, down, // 1e18
            up, down, up, up, // 1e19
            up, down, up, down, // 1e300
            up, down, up, up, // the largest f64
        ],
    )
}

/// `hyp2f1` at c non-whole and far below 0 with x past ½ (roadmap 1.9.259): the terms fall far
/// below the smallest `f64` and grow back past the first ones, and the series gave the first
/// terms alone, about 1, or NaN. True values from mpmath at 200 + 1.3 |c| digits, and for c
/// near −10⁶ from the series summed directly at 90 digits.
#[test]
fn hyp2f1_where_late_terms_regrow() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(1.0, 2.0, -779.5, 0.55))
    print(hyp2f1(0.4, 0.5, -1500.5, 0.55))
    print(hyp2f1(-3.6249812664012637, -0.8342386554811849, -3000.3, 0.55))
    print(hyp2f1(1.0, 2.0, -1500.5, 0.64))
    print(hyp2f1(1.0, 2.0, -779.5, 0.8))
    print(hyp2f1(0.5, -0.5169958830995195, -1772769.999, 0.5))
    print(hyp2f1(2.0, 3.0, -1000000.5, 0.5))
    print(hyp2f1(1.0, -0.5, -207418.25, 0.5983334715274622))
";
    matches(
        "special-rescan2-hyp2f1",
        program,
        &[
            (9.925_191_238_513_503e74, 1e-13),
            (-2.548_100_555_213_803_5e130, 1e-13),
            (1.153_442_508_234_958_6e241, 1e-13),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (0.999_965_356_956_120_4, 1e-13),
            (-2.513_301_768_997_770_2e25, 1e-13),
            (f64::INFINITY, 0.0),
        ],
    )
}

/// `hyperu` at a small x with a and b from 1 (roadmap 1.9.260): the quadrature's peak, near
/// (b − 1)/x, was too far out for its nodes, which lost digits from x = 1e-12 and gave ∞ from
/// 1e-16; at a subnormal x its position overflowed and panicked. True values from mpmath at
/// 90 digits; the last three overflow.
#[test]
fn hyperu_at_a_small_x() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(2.0, 1.0, 1e-12))
    print(hyperu(2.0, 1.0, 1e-16))
    print(hyperu(2.0, 1.0, 1e-30))
    print(hyperu(2.0, 1.0, 1e-50))
    print(hyperu(14.0, 1.0, 1e-15))
    print(hyperu(2.0, 1.5, 1e-17))
    print(hyperu(2.0, 2.0, 1e-16))
    print(hyperu(2.0, 1.0000001, 1e-30))
    print(hyperu(23.368265473807096, 24.5, 2.95427e-319))
    print(hyperu(0.44942039768918873, 4.463518354852023, 1.405977150294e-312))
    print(hyperu(0.5, 11.5, 1e-300))
";
    let infinity = (f64::INFINITY, 0.0);
    matches(
        "special-rescan2-hyperu",
        program,
        &[
            (26.053_805_451_082_123, 1e-14),
            (35.264_145_823_003_204, 1e-14),
            (67.500_337_124_919_84, 1e-14),
            (113.552_038_984_800_75, 1e-14),
            (4.943_202_851_494_547e-9, 1e-14),
            (560_499_117.639_792_9, 1e-14),
            (9_999_999_999_999_964.0, 1e-14),
            (67.500_571_722_512_25, 1e-14),
            infinity,
            infinity,
            infinity,
        ],
    )
}

/// `betainc` and its followers with one shape from 1e6 and the other from 10 to 2e-3 times it
/// (roadmap 1.9.261): the continued fraction of the mirrored shapes cancelled, and the prefix
/// rounded r and s near 1, 2e-11 to 0.2 off. True values from mpmath at 60 digits.
#[test]
fn betainc_with_one_huge_shape() -> io::Result<()> {
    let program = "\
from special import bdtr, betainc, fdtrc


def main():
    print(betainc(12.144764414168684, 346294251459065.8, 5.489732686470967e-14))
    print(fdtrc(52.36384746803024, 3064012087593518.0, 1.1122800367267547))
    print(bdtr(14.0, 960326724560991.0, 1.8489648120503116e-14))
";
    matches(
        "special-rescan2-betainc",
        program,
        &[
            (0.962_418_696_756_159_4, 1e-14),
            (0.267_978_350_407_515_6, 1e-14),
            (0.224_481_169_989_144_8, 1e-14),
        ],
    )
}

/// `binom` at a non-whole k (roadmap 1.9.262): NaN where n − k + 1 is a pole (true 0), and
/// through B(n − k + 1, k + 1), with both arguments huge and of opposite signs, digits lost
/// from k = 1e4, 4.5 times off at 2³¹ + ½, and NaN for a negative n at k past 1e14. True
/// values from mpmath at 80 digits.
#[test]
fn binom_at_a_non_whole_k() -> io::Result<()> {
    let program = "\
from special import binom


def main():
    print(binom(0.25, 3.25))
    print(binom(2.5, 100.5))
    print(binom(10.0, 10000.5))
    print(binom(10.0, 1000000.5))
    print(binom(10.0, 2147483648.5))
    print(binom(10.0, -2147483649.5))
    print(binom(10.0, 1000000000000.5))
    print(binom(2.5, 2147483648.25))
    print(binom(-4.999, 489571346816573.75))
    print(binom(-15.001, 46394821246022.92))
    print(binom(-6.1, 625915122743970.9))
    print(binom(-1.25, 1101040144799781.4))
";
    let zero = (0.0, 0.0);
    matches(
        "special-rescan2-binom",
        program,
        &[
            zero,
            zero,
            (1.160_816_682_271_075_7e-38, 1e-13),
            (1.155_140_093_195_363e-60, 1e-13),
            (2.578_603_980_749_905e-97, 1e-13),
            (-2.578_603_835_458_427e-97, 1e-13),
            (1.155_082_915_040_916_1e-126, 1e-13),
            (-1.629_884_422_555_391_2e-33, 1e-13),
            (5.232_544_171_932_564e59, 1e-13),
            (1.930_224_917_214_208e182, 1e-13),
            (5.166_796_082_936_768_5e72, 1e-13),
            (-8_303.478_175_712_957, 1e-13),
        ],
    )
}
