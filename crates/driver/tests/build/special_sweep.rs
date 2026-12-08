//! `special` against mpmath at the arguments the numerics hunt's wide sweep found wrong before
//! 0.4.0 (findings P6 to P15, roadmap 1.9.196 to 1.9.205). Each true value is mpmath's at 120
//! digits; each test fails without its fix.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds and runs `program`, which prints one value a line, and checks each against its
/// `(true value, allowed relative error)` in `expected`; a true value of 0 must be printed
/// exactly.
fn matches(name: &str, program: &str, expected: &[(f64, f64)]) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let text = String::from_utf8_lossy(&ran.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), expected.len(), "{text}");
    for (index, (line, &(want, allowed))) in lines.iter().zip(expected).enumerate() {
        let value: f64 = line.parse().unwrap_or(f64::NAN);
        assert!(
            (value - want).abs() <= allowed * want.abs(),
            "line {}: got {line}, expected {want:e}",
            index + 1
        );
    }
    Ok(())
}

/// `gammainc` for `a` below 1 where xᵃ is small, and the functions built on it (roadmap
/// 1.9.196): 1 + (xᵃ − 1) rounded xᵃ to a multiple of 1.1e-16, so the result was 6% off at
/// 7e-16 and exactly 0 below about 1e-17.
#[test]
fn gammainc_keeps_small_powers() -> io::Result<()> {
    let program = "\
from special import chdtr, gammainc, gammainccinv, gammaincinv, gdtr


def main():
    print(gammainc(0.9459261457863083, 1e-16))
    print(gammainc(0.9459261457863083, 1e-18))
    print(gammainc(0.6, 1e-13))
    print(gammainc(0.9, 1e-08))
    print(chdtr(1.9, 1e-18))
    print(chdtr(1.9, 1e-09))
    print(chdtr(1.0, 1e-18))
    print(gdtr(1.0, 0.95, 1e-21))
    print(gammaincinv(0.9459261457863083, 2.17004806634523e-15))
    print(gammainccinv(0.8583506207310763, 0.9999999999999569))
";
    matches(
        "special-sweep-gammainc",
        program,
        &[
            (7.493_697_038_446_279_6e-16, 1e-13),
            (9.612_665_709_136_549_5e-18, 1e-13),
            (1.773_772_765_878_650_8e-8, 1e-13),
            (6.560_405_044_127_262_1e-8, 1e-13),
            (4.196_124_080_819_993_4e-18, 1e-13),
            (1.488_841_006_397_695_6e-9, 1e-13),
            (7.978_845_608_028_653_8e-10, 1e-13),
            (1.145_056_240_109_231_1e-20, 1e-13),
            (3.077_304_570_886_690_7e-16, 1e-12),
            (2.521_336_881_496_207_4e-16, 1e-9),
        ],
    )
}
