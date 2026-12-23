//! Build-and-run tests for `integrate.fixed_quad`, `integrate.dblquad` and `integrate.tplquad`
//! (roadmap 3.19.6), exercising every callable/constant bound overload.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Exercises `fixed_quad`, all 4 `dblquad` overloads and all 16 `tplquad` overloads.
#[test]
fn fixed_dbl_and_tpl_quad_all_overloads() {
    let source = r#"from integrate import IntegrationError, dblquad, fixed_quad, tplquad


def f1(x: f64) -> f64:
    return x * x


def f2(y: f64, x: f64) -> f64:
    return x + 2.0 * y


def f2a(y: f64, x: f64, s: f64) -> f64:
    return s * (x + 2.0 * y)


def f3(z: f64, y: f64, x: f64) -> f64:
    return 1.0 + 0.0 * (x + y + z)


def f3a(z: f64, y: f64, x: f64, s: f64) -> f64:
    return s + 0.0 * (x + y + z)


def g0(x: f64) -> f64:
    return 0.0 * x


def h1(x: f64) -> f64:
    return 1.0 + 0.0 * x


def q0(x: f64, y: f64) -> f64:
    return 0.0 * (x + y)


def r1(x: f64, y: f64) -> f64:
    return 1.0 + 0.0 * (x + y)


def close(got: f64, want: f64) -> bool:
    return abs(got - want) < 1e-10


def main() -> Raises[None, IntegrationError]:
    assert close(fixed_quad(f1, 0.0, 3.0), 9.0), "fixed_quad default n=5"

    # All 4 dblquad overloads.
    v1, _ = dblquad(f2a, 0.0, 1.0, g0, h1, args=(2.0,))
    v2, _ = dblquad(f2, 0.0, 1.0, 0.0, 1.0)
    v3, _ = dblquad(f2, 0.0, 1.0, g0, 1.0)
    v4, _ = dblquad(f2, 0.0, 1.0, 0.0, h1)
    assert close(v1, 3.0), "dblquad (cb, cb) with args"
    assert close(v2, 1.5), "dblquad (f64, f64)"
    assert close(v3, 1.5), "dblquad (cb, f64)"
    assert close(v4, 1.5), "dblquad (f64, cb)"

    # All 16 tplquad overloads over the unit cube (each yields 1.0, or 2.0 with args=(2.0,)).
    t00, _ = tplquad(f3a, 0.0, 1.0, g0, h1, q0, r1, args=(2.0,))
    t01, _ = tplquad(f3, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0)
    t02, _ = tplquad(f3, 0.0, 1.0, 0.0, 1.0, 0.0, r1)
    t03, _ = tplquad(f3, 0.0, 1.0, 0.0, 1.0, q0, 1.0)
    t04, _ = tplquad(f3, 0.0, 1.0, 0.0, 1.0, q0, r1)
    t05, _ = tplquad(f3, 0.0, 1.0, 0.0, h1, 0.0, 1.0)
    t06, _ = tplquad(f3, 0.0, 1.0, 0.0, h1, 0.0, r1)
    t07, _ = tplquad(f3, 0.0, 1.0, 0.0, h1, q0, 1.0)
    t08, _ = tplquad(f3, 0.0, 1.0, 0.0, h1, q0, r1)
    t09, _ = tplquad(f3, 0.0, 1.0, g0, 1.0, 0.0, 1.0)
    t10, _ = tplquad(f3, 0.0, 1.0, g0, 1.0, 0.0, r1)
    t11, _ = tplquad(f3, 0.0, 1.0, g0, 1.0, q0, 1.0)
    t12, _ = tplquad(f3, 0.0, 1.0, g0, 1.0, q0, r1)
    t13, _ = tplquad(f3, 0.0, 1.0, g0, h1, 0.0, 1.0)
    t14, _ = tplquad(f3, 0.0, 1.0, g0, h1, 0.0, r1)
    t15, _ = tplquad(f3, 0.0, 1.0, g0, h1, q0, 1.0)
    assert close(t00, 2.0), "tplquad all cb with args"
    vals = [t01, t02, t03, t04, t05, t06, t07, t08, t09, t10, t11, t12, t13, t14, t15]
    for v in vals:
        assert close(v, 1.0), "tplquad concrete overload"
    print("ok")
"#;
    let directory = package("integrate-multi-overloads", &[("main.byn", source)]).unwrap();
    let (built, executable) = baryon_build(&directory).unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = Command::new(&executable).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "ok\n");
}
