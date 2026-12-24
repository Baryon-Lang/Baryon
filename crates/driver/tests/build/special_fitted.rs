//! `special` where the fitted formulas and faster methods of roadmap 3.18.37 to 3.18.43 meet:
//! on both sides of each point where one takes over from the next, against mpmath's value at 60
//! digits. The recorded cases of `fixtures/special` fall on such points only by chance.

use super::special_sweep::matches;
use std::io;

/// `zeta` on both sides of each point where one fitted polynomial takes over from the next,
/// beside its pole, and below 0, where its reflection uses them (roadmap 3.18.37).
#[test]
fn zeta_where_its_polynomials_meet() -> io::Result<()> {
    let program = "\
from special import zeta


def main():
    print(zeta(0.01))
    print(zeta(0.02))
    print(zeta(0.9999999))
    print(zeta(1.0000001))
    print(zeta(4.999999))
    print(zeta(5.0))
    print(zeta(11.99999))
    print(zeta(12.0))
    print(zeta(23.99999))
    print(zeta(24.0))
    print(zeta(53.99999))
    print(zeta(54.0))
    print(zeta(-0.5))
    print(zeta(-3.3))
    print(zeta(-20.7))
";
    matches(
        "special-fitted-zeta",
        program,
        &[
            (-0.509_290_714_039_839_9, 5e-15),
            (-0.518_788_211_482_831_3, 5e-15),
            (-9_999_999.428_047_901, 5e-15),
            (10_000_000.571_377, 5e-15),
            (1.036_927_783_717_162_2, 5e-15),
            (1.036_927_755_143_37, 5e-15),
            (1.000_246_088_267_142_5, 5e-15),
            (1.000_246_086_553_308, 5e-15),
            (1.000_000_059_608_602_3, 5e-15),
            (1.000_000_059_608_189, 5e-15),
            (1.0, 5e-15),
            (1.0, 5e-15),
            (-0.207_886_224_977_354_57, 5e-15),
            (0.006_208_678_127_736_984, 5e-15),
            (-173.748_705_614_847_04, 5e-15),
        ],
    )
}
