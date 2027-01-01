//! `special` at orders and parameters where a function had no value, or a wrong one, before
//! roadmap 3.18.21, 3.18.23 and 3.18.25 (issue #3951). The true values are Arb's, at 90 digits or
//! more, and for the Bessel functions the expansions of DLMF 10.20 and 10.41 at 50 digits or more;
//! each test fails without its change.

use super::special_sweep::matches;
use std::io;

/// Parabolic cylinder functions from order −4,224 to 5,471, all NaN before. One rounding of the
/// arguments of the largest orders moves the value by 1e-12 and more.
#[test]
fn parabolic_cylinder_functions_of_large_order() -> io::Result<()> {
    let program = "\
from special import pbdv, pbvv


def main():
    print(pbdv(-427.0804458724581, -61.36051140175499)[0])
    print(pbdv(-677.4889484149603, -69.50590881684846)[1])
    print(pbdv(675.0, 124.06258591938663)[1])
    print(pbvv(-200.0, 3.0)[0])
    print(pbvv(336.5257306520254, -88.10059082728449)[1])
    print(pbvv(5470.827895536176, -357.04011675781635)[1])
    print(pbdv(-4223.500193801125, -183.79622685933617)[0])
    print(pbdv(-300.5, 2000.0)[0])
    print(pbvv(300.5, 2000.0)[0])
";
    matches(
        "special-large-parabolic",
        program,
        &[
            (2.391_378_654_744_538e243, 1e-12),
            (-1.592_507_473_615_579e168, 1e-12),
            (-1.326_466_810_562_654e-263, 1e-12),
            (5.136_592_450_433_947e203, 1e-13),
            (-9.908_777_849_388_192e189, 1e-12),
            (-1.261_647_772_555_160_6e-72, 5e-12),
            (3.644_454_213_381_126_6e-146, 5e-12),
            (0.0, 0.0),
            (f64::INFINITY, 0.0),
        ],
    )
}

/// `modstruve` at orders below −2,000, where the first term of its series is 0 in an `f64`: the
/// first was 0.
#[test]
fn modified_struve_function_of_large_negative_order() -> io::Result<()> {
    let program = "\
from special import modstruve


def main():
    print(modstruve(-5377.165014455659, 4831.784392368861))
    print(modstruve(-2500.0, 1825.0))
    print(modstruve(-2000.25, 1500.0))
";
    matches(
        "special-large-modstruve",
        program,
        &[
            (f64::INFINITY, 0.0),
            (5.200_228_921_397_621_4e125, 1e-12),
            (1.889_430_029_690_338_2e129, 1e-12),
        ],
    )
}

/// Angular spheroidal functions where their Legendre series cancels: the first was 3.5e15, the
/// second 1.37 and the fourth 54 times its value.
#[test]
fn spheroidal_angular_functions_where_they_are_small() -> io::Result<()> {
    let program = "\
from special import obl_ang1, pro_ang1


def main():
    print(obl_ang1(3.0, 6.0, 86.77322082981846, -0.41821850923327375)[0])
    print(obl_ang1(0.0, 2.0, 50.0, 0.1)[0])
    print(obl_ang1(1.0, 2.0, 40.0, 0.5)[1])
    print(pro_ang1(0.0, 0.0, 60.0, 0.95)[0])
    print(pro_ang1(3.0, 4.0, 100.0, -0.7)[1])
";
    matches(
        "special-large-spheroidal-angular",
        program,
        &[
            (1_237_616_504_294_227.8, 1e-13),
            (-27.461_433_890_148_612, 1e-13),
            (277_760_428.412_901_46, 1e-13),
            (2.664_760_402_689_520_2e-18, 1e-13),
            (-3.944_872_985_441_796_6e-9, 1e-13),
        ],
    )
}

/// Radial spheroidal functions past c = 20, where the sum that scaled them cancelled: the first was
/// 2e-9 off, and the other prolate ones NaN.
#[test]
fn spheroidal_radial_functions_of_large_c() -> io::Result<()> {
    let program = "\
from special import obl_rad1, obl_rad2, pro_rad1, pro_rad2


def main():
    print(pro_rad1(4.0, 8.0, 31.71467721776359, 7.692913607968672)[0])
    print(pro_rad1(0.0, 0.0, 45.0, 2.0)[1])
    print(pro_rad2(0.0, 0.0, 45.0, 2.0)[1])
    print(pro_rad1(12.0, 30.0, 300.0, 1.0001)[0])
    print(pro_rad2(2.0, 5.0, 150.0, 1.5)[1])
    print(obl_rad1(4.0, 10.0, 200.0, 0.0)[0])
    print(obl_rad2(3.0, 9.0, 120.0, 1.25)[1])
";
    matches(
        "special-large-spheroidal-radial",
        program,
        &[
            (-0.002_355_520_279_300_763, 1e-12),
            (-0.586_460_874_797_064_1, 1e-13),
            (0.199_894_119_288_515_55, 1e-13),
            (4.244_637_677_335_03e-7, 1e-12),
            (-0.839_736_028_387_124_5, 1e-13),
            (0.005_145_329_600_280_555, 1e-13),
            (-0.559_814_542_726_63, 1e-13),
        ],
    )
}

/// Bessel functions past order 2²⁴, NaN before. One rounding of x moves the value by about its
/// order times as much, except next to x = v for J and Y.
#[test]
fn bessel_functions_past_the_longest_recurrence() -> io::Result<()> {
    let program = "\
from special import iv, jn, jv, jvp, kn, kv, yv


def main():
    print(jv(2e7, 2e7))
    print(jn(20000001, 20000001.0))
    print(yv(2e7, 2e7))
    print(jvp(2e7, 2e7))
    print(jv(1e9, 1000002500.0))
    print(yv(1e12, 999999980000.0))
    print(kn(20000000, 13254868.0))
    print(iv(1e9, 662743419.0))
    print(kv(1e12, 662743419349.0))
";
    matches(
        "special-large-bessel",
        program,
        &[
            (0.001_647_894_250_540_985_5, 1e-13),
            (0.001_647_894_223_076_082_2, 1e-13),
            (-0.002_854_236_567_451_421, 1e-13),
            (5.576_078_540_903_421e-6, 1e-13),
            (-0.000_519_729_775_544_254_2, 1e-10),
            (-0.000_840_598_042_685_640_2, 1e-10),
            (0.000_515_511_716_609_896_7, 1e-7),
            (6.121_664_400_773_127_4e-6, 1e-5),
            (1.589_559_653_777_847e-6, 1e-3),
        ],
    )
}

/// `hyp0f1`, `hyp1f1`, `hyp2f1` and `hyperu` at parameters of any size (issue #3956). 1.0.0 gave
/// -6.3e-5 for the first, NaN for most of the others, and -∞ for `hyp2f1(41.5, -22.5, …)`. The
/// values are Arb's.
#[test]
fn hypergeometric_functions_at_any_parameter() -> io::Result<()> {
    let program = "\
from special import hyp0f1, hyp1f1, hyp2f1, hyperu


def main():
    print(hyp0f1(1e8, -3e9))
    print(hyp0f1(-20000000.5, -5e8))
    print(hyp0f1(2e7, 1e15))
    print(hyp0f1(2e7, -1e15))
    print(hyp1f1(20.25, 1.5e8, -1.25e8))
    print(hyp1f1(-4.5, 2.5e8, -1e10))
    print(hyp1f1(5e9, 1e10, -3.5))
    print(hyp1f1(-6e8, 30.5, 4e-13))
    print(hyp2f1(12.766456158189195, 8.617992176703972, 510459326.91055745, -2048725.0888679994))
    print(hyp2f1(12.5, 2.5, 166.25, -356.25))
    print(hyp2f1(-12.5, 14.75, 18461.5, -1545.0))
    print(hyp2f1(-13.5, -7.25, 670471.5, -894.75))
    print(hyp2f1(41.5, -22.5, -2.75, -57533.25))
    print(hyp2f1(5e11, 40.5, 190.25, -2.25e-13))
    print(hyperu(15.75, -2.75e10, 8.5e9))
    print(hyperu(-6.75, -18228.5, 2966.25))
    print(hyperu(1.5, -450000.5, 0.00146))
    print(hyperu(1e10, 2.5, 1e-7))
";
    matches(
        "special-large-hypergeometric",
        program,
        &[
            (9.357_580_859_615_138e-14, 1e-13),
            (72_005_979_420.824_69, 1e-13),
            (f64::INFINITY, 0.0),
            (0.0, 0.0),
            (4.670_472_476_713_118e-6, 1e-13),
            (18_093_698.205_804_44, 1e-13),
            (0.173_773_943_477_054_26, 1e-13),
            (0.999_992_131_177_517_5, 1e-15),
            (0.655_009_710_418_810_3, 1e-13),
            (0.000_339_862_719_025_078_5, 1e-13),
            (105_005.735_942_321_94, 1e-13),
            (0.876_013_656_307_542_3, 1e-13),
            (-8.268_488_004_974_593e128, 1e-12),
            (0.976_341_155_972_358_3, 1e-14),
            (5.473_128_073_666_162e-167, 1e-12),
            (1.590_697_735_767_255e29, 1e-13),
            (3.312_673_959_928_990_3e-9, 1e-13),
            (0.0, 0.0),
        ],
    )
}
