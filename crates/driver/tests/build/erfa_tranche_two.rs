//! The ERFA functions of tranche 2 (roadmap 3.31.2), built and run and checked against ERFA's
//! own test file, `t_erfa_c.c` of ERFA 2.0.1: every argument, expected value and tolerance below
//! is copied from that file's test of the same function.
//!
//! Each program carries `vvd`, the check `t_erfa_c.c` uses: it fails when the value differs
//! from the expected one by more than the tolerance, an absolute difference in the value's own
//! unit. A failure prints the function and the result that failed, so the test's diff names
//! them; a pass prints only the count of checks at the end.

use super::examples::prints;

/// The check of `t_erfa_c.c`, written in Baryon, followed by the program's own imports. Each
/// test appends its `main`, which calls `vvd` for each result and prints the count of checks.
const VVD: &str = "\
def vvd(value: f64, expected: f64, tolerance: f64, function: str, result: str) -> int:
    difference = value - expected
    if difference != 0.0 and abs(difference) > abs(tolerance):
        print(f\"{function} failed: {result} want {expected:.20g} got {value:.20g}\")
    return 1


";

/// Puts the imports, `vvd` and `main` together into one program.
fn program(imports: &str, main: &str) -> String {
    format!("{imports}\n\n{VVD}{main}")
}

/// The gnomonic projections `tpxes`, `tpsts` and `tpors` give ERFA's values for its own test
/// arguments, and `tpors` gives NaN for the second solution where ERFA says it is not useful
/// and for all four where there is no solution.
#[test]
fn gnomonic_projections_give_erfa_test_values() {
    let main = "\
def main():
    checks = 0
    xi, eta = tpxes(1.3, 1.55, 2.3, 1.5)
    checks += vvd(xi, -0.01753200983236980595, 1e-15, \"tpxes\", \"xi\")
    checks += vvd(eta, 0.05962940005778712891, 1e-15, \"tpxes\", \"eta\")
    a, b = tpsts(-0.03, 0.07, 2.3, 1.5)
    checks += vvd(a, 0.7596127167359629775, 1e-14, \"tpsts\", \"ra\")
    checks += vvd(b, 1.540864645109263028, 1e-13, \"tpsts\", \"dec\")
    a1, b1, a2, b2 = tpors(-0.03, 0.07, 1.3, 1.5)
    checks += vvd(a1, 1.736621577783208748, 1e-13, \"tpors\", \"az1\")
    checks += vvd(b1, 1.436736561844090323, 1e-13, \"tpors\", \"bz1\")
    checks += vvd(a2, 4.004971075806584490, 1e-13, \"tpors\", \"az2\")
    checks += vvd(b2, 1.565084088476417917, 1e-13, \"tpors\", \"bz2\")
    print(checks, \"checks passed\")
    one1, one2, one3, one4 = tpors(0.01, 0.02, 1.0, 0.5)
    print(isnan(one1), isnan(one2), isnan(one3), isnan(one4))
    none1, none2, none3, none4 = tpors(0.5, 0.0, 1.0, 1.5)
    print(isnan(none1), isnan(none2), isnan(none3), isnan(none4))
";
    prints(
        "erfa-gnomonic-projections",
        &program("from erfa import tpors, tpsts, tpxes\nfrom math import isnan", main),
        "8 checks passed\nFalse False True True\nTrue True True True\n",
    )
    .unwrap();
}

/// The vector forms `tpxev`, `tpstv` and `tporv` give ERFA's values for its own test
/// arguments, each direction built from its angles as ERFA's `eraS2c` builds it.
#[test]
fn gnomonic_projections_of_vectors_give_erfa_test_values() {
    let main = "\
Vector = Fixed[f64, (3,)]


def direction(a: f64, b: f64) -> Vector:
    return Vector(cos(a) * cos(b), sin(a) * cos(b), sin(b))


def main():
    checks = 0
    xi, eta = tpxev(direction(1.3, 1.55), direction(2.3, 1.5))
    checks += vvd(xi, -0.01753200983236980595, 1e-15, \"tpxev\", \"xi\")
    checks += vvd(eta, 0.05962940005778712891, 1e-15, \"tpxev\", \"eta\")
    v = tpstv(-0.03, 0.07, direction(2.3, 1.5))
    checks += vvd(v[0], 0.02170030454907376677, 1e-15, \"tpstv\", \"x\")
    checks += vvd(v[1], 0.02060909590535367447, 1e-15, \"tpstv\", \"y\")
    checks += vvd(v[2], 0.9995520806583523804, 1e-14, \"tpstv\", \"z\")
    first, second = tporv(-0.03, 0.07, direction(1.3, 1.5))
    checks += vvd(first[0], -0.02206252822366888610, 1e-15, \"tporv\", \"x1\")
    checks += vvd(first[1], 0.1318251060359645016, 1e-14, \"tporv\", \"y1\")
    checks += vvd(first[2], 0.9910274397144543895, 1e-14, \"tporv\", \"z1\")
    checks += vvd(second[0], -0.003712211763801968173, 1e-16, \"tporv\", \"x2\")
    checks += vvd(second[1], -0.004341519956299836813, 1e-16, \"tporv\", \"y2\")
    checks += vvd(second[2], 0.9999836852110587012, 1e-14, \"tporv\", \"z2\")
    print(checks, \"checks passed\")
    one, other = tporv(0.01, 0.02, direction(1.0, 0.5))
    print(isnan(one[0]), isnan(other[0]), isnan(other[1]), isnan(other[2]))
    none, nothing = tporv(0.5, 0.0, direction(1.0, 1.5))
    print(isnan(none[0]), isnan(none[2]), isnan(nothing[0]))
";
    prints(
        "erfa-gnomonic-vectors",
        &program("from erfa import tporv, tpstv, tpxev\nfrom math import cos, isnan, sin", main),
        "11 checks passed\nFalse True True True\nTrue True True\n",
    )
    .unwrap();
}

/// The long-term poles `ltpecl` and `ltpequ` give ERFA's values for its own test epochs,
/// 1501 BC and 2501 BC.
#[test]
fn long_term_poles_give_erfa_test_values() {
    let main = "\
def main():
    checks = 0
    ecliptic = ltpecl(-1500.0)
    checks += vvd(ecliptic[0], 0.4768625676477096525e-3, 1e-14, \"ltpecl\", \"vec1\")
    checks += vvd(ecliptic[1], -0.4052259533091875112, 1e-14, \"ltpecl\", \"vec2\")
    checks += vvd(ecliptic[2], 0.9142164401096448012, 1e-14, \"ltpecl\", \"vec3\")
    equator = ltpequ(-2500.0)
    checks += vvd(equator[0], -0.3586652560237326659, 1e-14, \"ltpequ\", \"veq1\")
    checks += vvd(equator[1], -0.1996978910771128475, 1e-14, \"ltpequ\", \"veq2\")
    checks += vvd(equator[2], 0.9118552442250819624, 1e-14, \"ltpequ\", \"veq3\")
    print(checks, \"checks passed\")
";
    prints(
        "erfa-long-term-poles",
        &program("from erfa import ltpecl, ltpequ", main),
        "6 checks passed\n",
    )
    .unwrap();
}

/// `hd2ae` and `hd2pa`, from hour angle and declination to azimuth, elevation and parallactic
/// angle, give ERFA's values for its own test arguments.
#[test]
fn horizon_coordinates_give_erfa_test_values() {
    let main = "\
def main():
    checks = 0
    az, el = hd2ae(1.1, 1.2, 0.3)
    checks += vvd(az, 5.916889243730066194, 1e-13, \"hd2ae\", \"a\")
    checks += vvd(el, 0.4472186304990486228, 1e-14, \"hd2ae\", \"e\")
    checks += vvd(hd2pa(1.1, 1.2, 0.3), 1.906227428001995580, 1e-13, \"hd2pa\", \"q\")
    print(checks, \"checks passed\")
";
    prints(
        "erfa-horizon-coordinates",
        &program("from erfa import hd2ae, hd2pa", main),
        "3 checks passed\n",
    )
    .unwrap();
}
