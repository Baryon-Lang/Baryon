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
