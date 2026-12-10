//! `special` at both ends of every stated range in `docs/reference/special-ranges.md`, "Where
//! the special functions are accurate" (roadmap 3.18.30), each at the tolerance the accuracy
//! table promises there. Inside a range a value outside its tolerance is a bug that blocks a
//! release, so the ends are where a change that narrows a range shows first.
//!
//! Each true value is mpmath's at 80 digits or more from the exact `f64` argument, or a closed
//! form or an asymptotic series where mpmath fails: K at large orders from Debye's and Hankel's
//! expansions (DLMF 10.41.4, 10.40.2), ₁F₁ from its series summed at 1,600 digits (mpmath gives
//! 0.87 for `hyp1f1(0.5, -2999.5, 1000.0)`, 2.3e305), P(a, a) at a = 1e16 from DLMF 8.11.ii,
//! Iₓ(a, 2) exactly, and `airye` at 1e210 from DLMF 9.7.5. The allowance in each row is the
//! promised ULP times 2⁻⁵² times the accuracy table's scale, over the value. A value past the
//! largest `f64` is ±∞, one below the smallest is 0, and both must match exactly.

use super::{baryon_build, package, stderr};
use std::fmt::Write as _;
use std::io;
use std::process::Command;

/// Builds one program that prints every call of `corners` and checks each printed value
/// against its true value, within its allowance relative to that value; ±∞ must match in sign
/// and 0 exactly. A failure names the call.
pub(super) fn corners_hold(name: &str, corners: &[(&str, f64, f64)]) -> io::Result<()> {
    let mut names: Vec<&str> = Vec::new();
    for (call, _, _) in corners {
        for (start, _) in call.match_indices(|character: char| character.is_ascii_lowercase()) {
            let rest = &call[start..];
            let end = rest
                .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
                .unwrap_or(rest.len());
            let before = call[..start].chars().next_back();
            let word = before
                .is_none_or(|character| !(character.is_ascii_alphanumeric() || character == '_'));
            if word && rest[end..].starts_with('(') && !names.contains(&&rest[..end]) {
                names.push(&rest[..end]);
            }
        }
    }
    names.retain(|name| *name != "complex");
    let mut program = format!(
        "from special import {}\n\n\ndef main():\n",
        names.join(", ")
    );
    for (call, _, _) in corners {
        let _ = writeln!(program, "    print({call})");
    }
    let directory = package(name, &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let text = String::from_utf8_lossy(&ran.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), corners.len(), "{text}");
    for (line, &(call, want, allowed)) in lines.iter().zip(corners) {
        let value: f64 = line.parse().unwrap_or(f64::NAN);
        let close = if want.is_infinite() {
            value.is_infinite() && value.is_sign_negative() == want.is_sign_negative()
        } else {
            (value - want).abs() <= allowed * want.abs()
        };
        assert!(close, "{call}: got {line}, expected {want:e}");
    }
    Ok(())
}

/// Gamma, beta and their relatives at both ends of their stated ranges (roadmap 3.18.22): 8 ULP
/// of the value, of the larger of the value and 1 for `gammaln`, `psi` and `betaln`; 8 plus 2
/// per unit of the logarithm for `beta`, 8 plus 3 for `binom`.
/// `polygamma(3000, 1000.0)`, `poch(12.0, 85.0)` and the `binom` rows next to a pole fail
/// without roadmap 1.9.363 to 1.9.365.
#[test]
fn gamma_beta_and_relatives() -> io::Result<()> {
    corners_hold(
        "special-ranges-gamma",
        &[
            ("gamma(171.6)", 1.585_896_909_667_256_5e308, 1.8e-15),
            ("gamma(-170.5)", -3.312_739_521_538_607_4e-308, 1.8e-15),
            ("gamma(1e-300)", 9.999_999_999_999_999e299, 1.8e-15),
            ("rgamma(-176.5)", f64::NEG_INFINITY, 0.0),
            ("rgamma(150.0)", 2.625_414_310_389_022_6e-261, 1.8e-15),
            ("gammaln(1e300)", 6.897_755_278_982_137e302, 1.8e-15),
            ("gammaln(-170.5)", -7.079_984_331_450_788e2, 1.8e-15),
            ("gammaln(1e-300)", 6.907_755_278_982_137e2, 1.8e-15),
            ("psi(1e300)", 6.907_755_278_982_137e2, 1.8e-15),
            ("psi(-170.5)", 5.141_664_981_433_999, 1.8e-15),
            ("psi(1e-300)", -9.999_999_999_999_999e299, 1.8e-15),
            (
                "polygamma(3000, 1000.0)",
                -4.366_918_518_256_012e127,
                1.8e-15,
            ),
            ("polygamma(0, -0.5)", 3.648_997_397_857_652e-2, 4.9e-14),
            ("beta(176.6, 301.9)", 3.479_967_453_556_66e-138, 1.5e-13),
            ("beta(1e-300, 2.0)", 9.999_999_999_999_999e299, 3.1e-13),
            ("beta(-0.5, 1e10)", -3.544_907_701_678_098e5, 7.5e-15),
            ("betaln(0.297, 561253.8)", -2.825_303_562_235_312, 1.8e-15),
            (
                "betaln(1e300, 1e300)",
                -1.386_294_361_119_890_7e300,
                1.8e-15,
            ),
            ("poch(-169.7, 339.1)", f64::INFINITY, 0.0),
            ("poch(169.3, -338.6)", 0.0, 0.0),
            ("poch(2.5, 160.0)", 7.262_201_937_389_123e287, 1.8e-15),
            ("poch(2.5, -160.0)", 1.604_156_256_890_719_6e-279, 1.8e-15),
            ("poch(1e6, 0.5)", 9.999_998_750_000_078e2, 1.8e-15),
            ("poch(1e6, -0.5)", 1.000_000_375_000_195_4e-3, 1.8e-15),
            ("poch(10.25, -0.25)", 5.676_806_857_047_195e-1, 1.8e-15),
            ("poch(1e6, 1e5)", f64::INFINITY, 0.0),
            ("poch(1e6, -1e5)", 0.0, 0.0),
            ("poch(1e6, -999990.0)", 0.0, 0.0),
            ("poch(-96.0, 85.0)", -2.484_362_310_783_805e142, 1.8e-15),
            ("poch(-1e6, 999999.0)", f64::NEG_INFINITY, 0.0),
            ("poch(12.0, 85.0)", 2.484_362_310_783_805e142, 1.8e-15),
            ("binom(2000.5, 999.25)", f64::INFINITY, 0.0),
            ("binom(-2000.5, 7.5)", 0.0, 0.0),
            ("binom(3.5, 1e15)", 1.170_831_451_225_265_3e-67, 1.1e-13),
            ("binom(-2.5, 1e15)", 2.378_832_154_870_366e22, 3.7e-14),
            (
                "binom(84.67611995877738, 1028.6761199587775)",
                1.779_528_239_002_233e-142,
                2.2e-13,
            ),
            ("binom(0.1, 99999.1)", -1.751_156_439_947_542_2e-17, 2.8e-14),
            ("binom(-0.5, -1e15)", 0.0, 0.0),
            (
                "binom(-151.5685010340399, 112.43149896596013)",
                -6.294_558_290_806_729_4e63,
                1e-13,
            ),
            (
                "binom(0.1, 1000000000000000.1)",
                7.513_358_291_931_443e-19,
                3e-14,
            ),
            ("binom(-1999.75, -2000.5)", -4.601_308_571_947_14e2, 5.9e-15),
            (
                "binom(-0.7321840590550688, -624.7321840593131)",
                1.427_163_985_102_676_3e-1,
                3.1e-15,
            ),
            (
                "binom(-150.3, 10.700000000000003)",
                -7.894_499_800_353_685e2,
                6.3e-15,
            ),
            (
                "binom(-14.033157262794697, 51.9668427372053)",
                -2.765_615_136_691_682,
                2.5e-15,
            ),
            ("factorial(170.0)", 7.257_415_615_307_999e306, 1.8e-15),
            ("factorial(0.0)", 1.0, 1.8e-15),
            ("perm(993.0, 50.0)", 2.007_105_748_836_471e149, 1.8e-15),
            ("perm(1.0, 1.0)", 1.0, 1.8e-15),
        ],
    )
}

/// Error functions and the everyday helpers at both ends of their stated ranges (roadmap
/// 3.18.29): 8 ULP of the value, and 32 ULP per unit of the logarithm for `owens_t`.
#[test]
fn error_functions_and_helpers() -> io::Result<()> {
    corners_hold(
        "special-ranges-error",
        &[
            ("erf(-5.9)", -9.999_999_999_999_999e-1, 1.8e-15),
            ("erf(1e-300)", 1.128_379_167_095_512_6e-300, 1.8e-15),
            ("erfc(26.5)", 2.210_907_664_263_734_3e-307, 1.8e-15),
            ("erfc(-6.0)", 2.0, 1.8e-15),
            ("erfcx(-26.0)", 7.657_724_931_490_568e293, 1.8e-15),
            ("erfcx(1e300)", 5.641_895_835_477_562e-301, 1.8e-15),
            (
                "erfinv(0.9999999999999999)",
                5.863_584_748_755_167_6,
                1.8e-15,
            ),
            ("erfinv(-1e-300)", -8.862_269_254_527_58e-301, 1.8e-15),
            ("erfcinv(1e-300)", 2.620_946_996_051_612_4e1, 1.8e-15),
            (
                "erfcinv(1.9999999999999998)",
                -5.805_018_683_193_453,
                1.8e-15,
            ),
            ("ndtr(-37.5)", 4.605_353_009_581_955e-308, 1.8e-15),
            ("ndtr(8.0)", 9.999_999_999_999_993e-1, 1.8e-15),
            ("ndtri(1e-300)", -3.704_709_629_936_12e1, 1.8e-15),
            ("ndtri(0.9999999999999999)", 8.209_536_151_601_387, 1.8e-15),
            ("log_ndtr(-1e150)", -4.999_999_999_999_999_5e299, 1.8e-15),
            ("log_ndtr(10.0)", -7.619_853_024_160_525e-24, 1.8e-15),
            ("dawsn(1e300)", 5e-301, 1.8e-15),
            ("dawsn(-3.2)", -1.654_619_998_786_752e-1, 1.8e-15),
            ("owens_t(0.5, 0.5)", 6.448_860_284_750_375e-2, 2e-14),
            ("owens_t(8.0, 100.0)", 3.110_480_287_135_892e-16, 2.6e-13),
            (
                "owens_t(-9.065506307630326, 3.186047399466873)",
                3.100_672_133_415_555e-20,
                3.2e-13,
            ),
            ("expit(-745.0)", 5e-324, 1.5e1),
            ("expit(36.0)", 9.999_999_999_999_998e-1, 1.8e-15),
            ("log_expit(-1e300)", -1e300, 1.8e-15),
            ("log_expit(40.0)", -4.248_354_255_291_589e-18, 1.8e-15),
            ("logit(1e-300)", -6.907_755_278_982_137e2, 1.8e-15),
            ("logit(0.9999999999999999)", 3.673_680_056_967_71e1, 1.8e-15),
            ("xlogy(1e300, 1e-300)", -6.907_755_278_982_137e302, 1.8e-15),
            ("xlogy(-2.0, 1e300)", -1.381_551_055_796_427_4e3, 1.8e-15),
            (
                "xlog1py(1e-10, -0.9999999999999999)",
                -3.673_680_056_967_71e-9,
                1.8e-15,
            ),
            ("entr(1e-300)", 6.907_755_278_982_137_6e-298, 1.8e-15),
            ("entr(1e300)", -6.907_755_278_982_137e302, 1.8e-15),
            (
                "rel_entr(1e300, 1e-300)",
                1.381_551_055_796_427_4e303,
                1.8e-15,
            ),
            (
                "kl_div(0.6515198, 0.6515264)",
                3.342_930_316_312_314e-11,
                1.8e-15,
            ),
            ("kl_div(1e300, 1.0)", 6.897_755_278_982_137e302, 1.8e-15),
        ],
    )
}

/// Zeta, Hurwitz zeta, the exponential integrals and `lambertw` at both ends of their stated
/// ranges (roadmap 3.18.29): 8 ULP of the value, of |w| for `lambertw`.
#[test]
fn zeta_integrals_and_lambertw() -> io::Result<()> {
    corners_hold(
        "special-ranges-zeta",
        &[
            ("zeta(1.0000000001)", 9.999_999_173_173_574e9, 1.8e-15),
            ("zeta(-160.5)", -1.049_538_204_532_149_5e157, 1.8e-15),
            ("zeta(60.0)", 1.0, 1.8e-15),
            ("zetac(60.0)", 8.673_617_380_119_933e-19, 1.8e-15),
            ("zetac(-0.5)", -1.207_886_224_977_354_5, 1.8e-15),
            ("zeta(1.0000000001, 900.0)", 9.999_999_165_794_52e9, 1.8e-15),
            ("zeta(60.0, 0.1)", 9.999_999_999_999_967e59, 1.8e-15),
            ("zeta(1.5, 900.0)", 6.668_519_032_921_719e-2, 1.8e-15),
            ("expn(59, 150.0)", 3.437_671_894_326_611_3e-68, 1.8e-15),
            ("expn(1, 1e-300)", 6.901_983_122_333_122e2, 1.8e-15),
            ("exp1(700.0)", 1.406_518_766_234_033e-307, 1.8e-15),
            ("expi(-700.0)", -1.406_518_766_234_033e-307, 1.8e-15),
            ("expi(709.0)", 1.160_794_336_657_263_6e305, 1.8e-15),
            ("shichi(700.0)[0]", 7.254_893_680_262_804e300, 1.8e-15),
            ("shichi(700.0)[1]", 7.254_893_680_262_804e300, 1.8e-15),
            ("sici(6e9)[0]", 1.570_796_326_952_956_1, 1.8e-15),
            ("sici(6e9)[1]", -5.286_735_153_441_57e-11, 1.8e-15),
            ("fresnel(8e7)[0]", 4.999_999_960_211_264_4e-1, 1.8e-15),
            ("spence(9e9)", -2.643_193_744_798_013_5e2, 1.8e-15),
            ("spence(1e-300)", 1.644_934_066_848_226_4, 1.8e-15),
            (
                "lambertw(complex(9e289, 0.0), 40).real",
                6.610_831_206_453_756e2,
                2e-15,
            ),
            (
                "lambertw(complex(9e289, 0.0), 40).imag",
                2.509_645_917_947_215e2,
                5.1e-15,
            ),
            (
                "lambertw(complex(0.5, 0.0), -3).real",
                -3.551_867_216_085_8,
                8.8e-15,
            ),
            (
                "lambertw(complex(0.5, 0.0), -3).imag",
                -1.707_365_296_304_463e1,
                1.9e-15,
            ),
            (
                "lambertw(complex(9e289, 0.0), -3).real",
                6.611_499_307_872_601e2,
                1.8e-15,
            ),
            (
                "lambertw(complex(9e289, 0.0), -3).imag",
                -1.882_109_639_383_701_7e1,
                6.3e-14,
            ),
        ],
    )
}

/// Bessel, Struve, Kelvin and Airy functions at both ends of their stated ranges (roadmap
/// 3.18.23): 16 to 256 ULP of the larger of the value and its envelope where it oscillates, as
/// the accuracy table states for each.
#[test]
fn bessel_struve_kelvin_and_airy() -> io::Result<()> {
    corners_hold(
        "special-ranges-bessel",
        &[
            ("jv(3500.0, 1e10)", 2.180_293_203_117_234_6e-6, 2.1e-13),
            ("yv(3500.0, 1e10)", -7.675_174_185_984_5e-6, 6e-14),
            ("jv(-3500.5, 3000.0)", 1.991_649_218_538_919e81, 5.7e-14),
            ("yv(-3500.5, 3000.0)", 8.860_590_749_249_125e-86, 5.7e-14),
            ("jv(0.5, 1e-300)", 7.978_845_608_028_654e-151, 5.7e-14),
            ("yv(0.5, 1e-300)", -7.978_845_608_028_653e149, 5.7e-14),
            ("jv(3500.0, 3600.0)", -1.987_596_154_552_437e-2, 7.9e-14),
            ("yv(3500.0, 3600.0)", 1.898_062_910_708_614_4e-2, 8.3e-14),
            ("iv(3500.0, 5000.0)", f64::INFINITY, 0.0),
            ("ive(3500.0, 1e10)", 3.986_980_030_772_272e-6, 5.7e-14),
            ("jv(2e7, 1.0)", 0.0, 0.0),
            ("kve(1.2e7, 1e7)", f64::INFINITY, 0.0),
            ("kve(0.5, 1e-300)", 1.253_314_137_315_500_2e150, 5.7e-14),
            ("kve(30.0, 3e15)", 2.288_228_082_159_765_6e-8, 5.7e-14),
            ("kv(1.2e7, 1e7)", 0.0, 0.0),
            ("kn(30, 60.0)", 2.091_640_547_031_650_4e-24, 3.6e-15),
            (
                "spherical_jn(2000, 2500.0)",
                -8.591_716_252_400_072e-5,
                3.5e-13,
            ),
            (
                "spherical_yn(2000, 2500.0)",
                -5.093_163_181_396_319e-4,
                5.8e-14,
            ),
            ("spherical_in(2000, 2500.0)", f64::INFINITY, 0.0),
            ("spherical_jn(0, 1e-300)", 1.0, 5.7e-14),
            (
                "spherical_yn(0, 1e-300)",
                -9.999_999_999_999_999e299,
                5.7e-14,
            ),
            ("spherical_in(0, 1e-300)", 1.0, 5.7e-14),
            ("spherical_jn(2000, 1.0)", 0.0, 0.0),
            ("spherical_yn(2000, 1.0)", f64::NEG_INFINITY, 0.0),
            ("spherical_in(2000, 1.0)", 0.0, 0.0),
            ("spherical_kn(2000, 2500.0)", 0.0, 0.0),
            ("kvp(1.5, 2.5, 120)", 4.646_927_485_598_829_5e151, 5.7e-14),
            ("ivp(1.5, 2.5, 120)", 3.387_288_810_117_694_6e145, 5.7e-14),
            ("kvp(20.0, 0.5, 1)", -2.667_096_835_586_085e30, 5.7e-14),
            ("ivp(20.0, 0.5, 1)", 1.500_227_842_415_893_2e-29, 5.7e-14),
            ("j0(1e300)", -7.860_673_062_724_093e-151, 3.7e-15),
            ("y1(6.8e7)", -9.670_510_029_310_77e-5, 3.6e-15),
            ("i0e(1e300)", 3.989_422_804_014_326_4e-151, 3.6e-15),
            ("k0(700.0)", 4.669_776_431_685_377e-306, 3.6e-15),
            ("k1e(1e-300)", 9.999_999_999_999_999e299, 3.6e-15),
            ("jn(30, 60.0)", 6.819_856_782_673_352e-2, 5.8e-15),
            ("jn(30, 0.0013)", 9.198_999_991_168_369e-129, 3.6e-15),
            ("yn(30, 60.0)", 8.717_051_871_102_699e-2, 9.1e-15),
            ("yn(30, 1.0)", -3.048_128_783_225_643e39, 7.2e-15),
            ("struve(170.5, 1.0)", 0.0, 0.0),
            ("struve(-60.5, 300.0)", -4.575_744_535_623_006e-2, 2.9e-14),
            ("struve(0.5, 1e300)", 1.256_976_256_034_182_8e-150, 2.9e-14),
            ("struve(170.5, 500.0)", 2.198_199_914_126_537e99, 2.9e-14),
            (
                "modstruve(170.5, 500.0)",
                7.586_421_835_447_049e202,
                2.9e-14,
            ),
            ("modstruve(-60.5, 30.0)", 7.712_287_680_565_32e-11, 2.9e-14),
            ("ber(700.0)", -3.020_167_971_219_762e212, 3.3e-14),
            ("ker(700.0)", 2.756_488_195_801_493_4e-217, 1.4e-14),
            ("ber(1e-300)", 1.0, 7.2e-15),
            ("ker(1e-300)", 6.908_914_594_138_721e2, 7.2e-15),
            ("ber(-30.0)", -4.611_760_257_798_499_6e7, 1.9e-14),
            ("airy(-1e5)[0]", -1.315_297_873_749_816_6e-2, 3.5e-14),
            ("airy(100.0)[0]", 2.634_482_152_088_184_6e-291, 1.5e-14),
            ("airye(1e210)[0]", 8.920_620_580_763_855e-54, 1.5e-14),
        ],
    )
}

/// Hypergeometric functions at both ends of their stated ranges (roadmap 3.18.24): 16, 64, 512
/// and 128 ULP of the larger of |f| and |t ∂f/∂t| over the arguments t, for `hyp0f1`, `hyp1f1`,
/// `hyperu` and `hyp2f1`. `hyp0f1(1000.0, -2.4e4)` and the `hyperu` rows at 1e-300 fail without
/// roadmap 1.9.361 and 1.9.362.
#[test]
fn hypergeometric() -> io::Result<()> {
    corners_hold(
        "special-ranges-hyper",
        &[
            ("hyp0f1(-20000.5, 3e4)", 2.231_510_778_034_577_2e-1, 5.4e-15),
            ("hyp0f1(1000.0, -2.4e4)", 2.804_147_282_807_445e-11, 8.9e-14),
            (
                "hyp0f1(-299.5, -24000.0)",
                -1.403_258_310_043_177_5e44,
                3e-12,
            ),
            ("hyp1f1(150.0, -149.5, 1000.0)", f64::INFINITY, 0.0),
            (
                "hyp1f1(-150.0, 150.0, -1000.0)",
                6.234_483_894_185_861e114,
                3.4e-12,
            ),
            ("hyp1f1(0.5, -2999.5, 3500.0)", f64::INFINITY, 0.0),
            (
                "hyp1f1(0.5, -2999.5, 1000.0)",
                2.304_591_494_912_412_5e305,
                5.7e-11,
            ),
            (
                "hyp1f1(0.5, 1e-300, 1.0)",
                1.089_291_740_633_747_8e300,
                2.6e-14,
            ),
            (
                "hyp1f1(-149.75, 150.0, 1000.0)",
                5.138_479_181_302_003e84,
                9.1e-12,
            ),
            (
                "hyperu(-34.7, 1.5, 3e4)",
                2.179_741_736_802_283_7e155,
                4.1e-11,
            ),
            ("hyperu(150.0, 150.0, 3e4)", 0.0, 0.0),
            (
                "hyperu(-34.7, -150.0, 1e-300)",
                4.696_881_128_578_491e73,
                1.9e-11,
            ),
            (
                "hyperu(-10.7, -150.0, 1e-300)",
                1.350_202_546_030_335_6e23,
                6.1e-12,
            ),
            ("hyperu(150.0, -150.0, 1.0)", 0.0, 0.0),
            (
                "hyperu(1.0, 402.0, 120.0)",
                1.479_354_785_770_016_8e87,
                5.6e-11,
            ),
            (
                "hyperu(0.25, 1.5, 1e-300)",
                4.888_705_337_234_619e149,
                1.2e-10,
            ),
            (
                "hyp2f1(20.0, -20.0, 20.5, -1e4)",
                7.063_301_741_886_259e79,
                5.3e-12,
            ),
            (
                "hyp2f1(-20.0, 19.5, -19.5, 0.999)",
                5.391_344_124_342_105e11,
                3.5e33,
            ),
            ("hyp2f1(0.5, 0.25, -29999.5, 0.9)", f64::INFINITY, 0.0),
            (
                "hyp2f1(0.5, 0.25, -29999.5, -0.9)",
                1.000_003_750_167_982_8,
                2.9e-14,
            ),
            ("hyp2f1(20.0, 20.0, 20.0, 0.5)", 1.048_576e6, 5.7e-13),
        ],
    )
}
