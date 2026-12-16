//! Edge cases of `special` that the `SciPy` oracle suite found wrong (roadmap 1.9.85): signed
//! zeros on branch cuts, subnormal arguments where a halving or a reciprocal leaves the range of
//! `f64`, and counts whose working products overflowed before the answer did. Each value is the
//! one the oracle's fixtures record: `SciPy` 1.18's where `SciPy` gets it right, and the true
//! value, from mpmath, where `SciPy` loses it. It is checked to 1e-14 of its size, or exactly
//! where it is 0, ±∞ or NaN. Exact counts past the range of `int` are checked against Python's
//! own exact integers, rounded to `f64`.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// The program: one value a line, in the order of [`EXPECTED`].
const PROGRAM: &str = "\
from math import inf, nan
from special import comb, eval_genlaguerre, iv, jn, jv, kolmogorov, lambertw, psi
from special import spherical_in, y0, y1, zeta, zetac


def main():
    print(comb(0.0, 0.0, repetition=True))
    print(comb(0.0, 0.0, exact=True, repetition=True))
    print(comb(5.8, 2.9, exact=True, repetition=True))
    print(comb(66.0, 33.0, exact=True))
    below = lambertw(complex(-0.368, -0.0))
    print(below.real)
    print(below.imag)
    lower = lambertw(complex(-0.368, -0.0), -1)
    print(lower.real)
    print(lower.imag)
    cut = lambertw(complex(-0.5, -0.0))
    print(cut.real)
    print(cut.imag)
    print(psi(-5e-324))
    print(psi(-1e-315))
    print(y0(5e-324))
    print(y0(1e-315))
    print(y1(5e-324))
    print(jn(3, 5e-324))
    print(jv(0.5, 5e-324))
    print(iv(0.5, 5e-324))
    print(spherical_in(1, -inf, derivative=True))
    print(spherical_in(2, -inf, derivative=True))
    print(zeta(-5e-324))
    print(zeta(-2.225e-308))
    print(zetac(-1e-315))
    print(kolmogorov(5e-324))
    print(eval_genlaguerre(0, 0.5, nan))
";

/// The value for each line of [`PROGRAM`], and the size its error is measured against. Most
/// are `SciPy` 1.18's. Five are the true value where `SciPy` 1.18.1 differs: `jv(0.5, 5e-324)`
/// (`SciPy` gives 0.0) and `iv(0.5, 5e-324)` (NaN) are mpmath's 1.7735e-162; the derivative of
/// `spherical_in` at −∞ for n = 1 and 2 is the limit, ±∞, where `SciPy` gives NaN; and
/// `comb(5.8, 2.9, exact=True, repetition=True)` is 15, since Baryon rounds a non-whole
/// `exact` argument down where `SciPy` raises `ValueError`. The size is |w| for a part of
/// Lambert W, as the oracle measures it, and 0 for the value's own.
const EXPECTED: &[(f64, f64)] = &[
    (1.0, 0.0),
    (1.0, 0.0),
    (15.0, 0.0),
    (7_219_428_434_016_265_740.0, 0.0),
    (-0.999_781_558_951_594_5, 1.000_109_224_102_906_4),
    (-0.025_598_720_984_390_828, 1.000_109_224_102_906_4),
    (-3.088_503_957_177_991_3, 8.075_474_398_027_378),
    (-7.461_530_007_960_266, 8.075_474_398_027_378),
    (-0.794_023_632_344_689_3, 1.106_139_971_701_599_2),
    (-0.770_111_750_510_379_1, 1.106_139_971_701_599_2),
    (f64::INFINITY, 0.0),
    (f64::INFINITY, 0.0),
    (-473.999_073_423_004_3, 0.0),
    (-461.823_231_590_114_8, 0.0),
    (f64::NEG_INFINITY, 0.0),
    (0.0, 0.0),
    (1.773_504_888_603_627_4e-162, 0.0),
    (1.773_504_888_603_627_4e-162, 0.0),
    (f64::INFINITY, 0.0),
    (f64::NEG_INFINITY, 0.0),
    (-0.5, 0.0),
    (-0.5, 0.0),
    (-1.5, 0.0),
    (1.0, 0.0),
    (f64::NAN, 0.0),
];

/// Every value of [`PROGRAM`] matches [`EXPECTED`]: NaN, ±∞ and 0 exactly, the rest to 1e-14
/// of their size (or of |w|), which lets each platform's `log` and `pow` round their last bit
/// their own way.
#[test]
fn edge_cases_match_scipy() -> io::Result<()> {
    let directory = package("special-edges", &[("main.byn", PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let text = String::from_utf8_lossy(&ran.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), EXPECTED.len(), "{text}");
    for (index, (line, &(expected, size))) in lines.iter().zip(EXPECTED).enumerate() {
        let value: f64 = line.parse().unwrap_or(f64::NAN);
        let close = if expected.is_nan() {
            value.is_nan()
        } else if expected.is_infinite() || expected == 0.0 {
            value.total_cmp(&expected).is_eq()
        } else {
            (value - expected).abs() <= 1e-14 * expected.abs().max(size)
        };
        assert!(
            close,
            "line {}: got {line}, expected {expected:e}",
            index + 1
        );
    }
    Ok(())
}

/// The program of [`far_arguments_match_mpmath`]: one value a line, in the order of [`FAR`].
const FAR_PROGRAM: &str = "\
from special import beta, binom, eval_gegenbauer, poch


def main():
    print(binom(-114.02321457529263, 87.5))
    print(binom(168.0, 174.52144228086775))
    print(beta(-108.8220440453891, -115.16903996986667))
    print(poch(-197.2293681942927, 40.5))
    print(eval_gegenbauer(27, -4.043583737206264, -0.9808190387863509))
    print(eval_gegenbauer(22, -4.91838208828071, -0.9149761641716716))
";

/// The true value of each line of [`FAR_PROGRAM`], from mpmath, and the error allowed, as a
/// fraction of it. `binom`, `beta` and `poch` at large negative non-whole arguments gave −∞,
/// 0 or NaN, as one Γ overflowed and another underflowed (roadmap 1.9.179); `SciPy` 1.18.1 is
/// within 2.2e-13 of each. `eval_gegenbauer` at a negative α near −1 lost 1.8e-7 to
/// cancellation (roadmap 1.9.182), where `SciPy` loses 8.2e-10.
const FAR: &[(f64, f64)] = &[
    (-3.518_149_416_448_392e59, 1e-12),
    (2.529_503_802_506_033e-13, 1e-12),
    (-4.273_397_692_618_444e65, 1e-12),
    (-9.902_436_370_942_15e90, 1e-12),
    (8.293_521_515_847_461e-9, 1e-12),
    (1.623_487_830_029_895_5e-7, 1e-12),
];

/// Every value of [`FAR_PROGRAM`] is within its allowance of [`FAR`].
#[test]
fn far_arguments_match_mpmath() -> io::Result<()> {
    let directory = package("special-far", &[("main.byn", FAR_PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let text = String::from_utf8_lossy(&ran.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), FAR.len(), "{text}");
    for (line, &(expected, allowed)) in lines.iter().zip(FAR) {
        let value: f64 = line.parse().unwrap_or(f64::NAN);
        assert!(
            (value - expected).abs() <= allowed * expected.abs(),
            "got {line}, expected {expected:e}"
        );
    }
    Ok(())
}

/// `factorial`, `comb` and `perm` with `exact=True` past the range of `int` (roadmap 1.9.1057,
/// Neon's issue #1457): the count is formed exactly and rounded once, so each line is Python's
/// `float(math.factorial(21))` and so on, `inf` past the largest `f64`. The product was kept in
/// an `int`, which panicked in a debug build and wrapped in a release one, printing negative
/// counts and 0.0.
#[test]
fn exact_counts_past_the_range_of_int_are_rounded_once() -> io::Result<()> {
    let program = "\
from special import comb, factorial, perm


def main():
    print(factorial(21.0, exact=True), factorial(66.0, exact=True))
    print(factorial(170.0, exact=True), factorial(171.0, exact=True))
    print(comb(67.0, 33.0, exact=True), comb(1000.0, 500.0, exact=True))
    print(comb(2000.0, 1000.0, exact=True), comb(100000.0, 50.0, exact=True))
    print(perm(21.0, 21.0, exact=True), perm(200.0, 100.0, exact=True))
    print(perm(1e15, 2.0, exact=True), perm(5.0, 0.0, exact=True))
";
    let expected = "\
5.109094217170944e+19 5.443449390774431e+92
7.257415615307999e+306 inf
1.4226520737620287e+19 2.7028824094543655e+299
inf 3.2479111644852885e+185
5.109094217170944e+19 8.450550186924629e+216
9.99999999999999e+29 1.0
";
    super::build_runtime();
    let directory = package("special-exact-counts", &[("main.byn", program)])?;
    for mode in [&[][..], &["--release"][..]] {
        let executable = directory.join("program");
        let output = Command::new(super::BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output()?;
        assert_eq!(stderr(&ran), "", "{mode:?}");
        assert_eq!(String::from_utf8_lossy(&ran.stdout), expected, "{mode:?}");
    }
    Ok(())
}
