//! `solve_ivp` with `method="Radau"` and `method="BDF"` (roadmap 3.19.11), built and run against
//! `SciPy` 1.18.1: Robertson's chemical reaction and van der Pol's equation in an `Array`, a
//! `Fixed` or an `f64` state, forward and backward, an empty interval, the Jacobian from finite
//! differences and from `jac=`, `t_eval=`, `dense_output=`, `events=`, and the method chosen at
//! run time.
//!
//! Each run takes `SciPy`'s steps, so its counts of times, calls, Jacobians and factorizations
//! are `SciPy`'s exactly. Its numbers are compared to a relative 1e-8, `DOP853`'s bound (see
//! [`super::solve_ivp_dop853`]), and only at times the program fixes. A step's own time depends
//! on an error estimate that is a small difference of large terms, so the last bit of `fun`
//! moves it by up to 1e-5, in `SciPy` as here. For the same reason van der Pol's equation stops
//! before its first jump, past which `SciPy`'s own counts change with the last bit of `fun`.
//!
//! The expected lines were printed by the program below with `SciPy`'s functions, where `rober`,
//! `vdp`, `decay` and `half` are the functions of [`PROGRAM`], `rj` is `rober_jacobian`, and
//! `show` prints the counts, the last time and state, then `sol` at each time after it:
//!
//! ```text
//! y0, v0, grid = [1, 0, 0], [2, 0], [.5, 4, 40, 1000]
//! for m in ["Radau", "BDF"]:
//!     fine = dict(method=m, rtol=1e-6, atol=1e-9)
//!     show(solve_ivp(rober, (0, 1000), y0, m))
//!     show(solve_ivp(rober, (0, 1000), y0, dense_output=True, **fine), .5, 40)
//!     r = solve_ivp(rober, (0, 1000), y0, t_eval=grid, jac=rj, **fine)    # counts, r.y.ravel()
//!     show(solve_ivp(decay, (0, 5), [3], m, args=(500,), dense_output=True), 2.5)
//!     show(solve_ivp(decay, (5, 0), [.2], m, args=(-50,), first_step=.01, max_step=.5))
//!     show(solve_ivp(vdp, (0, 100), v0, m, args=(1000,), rtol=1e-4, atol=1e-7))
//!     r = solve_ivp(rober, (0, 1000), y0, events=half, **fine)    # counts, r.t_events[0]
//!     show(solve_ivp(vdp, (2, 2), v0, m, args=(1,)))
//! ```

use super::{baryon_build, package, stderr};
use std::process::Command;

/// `SciPy`'s line for each run: status, times reported, calls of `fun`, Jacobians, LU
/// factorizations, then the run's numbers.
const SCIPY: &str = "\
0 27 265 15 64 1000.0 0.33688292864892816 2.013758108527665e-06 0.6631150575929631\n\
0 104 846 27 138 1000.0 0.33687453939418655 2.0137023929317393e-06 0.663123446903421 \
    0.9817917736543331 3.328091101022308e-05 0.01817494543465676 0.7158270590987468 \
    9.185533482291384e-06 0.28416375536777133\n\
0 4 846 27 138 0.9817917736543362 0.9055186868219575 0.71582705909865 0.3368745393944656 \
    3.328091101022301e-05 2.2404757929186658e-05 9.185533482289417e-06 2.0137023929143044e-06 \
    0.018174945434653214 0.09445890842011315 0.2841637553678676 0.6631234469031412\n\
0 15 106 1 24 5.0 0.1667237829667106 0.28644843439195455\n\
0 18 120 1 34 0.0 0.9807613663799511\n\
0 18 128 1 30 100.0 1.9313613235187965 -0.0007074173689525936\n\
0 104 846 27 138 268.3247861314348\n\
0 2 1 1 0 2.0 2.0 0.0\n\
0 66 163 7 25 1000.0 0.3371220145525158 2.0158650528617323e-06 0.6628759695824311\n\
0 196 528 7 45 1000.0 0.3368756668436151 2.0137124367760483e-06 0.6631223194439488 \
    0.9817917579785482 3.32809077244947e-05 0.018174961113727316 0.7158277651757757 \
    9.185561892986544e-06 0.28416304926233144\n\
0 4 528 7 45 0.9817917579785478 0.9055187805097932 0.7158277651757119 0.3368756668437866 \
    3.3280907724503466e-05 2.2404768825283505e-05 9.185561892982713e-06 2.0137124367776128e-06 \
    0.018174961113727874 0.09445881472138148 0.2841630492623949 0.663122319443777\n\
0 58 132 3 18 5.0 0.1667218905292241 0.2858909742131472\n\
0 33 92 2 11 0.0 0.9806913939844337\n\
0 48 98 2 17 100.0 1.9312874485890397 -0.0007074644201677887\n\
0 196 528 7 45 268.32699107743383\n\
0 2 1 1 0 2.0 2.0 0.0";

/// The runs of [`SCIPY`] in its order, then the first run of each method with the method held in
/// a variable.
const PROGRAM: &str = "\
from integrate import OdeResult, solve_ivp

Vec3 = Fixed[f64, (3,)]


def rober(t: f64, y: Array[f64, 1]) -> Array[f64, 1]:
    a = 0.04 * y[0]
    b = 1e4 * y[1] * y[2]
    c = 3e7 * y[1] * y[1]
    return Array([-a + b, a - b - c, c])


def rober_fixed(t: f64, y: Vec3) -> Vec3:
    a = 0.04 * y[0]
    b = 1e4 * y[1] * y[2]
    c = 3e7 * y[1] * y[1]
    return Vec3(-a + b, a - b - c, c)


def rober_jacobian(t: f64, y: Array[f64, 1]) -> Array[f64, 2]:
    return Array([
        [-0.04, 1e4 * y[2], 1e4 * y[1]],
        [0.04, -1e4 * y[2] - 6e7 * y[1], -1e4 * y[1]],
        [0.0, 6e7 * y[1], 0.0],
    ])


def vdp(t: f64, y: Array[f64, 1], mu: f64) -> Array[f64, 1]:
    return Array([y[1], mu * (1.0 - y[0] * y[0]) * y[1] - y[0]])


def decay(t: f64, y: f64, k: f64) -> f64:
    return -k * (y - 1.0 / (1.0 + t))


def half(t: f64, y: Array[f64, 1]) -> f64:
    return y[0] - 0.5


def counts(r: OdeResult) -> str:
    return f\"{r.status} {len(r.t)} {r.nfev} {r.njev} {r.nlu}\"


def numbers(r: Owned[OdeResult], times: list[f64]) -> str:
    # The last time and state, then the continuous solution at each of `times`.
    last = len(r.t) - 1
    line = f\"{counts(r)} {r.t[last]}\"
    for i in range(r.y.shape[0]):
        line += f\" {r.y[i, last]}\"
    sol = r.sol
    if sol is not None:
        for t in times:
            state = sol(t)
            for i in range(len(state)):
                line += f\" {state[i]}\"
    return line


def on_grid(r: OdeResult) -> str:
    line = counts(r)
    for i in range(r.y.shape[0]):
        for j in range(len(r.t)):
            line += f\" {r.y[i, j]}\"
    return line


def crossings(r: Owned[OdeResult]) -> str:
    line = counts(r)
    times = r.t_events
    if times is not None:
        for t in times[0]:
            line += f\" {t}\"
    return line


def main():
    y0 = Array([1.0, 0.0, 0.0])
    v0 = Array([2.0, 0.0])
    grid = Array([0.5, 4.0, 40.0, 1000.0])
    print(numbers(solve_ivp(rober, (0.0, 1000.0), y0, \"Radau\"), []))
    fine = solve_ivp(
        rober_fixed, (0.0, 1000.0), Vec3(1.0, 0.0, 0.0), \"Radau\", dense_output=True, rtol=1e-6,
        atol=1e-9
    )
    print(numbers(fine, [0.5, 40.0]))
    known = solve_ivp(
        rober, (0.0, 1000.0), y0, method=\"Radau\", t_eval=grid, jac=rober_jacobian, rtol=1e-6,
        atol=1e-9
    )
    print(on_grid(known))
    single = solve_ivp(decay, (0.0, 5.0), 3.0, \"Radau\", args=(500.0,), dense_output=True)
    print(numbers(single, [2.5]))
    back = solve_ivp(
        decay, (5.0, 0.0), 0.2, \"Radau\", args=(-50.0,), first_step=0.01, max_step=0.5
    )
    print(numbers(back, []))
    swing = solve_ivp(vdp, (0.0, 100.0), v0, \"Radau\", args=(1000.0,), rtol=1e-4, atol=1e-7)
    print(numbers(swing, []))
    marked = solve_ivp(
        rober, (0.0, 1000.0), y0, method=\"Radau\", events=half, rtol=1e-6, atol=1e-9
    )
    print(crossings(marked))
    print(numbers(solve_ivp(vdp, (2.0, 2.0), v0, \"Radau\", args=(1.0,)), []))
    print(numbers(solve_ivp(rober, (0.0, 1000.0), y0, \"BDF\"), []))
    fine = solve_ivp(
        rober_fixed, (0.0, 1000.0), Vec3(1.0, 0.0, 0.0), \"BDF\", dense_output=True, rtol=1e-6,
        atol=1e-9
    )
    print(numbers(fine, [0.5, 40.0]))
    known = solve_ivp(
        rober, (0.0, 1000.0), y0, method=\"BDF\", t_eval=grid, jac=rober_jacobian, rtol=1e-6,
        atol=1e-9
    )
    print(on_grid(known))
    single = solve_ivp(decay, (0.0, 5.0), 3.0, \"BDF\", args=(500.0,), dense_output=True)
    print(numbers(single, [2.5]))
    back = solve_ivp(
        decay, (5.0, 0.0), 0.2, \"BDF\", args=(-50.0,), first_step=0.01, max_step=0.5
    )
    print(numbers(back, []))
    swing = solve_ivp(vdp, (0.0, 100.0), v0, \"BDF\", args=(1000.0,), rtol=1e-4, atol=1e-7)
    print(numbers(swing, []))
    marked = solve_ivp(
        rober, (0.0, 1000.0), y0, method=\"BDF\", events=half, rtol=1e-6, atol=1e-9
    )
    print(crossings(marked))
    print(numbers(solve_ivp(vdp, (2.0, 2.0), v0, \"BDF\", args=(1.0,)), []))
    for name in [\"Radau\", \"BDF\"]:
        try:
            print(numbers(solve_ivp(rober, (0.0, 1000.0), y0, name), []))
        except ValueError as error:
            print(error.message)
";

/// Asserts that `found` has the lines of `expected`, the five counts of each exactly and the
/// numbers after them to a relative `tolerance`.
fn agree(expected: &[&str], found: &str, tolerance: f64) {
    assert_eq!(expected.len(), found.lines().count(), "{found}");
    for (expected, line) in expected.iter().zip(found.lines()) {
        let expected: Vec<&str> = expected.split(' ').collect();
        let line: Vec<&str> = line.split(' ').collect();
        assert_eq!(expected.len(), line.len(), "{found}");
        assert_eq!(expected[..5], line[..5], "{found}");
        for (want, got) in expected[5..].iter().zip(&line[5..]) {
            let want: f64 = want.parse().unwrap_or(f64::NAN);
            let got: f64 = got.parse().unwrap_or(f64::NAN);
            assert!(
                (want - got).abs() <= tolerance * want.abs(),
                "{want} {got}
{found}"
            );
        }
    }
}

/// Radau and BDF take `SciPy`'s steps: every count matches exactly, and the numbers to 1e-8. A
/// method held in a variable gives the same run as one written in the call.
#[test]
fn radau_and_bdf_take_scipys_steps() {
    let directory = package("solve-ivp-stiff", &[("main.byn", PROGRAM)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    let mut expected: Vec<&str> = SCIPY.lines().collect();
    expected.extend([expected[0], expected[expected.len() / 2]]);
    agree(&expected, &String::from_utf8_lossy(&ran.stdout), 1e-8);
}

/// The errors of a program that calls `solve_ivp` on `decay`, as `call` writes it.
fn errors_of(name: &str, call: &str) -> std::io::Result<String> {
    let program = format!(
        "\
from integrate import solve_ivp


def decay(t: f64, y: f64) -> f64:
    return -y


def slope(t: f64, y: f64) -> f64:
    return -1.0


def main():
    r = solve_ivp(decay, (0.0, 1.0), 1.0, {call})
    print(r.nfev)
"
    );
    let directory = package(name, &[("main.byn", &program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success());
    Ok(stderr(&output))
}

/// `jac=` is refused, with the reason, for a method that uses no Jacobian, with the method
/// passed by position, and beside `events=`.
#[test]
fn a_jacobian_that_cannot_be_used_is_a_compile_error() {
    assert_eq!(
        errors_of("solve-ivp-jac-rk45", "method=\"RK45\", jac=slope").unwrap(),
        "\
error: `jac=` is for the methods that use a Jacobian
  --> main.byn:13:62
   |
13 |     r = solve_ivp(decay, (0.0, 1.0), 1.0, method=\"RK45\", jac=slope)
   |                                                              ^^^^^ not used by this method
   = note: write `method=\"Radau\"` or `method=\"BDF\"` in the call, or leave out `jac=`

"
    );
    assert_eq!(
        errors_of("solve-ivp-jac-position", "\"Radau\", jac=slope").unwrap(),
        "\
error: with `jac=`, `solve_ivp` takes `method` and the arguments after it by keyword
  --> main.byn:13:43
   |
13 |     r = solve_ivp(decay, (0.0, 1.0), 1.0, \"Radau\", jac=slope)
   |                                           ^^^^^^^ passed by position
   = note: the Jacobian takes the fourth place

"
    );
    assert_eq!(
        errors_of(
            "solve-ivp-jac-events",
            "method=\"BDF\", jac=slope, events=slope"
        )
        .unwrap(),
        "\
error: `solve_ivp` does not take `jac=` and `events=` together yet
  --> main.byn:13:75
   |
13 |     r = solve_ivp(decay, (0.0, 1.0), 1.0, method=\"BDF\", jac=slope, events=slope)
   |                                                                           ^^^^^ with `jac=`
   = note: leave out `jac=`: the Jacobian then comes from finite differences

"
    );
}

/// A Jacobian whose shape is not that of the state panics.
#[test]
fn a_jacobian_of_the_wrong_shape_panics() {
    let program = "\
from integrate import solve_ivp


def decay(t: f64, y: f64) -> f64:
    return -y


def slope(t: f64, y: f64) -> Array[f64, 2]:
    return Array([[-1.0, 0.0]])


def main():
    r = solve_ivp(decay, (0.0, 1.0), 1.0, method=\"BDF\", jac=slope)
    print(r.nfev)
";
    let directory = package("solve-ivp-jac-shape", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101), "{ran:?}");
    assert!(
        stderr(&ran).starts_with(
            "panic: assertion failed: square, \"`jac` is expected to have shape (n, n), \
             with n = len(y0).\"\n"
        ),
        "{}",
        stderr(&ran)
    );
}
