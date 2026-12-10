//! `special` at the fifth pre-tag re-scan's findings (roadmap 1.9.332 to 1.9.336). Each true
//! value is mpmath's at 60 digits or more; each test fails without its fix. A hang is worse than
//! a wrong value, so the first test runs every function the fourth and fifth re-scans changed
//! over extreme and non-finite arguments under a time limit.

use super::special_sweep::matches;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

/// How long the program over extreme arguments may run. It takes under a second in a release
/// build; the limit leaves room for a debug build on a loaded machine.
const LIMIT: Duration = Duration::from_mins(1);

/// Every function the fourth and fifth re-scans changed returns at extreme and non-finite
/// arguments: ±∞, NaN, ±1e300, ±1.4e154 (where x² overflows), ±1e20, the smallest subnormals,
/// the largest `f64`, and ordinary values beside them. `pbdv(0.0, 1.4e154)` never returned
/// (roadmap 1.9.332, issue #1070): past x of about 1e10 subtracting 600 from x²/4 no longer
/// changed it, so the steps of e^(−600) never ended.
#[test]
fn every_changed_function_returns_at_extreme_arguments() -> io::Result<()> {
    let program = "\
from math import inf, nan
from special import binom, kn, kv, kvp, pbdv, pbvv, poch, spherical_kn, struve


def main():
    values = [inf, -inf, nan, 1e300, -1e300, 1.4e154, -1.4e154, 1e20, -1e20, 5e-324, -5e-324,
              0.0, -3.0, 0.5, 160.0, -170.0, 1.7976931348623157e308]
    count = 0
    for v in values:
        for x in values:
            pbdv(v, x)
            pbvv(v, x)
            poch(v, x)
            binom(v, x)
            kv(v, x)
            kvp(v, x)
            struve(v, x)
            count += 1
    for n in [0, 1, 5, 3000000]:
        for x in values:
            kn(n, x)
            spherical_kn(n, x)
            count += 1
    print(count)
";
    let directory = package(
        "special-rescan5-extreme-arguments",
        &[("main.byn", program)],
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let mut child = Command::new(&executable)
        .stdout(std::process::Stdio::piped())
        .spawn()?;
    let start = Instant::now();
    while child.try_wait()?.is_none() {
        if start.elapsed() > LIMIT {
            child.kill()?;
            child.wait()?;
            panic!("the program did not return within {LIMIT:?}");
        }
        thread::sleep(Duration::from_millis(50));
    }
    let ran = child.wait_with_output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "357\n");
    Ok(())
}

/// `pbdv` and `pbvv` at a huge x (roadmap 1.9.332 to 1.9.334, issues #1070 to #1072): D is 0
/// and V is ±∞ there. D never returned from x of about 1e10; where U passed the largest `f64`
/// beside e^(−x²/4) at 0 it was 0 · ∞, NaN; and the first-order correction 1 − low/4 for the
/// rounding of x², taken where `low` is 1e23, turned V's ∞ to −∞.
#[test]
fn parabolic_cylinder_at_a_huge_x() -> io::Result<()> {
    let program = "\
from special import pbdv, pbvv


def main():
    print(pbdv(0.0, 1.4e154)[0])
    print(pbdv(15.0, 1e20)[0])
    print(pbdv(1.0, 1e100)[1])
    print(pbvv(3.0, -1e100)[0])
    print(pbdv(0.5, -1e200)[0])
    print(pbdv(160.0, 120.0)[0])
    print(pbdv(45.0, 1e7)[1])
    print(pbvv(3.0, 1e20)[0])
    print(pbvv(3.0, 1e20)[1])
";
    matches(
        "special-rescan5-parabolic-cylinder-huge-x",
        program,
        &[
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
        ],
    )
}

/// `poch` at the two ends of its range (roadmap 1.9.335 and 1.9.336, issues #1073 and #1074): at
/// a pole with an odd whole m below −64 the sign of (−1)ᵐ made +∞, `SciPy`'s value, −∞, and
/// past z = 2^53, where 1 − z rounds, it was 0; and where even z^(m/2) left the `f64` range the
/// Stirling branch gave 0 · ∞, NaN, for 0.
#[test]
fn poch_at_a_pole_and_past_the_range() -> io::Result<()> {
    let program = "\
from special import poch


def main():
    print(poch(22.0, -81.0))
    print(poch(22.0, -82.0))
    print(poch(1.0, -65.0))
    print(poch(1e16, -1e16))
    print(poch(1000.0, -985.5))
    print(poch(1000.0, 985.5))
";
    matches(
        "special-rescan5-poch-ends",
        program,
        &[
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (0.0, 0.0),
            (f64::INFINITY, 0.0),
        ],
    )
}
