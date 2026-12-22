//! Arguments at the edge of their type give a result, a named panic or an error, never a hang,
//! a crash or a wrong count (Neon's issues #1254, #1327, #1479, #1496, #1295, #1296, #1459,
//! #1460, #1263, #1258, #1293, #1294, #1468, #1469 and #2001 to #2003). Each case used to overflow
//! an integer inside the library or the generated code, loop for ever, or ask for an array no
//! machine has.
use super::{BARYON, baryon_build, package, panic_report, program_command, stderr};
use std::process::Command;

/// A `range` whose next value would pass the largest `i64` stops instead of wrapping around
/// and counting again, in debug and release builds, with and without `simd` (roadmap
/// 1.9.909). Steps of one keep their single exit.
#[test]
fn a_range_stops_where_its_next_value_would_overflow() {
    let directory = package("extreme-range", &[("main.byn", RANGES)]).unwrap();
    for arguments in [&["run"][..], &["run", "--release"]] {
        let ran = Command::new(BARYON)
            .args(arguments)
            .arg(directory.join("package"))
            .output()
            .unwrap();
        assert!(ran.status.success(), "{}", stderr(&ran));
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            "10\n10\n2\n2\n2\n[9223372036854775800, 9223372036854775803, 9223372036854775806]\n\
             [0, 3, 6, 9] [10, 6, 2]\n"
        );
    }
}

/// Loops over ranges with huge steps, forward and backward.
const RANGES: &str = "\
def main():
    c = 0
    for i in range(0, 9223372036854775807, 1000000000000000000):
        c += 1
    print(c)
    c = 0
    for i in simd(range(0, 9223372036854775807, 1000000000000000000)):
        c += 1
    print(c)
    c = 0
    for i in range(10, -9223372036854775800, -9223372036854775800):
        c += 1
    print(c)
    c = 0
    for i in simd(range(10, -9223372036854775800, -9223372036854775800)):
        c += 1
    print(c)
    c = 0
    for i in range(0, 9223372036854775807, 4611686018427387904):
        c += 1
    print(c)
    print([i for i in range(9223372036854775800, 9223372036854775807, 3)])
    print([i for i in range(0, 10, 3)], [i for i in range(10, 0, -4)])
";

/// Library functions given huge or infinite arguments answer as `NumPy`, Python and `SciPy` do:
/// `round` with a huge number of decimals (roadmap 1.9.874), `zlib` with the smallest `wbits`
/// (1.9.1076), `a85encode` with the largest `wrapcol` (1.9.1087), `perm` and `zeta` far out
/// (1.9.939, 1.9.940), `quad` with an infinite or NaN frequency (1.9.1059) or the largest
/// `maxp1` (1.9.1060), and spheroidal and complex Bessel functions past their ranges (1.9.937,
/// 1.9.938).
#[test]
fn library_functions_answer_for_huge_arguments() {
    let directory = package("extreme-library", &[("main.byn", LIBRARY)]).unwrap();
    let (built, executable) = baryon_build(&directory).unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = program_command(&executable).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[nan nan] [nan nan] [nan nan] [1.234   inf]\n\
         OSError: OSError(kind=ErrorKind.INVALID_DATA, errno=0, strerror='Error -2 while \
         preparing to decompress data: inconsistent stream state', filename='')\n\
         2\n\
         inf nan\n\
         (nan, nan)\n\
         (nan, nan)\n\
         (9.999000099990122e-05, 2.3420840332497976e-09)\n\
         nan nan (nan, nan)\n\
         (nan+nanj) (-0.973020320888058-1.1600029997916974j)\n"
    );
}

/// One call of each library function at the edge of its arguments.
const LIBRARY: &str = r#"import zlib
from base64 import a85encode
from integrate import IntegrationError, quad
from math import exp, inf, nan
from special import kv, obl_cv, perm, pro_ang1, pro_cv, zeta


def decay(x: f64) -> f64:
    return exp(-x)


def main() -> Raises[None, IntegrationError]:
    a = Array([1.234, 5.678])
    print(a.round(1000), a.round(-1000), a.round(9223372036854775807), a.round(308))
    try:
        _ = zlib.decompress(Array.zeros(0, u8), wbits=-9223372036854775808)
    except OSError as e:
        print("OSError:", e)
    print(len(a85encode(Array([u8(65)]), wrapcol=9223372036854775807)))
    print(perm(1.0e300, 2.0), zeta(2.0, -1.0e15 + 0.5))
    for w in [inf, nan]:
        print(quad(decay, 0.0, inf, weight="cos", wvar=w))
    print(quad(decay, 0.0, 100.0, weight="cos", wvar=100.0, maxp1=9223372036854775807))
    print(pro_cv(0.0, 0.0, 1.0e200), obl_cv(0.0, 0.0, 1.0e8), pro_ang1(0.0, 0.0, 1.0e8, 0.5))
    print(kv(1.0e20, complex(1.0, 1.0)), kv(2.5, complex(1.0, 1.0)))
"#;

/// Library calls that `SciPy` or matplotlib refuse with a `ValueError`, or whose run never ends
/// there, panic with a message instead of overflowing or hanging: an infinite `t_span`
/// (roadmap 1.9.918), a plot whose limits are a range wider than any float (1.9.913), a
/// B-spline or interpolating spline of the largest degree (1.9.1069), and derivatives and
/// antiderivatives of the largest or smallest order (1.9.1068). So do a histogram of the most
/// bins (1.9.1377) and, in a debug build, a count of `enumerate` past the largest `int`
/// (1.9.1375).
#[test]
fn library_calls_past_any_size_panic_with_a_message() {
    for (name, program, first) in &PANICS {
        let directory = package(name, &[("main.byn", program)]).unwrap();
        let (built, executable) = baryon_build(&directory).unwrap();
        assert!(built.status.success(), "{name}: {}", stderr(&built));
        let ran = program_command(&executable).output().unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}: {}", stderr(&ran));
        let report = panic_report(&ran);
        assert_eq!(report.lines().next(), Some(*first), "{name}");
    }
}

/// Each program that panics: its package name, its text and the first line of its report.
const PANICS: [(&str, &str, &str); 13] = [
    (
        "extreme-t-span",
        "\
import integrate
from math import inf


def rhs(t: f64, y: Array[f64, 1]) -> Array[f64, 1]:
    return -y


def main():
    solution = integrate.solve_ivp(rhs, (inf, 0.0), Array([1.0]))
    print(solution.status)
",
        "panic: assertion failed: isfinite(t0) and isfinite(t_bound), \
         \"`t_span` must hold finite times.\"",
    ),
    (
        "extreme-plot-limits",
        "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot(Array([0.0, 1.0]), Array([-1e308, 1e308]))
    ax.savefig(\"never.png\")
",
        "panic: assertion failed: isfinite(high - low), \"arange: cannot compute length\"",
    ),
    (
        "extreme-spline-degree",
        "\
from interpolate import BSpline


def main():
    print(BSpline(Array([0.0, 1.0]), Array([1.0, 2.0]), 9223372036854775807).k)
",
        "panic: assertion failed: (len(t) - 2) // 2 >= k, f\"Need at least {2 * k + 2} knots for degree {k}\"",
    ),
    (
        "extreme-spline-degree-no-knots",
        "\
from interpolate import BSpline


def main():
    print(BSpline(Array.zeros(0), Array.zeros(0), 9223372036854775807).k)
",
        "panic: assertion failed: (len(t) - 2) // 2 >= k, f\"Need at least {2 * k + 2} knots for degree {k}\"",
    ),
    (
        "extreme-histogram-bins",
        "\
import stats


def main():
    print(stats.histogram(Array([0.0, 1.0]), 9223372036854775807))
",
        "panic: assertion failed: bins < 9223372036854775807, \"histogram needs fewer bins\"",
    ),
    (
        "extreme-enumerate-start",
        "\
def main():
    start = 9223372036854775807
    for i, x in enumerate([10, 20], start=start):
        print(i, x)
",
        "panic: integer overflow in `+`",
    ),
    (
        "extreme-ppoly-derivative",
        "\
from interpolate import PPoly


def main():
    p = PPoly(Array([[1.0, 2.0], [3.0, 4.0]]), Array([0.0, 1.0, 2.0]))
    print(p.antiderivative(1)(1.5))
    derivative = p.derivative(-9223372036854775807 - 1)
    print(derivative.c.shape)
",
        "panic: assertion failed: nu != -9223372036854775807 - 1, \
         \"Maximum allowed dimension exceeded\"",
    ),
    (
        "extreme-ppoly-antiderivative",
        "\
from interpolate import PPoly


def main():
    p = PPoly(Array([[1.0, 2.0], [3.0, 4.0]]), Array([0.0, 1.0, 2.0]))
    antiderivative = p.antiderivative(9223372036854775807)
    print(antiderivative.c.shape)
",
        "panic: assertion failed: nu <= 9223372036854775807 - k, \
         \"Maximum allowed dimension exceeded\"",
    ),
    (
        "extreme-spline-antiderivative",
        "\
from interpolate import BSpline


def main():
    b = BSpline(Array([0.0, 0.0, 1.0, 2.0, 2.0]), Array([1.0, 2.0, 3.0]), 1)
    print(b.derivative(1)(0.5), b.antiderivative(1)(1.5))
    antiderivative = b.antiderivative(-9223372036854775807 - 1)
    print(antiderivative.k)
",
        "panic: assertion failed: nu <= k, \
         f\"Order of derivative (n = {nu}) must be <= order of spline (k = {k})\"",
    ),
    (
        "extreme-interpolation-degree",
        "\
from interpolate import make_interp_spline


def main():
    x = Array([0.0, 1.0, 2.0])
    y = Array([1.0, 2.0, 3.0])
    print(make_interp_spline(x, y, k=2)(1.5))
    spline = make_interp_spline(x, y, k=9223372036854775807)
    print(spline.k)
",
        "panic: assertion failed: t is not None or k <= (9223372036854775807 - n) // 2, \
         ( \"Maximum allowed dimension exceeded\" )",
    ),
    (
        "extreme-interpolation-knots",
        "\
from interpolate import make_interp_spline


def main():
    x = Array([0.0, 1.0, 2.0])
    t = Array([0.0, 0.0, 1.0, 2.0, 2.0])
    spline = make_interp_spline(x, x, k=9223372036854775807, t=t)
    print(spline.k)
",
        "panic: assertion failed: m - n - 1 >= k, f\"Got {m} knots, need at least {n + k + 1}.\"",
    ),
    (
        "extreme-spline-derivative",
        "\
from interpolate import BSpline


def main():
    t = Array([0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0])
    b = BSpline(t, Array([1.0, 2.0, 3.0, 4.0]), 3)
    derivative = b.derivative(-9223372036854775807 - 1)
    print(derivative.c)
",
        "panic: assertion failed: nu != -9223372036854775807 - 1, \
         \"Maximum allowed dimension exceeded\"",
    ),
    (
        "extreme-smoothing-derivative",
        "\
from interpolate import UnivariateSpline


def main():
    x = Array([0.0, 1.0, 2.0, 3.0])
    spline = UnivariateSpline(x, x * x, k=1)
    print(spline.derivative(-1)(1.5), spline.antiderivative(-1)(1.5))
    print(spline.derivative(-9223372036854775807 - 1)(1.5))
",
        "panic: assertion failed: n != -9223372036854775807 - 1, \
         \"Maximum allowed dimension exceeded\"",
    ),
];
