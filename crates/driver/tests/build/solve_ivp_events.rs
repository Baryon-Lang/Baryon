//! `solve_ivp` with `events=` (roadmap 3.19.9), built and run against `SciPy` 1.18.1, in the
//! form card 73 chose: one event function returning an `f64` or a vector, with `terminal=` and
//! `direction=` on the call. The runs cover RK45 and DOP853, a `Fixed`, `Array` and `f64` state,
//! terminal counts above 1, directions, a backward run, `args=`, `t_eval=` and `dense_output=`
//! cut short by a terminal event, a method held in a variable, the one-event form, and a damped
//! pendulum whose first zero is found alike by a terminal and a non-terminal run.
//!
//! Each run takes `SciPy`'s steps, so the counts are `SciPy`'s exactly. The numbers differ from
//! `SciPy`'s in their last bits, as every `solve_ivp` run does (see [`super::solve_ivp`]), and are
//! compared to a relative 1e-9 with an absolute 1e-12 for states that are zero at an event. The
//! expected lines were printed by:
//!
//! ```text
//! from scipy.integrate import solve_ivp
//! def ev(f, terminal=None, direction=None):
//!     if terminal is not None: f.terminal = terminal
//!     if direction is not None: f.direction = direction
//!     return f
//! def show(r):
//!     print(r.status, r.nfev, len(r.t), r.success, float(r.t[-1]), float(r.y[0, -1]),
//!           float(r.y[1, -1]))
//!     for i, (te, ye) in enumerate(zip(r.t_events, r.y_events)):
//!         print(" event", i, len(te), ye.shape[0] if len(te) else 0, 2)
//!         for k in range(len(te)): print(" ", float(te[k]), float(ye[k, 0]), float(ye[k, 1]))
//! fall = lambda t, y: [y[1], -9.81]
//! spring = lambda t, y, w: [y[1], -w * w * y[0]]
//! height = lambda t, y: y[0]
//! speed = lambda t, y: y[1]
//! y0 = [10.0, 5.0]
//! show(solve_ivp(fall, (0, 10), y0, events=[ev(lambda t, y: y[0], 1, -1), speed]))
//! show(solve_ivp(spring, (0, 20), [1.0, 0.0], args=(1.5,),
//!                events=[ev(lambda t, y, w: y[0], 3), lambda t, y, w: y[1] - 0.5]))
//! show(solve_ivp(spring, (0, 20), [1.0, 0.0], 'DOP853', args=(1.5,),
//!                events=[ev(lambda t, y, w: y[0], None, 1.0),
//!                        ev(lambda t, y, w: y[1] - 0.5, None, -1.0)]))
//! show(solve_ivp(fall, (10, 0), y0, rtol=1e-8, events=[height, ev(lambda t, y: y[1], 2)]))
//! r = solve_ivp(fall, (0, 10), y0, 'DOP853', t_eval=[0, .5, 1, 1.5, 2, 2.5], dense_output=True,
//!               events=[ev(lambda t, y: y[0], 1, -1), speed])
//! show(r)
//! print(" sol", len(r.sol.ts), float(r.sol.ts[-1]), float(r.sol(1.0)[0]))
//! show(solve_ivp(fall, (0, 10), y0, events=[ev(lambda t, y: y[0], 1), ev(lambda t, y: y[1], 1)]))
//! show(solve_ivp(lambda t, y: [y[1], -y[0]], (0, 10), [1.0, 0.0],
//!                events=ev(lambda t, y: y[0], True, -1.0)))
//! q = solve_ivp(lambda t, y, k: -k * y, (0, 5), [2.0], args=(0.5,),
//!               events=ev(lambda t, y, k: y[0] - 1.0, True))
//! print(q.status, q.nfev, len(q.t), float(q.t[-1]), float(q.y[0, -1]))
//! import numpy as np
//! pendulum = lambda t, y: [y[1], -np.sin(y[0]) - 0.1 * y[1]]
//! show(solve_ivp(pendulum, (0, 30), [1.0, 0.0], events=ev(lambda t, y: y[0], True)))
//! show(solve_ivp(pendulum, (0, 30), [1.0, 0.0], events=lambda t, y: y[0]))
//! ```

use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// `SciPy`'s lines: for each run its status, calls of `fun`, steps kept, success, last time and
/// last state, then each event's count, its array shapes and each occurrence's time and state.
const SCIPY: &str = "\
1 20 4 True 2.02576900653033 1.0658141036401503e-14 -14.87279395406254
 event 0 1 1 2
  2.02576900653033 1.0658141036401503e-14 -14.87279395406254
 event 1 1 1 2
  0.5096839959225276 11.27420998980632 2.6645352591003757e-15
1 74 13 True 5.234588706814212 -2.220446049250313e-16 -1.500492648333791
 event 0 3 3 2
  1.0470551983947554 2.220446049250313e-16 -1.4999549927065259
  3.1407909515119505 1.1657341758564144e-15 1.5002243188739104
  5.234588706814212 -2.220446049250313e-16 -1.500492648333791
 event 1 2 2 2
  2.3204078765017724 -0.9427874578838437 0.5000000000000007
  3.9613003213674314 0.9431082455274087 0.49999999999999944
0 227 18 True 20.0 0.15249308783773247 1.4791616117577293
 event 0 5 5 2
  3.1419162509711343 3.3306690738754696e-16 1.4997806212436646
  7.330700818540777 -4.440892098500626e-16 1.4988976448587867
  11.517978619232238 3.3306690738754696e-16 1.497927765609158
  15.709097855374733 9.992007221626409e-16 1.498596765289935
  19.8977159330153 6.356026815979021e-15 1.4967434294332695
 event 1 4 4 2
  3.962294259051204 0.9424330326701538 0.4999999999999998
  8.15009297324266 0.941427102901183 0.4999999999999991
  12.34023392540239 0.941674739090127 0.5000000000000013
  16.52890236947245 0.940895425443645 0.5000000000000022
0 26 5 True 0.0 -530.4999999999995 103.10000000000002
 event 0 1 1 2
  8.993598985314723 -8.881784197001252e-15 14.872793954062573
 event 1 0 0 2
1 32 5 True 2.0 0.379999999999983 -14.619999999999969
 event 0 1 1 2
  2.0257690065303318 -1.7763568394002505e-15 -14.872793954062526
 event 1 1 1 2
  0.5096839959225286 11.274209989806318 -2.220446049250313e-15
 sol 3 2.0257690065303318 10.09499999999998
1 14 3 True 0.5096839959225276 11.27420998980632 2.6645352591003757e-15
 event 0 0 0 2
 event 1 1 1 2
  0.5096839959225276 11.27420998980632 2.6645352591003757e-15
1 32 6 True 1.5706210868323984 0.0 -1.0000193025336976
 event 0 1 1 2
  1.5706210868323984 0.0 -1.0000193025336976
1 20 4 1.386266089789921 1.0
1 38 6 True 1.7322505102013876 -1.1102230246251565e-16 -0.8818509633680638
 event 0 1 1 2
  1.7322505102013876 -1.1102230246251565e-16 -0.8818509633680638
0 236 36 True 30.0 -0.10518302328511318 0.19391006769854827
 event 0 9 9 2
  1.7322505102013876 -1.1102230246251565e-16 -0.8818509633680638
  5.019898484482309 2.0816681711721685e-16 0.7500529954522197
  8.265534020138107 2.7755575615628914e-16 -0.6388876191159878
  11.482142436296039 0.0 0.5445026654545262
  14.677820401890841 -1.6653345369377348e-16 -0.4644759489089918
  17.8594678422592 6.38378239159465e-16 0.3962518604743084
  21.031015148857108 4.440892098500626e-16 -0.33813893452819616
  24.194879027997132 3.0531133177191805e-16 0.2887556057785405
  27.353696136852893 -3.608224830031759e-16 -0.24656793497183263";

/// Asserts that each line of `output` matches the line of `expected` at its place: words that
/// are not numbers, and whole numbers, exactly, and other numbers to a relative `tolerance`
/// plus an absolute 1e-12.
fn agree(expected: &str, output: &str, tolerance: f64) {
    assert_eq!(expected.lines().count(), output.lines().count(), "{output}");
    for (want, got) in expected.lines().zip(output.lines()) {
        let wanted: Vec<&str> = want.split_whitespace().collect();
        let found: Vec<&str> = got.split_whitespace().collect();
        assert_eq!(wanted.len(), found.len(), "{want}\n{got}");
        for (&want_word, &got_word) in wanted.iter().zip(&found) {
            let whole = !want_word.contains(['.', 'e']);
            match (want_word.parse::<f64>(), got_word.parse::<f64>()) {
                (Ok(want_number), Ok(got_number)) if !whole => assert!(
                    (want_number - got_number).abs() <= tolerance * want_number.abs() + 1e-12,
                    "{want}\n{got}"
                ),
                _ => assert_eq!(want_word, got_word, "{want}\n{got}"),
            }
        }
    }
}

/// Each run finds `SciPy`'s events, stops where `SciPy` stops, and reports `SciPy`'s times and
/// states, with each event's times in `t_events[i]` and its states in the rows of
/// `y_events[i]`.
#[test]
fn events_match_scipy() {
    let program = "\
from math import sin
from integrate import OdeResult, solve_ivp

Vec2 = Fixed[f64, (2,)]


def fall(t: f64, y: Vec2) -> Vec2:
    return Vec2(y[1], -9.81)


def marks(t: f64, y: Vec2) -> Vec2:
    return Vec2(y[0], y[1])


def spring(t: f64, y: Vec2, w: f64) -> Vec2:
    return Vec2(y[1], -w * w * y[0])


def crossings(t: f64, y: Vec2, w: f64) -> Vec2:
    return Vec2(y[0], y[1] - 0.5)


def decay(t: f64, y: f64, k: f64) -> f64:
    return -k * y


def half(t: f64, y: f64, k: f64) -> f64:
    return y - 1.0


def wave(t: f64, y: Array[f64, 1]) -> Array[f64, 1]:
    dy: Array[f64, 1] = Array.zeros(2)
    dy[0] = y[1]
    dy[1] = -y[0]
    return dy


def wave_zero(t: f64, y: Array[f64, 1]) -> f64:
    return y[0]


def pendulum(t: f64, y: Vec2) -> Vec2:
    return Vec2(y[1], -sin(y[0]) - 0.1 * y[1])


def angle(t: f64, y: Vec2) -> f64:
    return y[0]


def show(r: OdeResult):
    steps = len(r.t)
    last = steps - 1
    print(r.status, r.nfev, steps, r.success, r.t[last], r.y[0, last], r.y[1, last])
    show_events(r.t_events, r.y_events)


def show_events(times: list[Array[f64, 1]] | None, states: list[Array[f64, 2]] | None):
    if times is not None and states is not None:
        count = len(times)
        for i in range(count):
            print(\" event\", i, len(times[i]), states[i].shape[0], states[i].shape[1])
            for k in range(len(times[i])):
                print(\" \", times[i][k], states[i][k, 0], states[i][k, 1])


def main() -> Raises[None, ValueError]:
    y0 = Vec2(10.0, 5.0)
    terminal = [1, 0]
    down = [-1.0, 0.0]
    first = solve_ivp(fall, (0.0, 10.0), y0, events=marks, terminal=terminal, direction=down)
    show(first)
    rest = Vec2(1.0, 0.0)
    show(solve_ivp(spring, (0.0, 20.0), rest, events=crossings, args=(1.5,), terminal=[3, 0]))
    show(
        solve_ivp(
            spring, (0.0, 20.0), rest, method=\"DOP853\", events=crossings, args=(1.5,),
            direction=[1.0, -1.0]
        )
    )
    show(solve_ivp(fall, (10.0, 0.0), y0, events=marks, terminal=[0, 2], rtol=1e-8))
    times = Array([0.0, 0.5, 1.0, 1.5, 2.0, 2.5])
    r = solve_ivp(
        fall, (0.0, 10.0), y0, method=\"DOP853\", t_eval=times, dense_output=True,
        events=marks, terminal=[1, 0], direction=[-1.0, 0.0]
    )
    show(r)
    sol = r.sol
    if sol is not None:
        print(\" sol\", len(sol.ts), sol.ts[len(sol.ts) - 1], sol(1.0)[0])
    method = \"RK45\"
    show(solve_ivp(fall, (0.0, 10.0), y0, method=method, events=marks, terminal=[1, 1]))
    w0: Array[f64, 1] = Array.zeros(2)
    w0[0] = 1.0
    show(solve_ivp(wave, (0.0, 10.0), w0, events=wave_zero, terminal=True, direction=-1.0))
    q = solve_ivp(decay, (0.0, 5.0), 2.0, args=(0.5,), events=half, terminal=True)
    print(q.status, q.nfev, len(q.t), q.t[len(q.t) - 1], q.y[0, len(q.t) - 1])
    show(solve_ivp(pendulum, (0.0, 30.0), Vec2(1.0, 0.0), events=angle, terminal=True))
    show(solve_ivp(pendulum, (0.0, 30.0), Vec2(1.0, 0.0), events=angle))
";
    let directory = package("solve-ivp-events", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    agree(SCIPY, &String::from_utf8_lossy(&ran.stdout), 1e-9);
}

/// A run toward an infinite time is allowed when a terminal event can stop it, `SciPy`'s way to
/// write "run until the event" (issue #2089): forward and backward, with both methods, with one
/// event or a vector of them, and with `t_eval=`, `first_step=` and `max_step=`. `SciPy` 1.18.1
/// gives the numbers below for `(0, np.inf)` and `(0, -np.inf)`.
#[test]
fn a_terminal_event_ends_a_run_toward_infinity() {
    let program = "\
from math import inf
from integrate import OdeResult, solve_ivp

Vec2 = Fixed[f64, (2,)]


def fall(t: f64, y: Vec2) -> Vec2:
    return Vec2(y[1], -9.81)


def ground(t: f64, y: Vec2) -> f64:
    return y[0]


def marks(t: f64, y: Vec2) -> Vec2:
    return Vec2(y[1], y[0])


def show(r: OdeResult):
    print(r.status, r.nfev, len(r.t), r.t[len(r.t) - 1])


def main():
    y0 = Vec2(10.0, 5.0)
    show(solve_ivp(fall, (0.0, inf), y0, events=ground, terminal=True))
    show(solve_ivp(fall, (0.0, -inf), y0, events=ground, terminal=True))
    show(solve_ivp(fall, (0.0, inf), y0, method=\"DOP853\", events=marks, terminal=[0, 1]))
    show(solve_ivp(fall, (0.0, -inf), y0, method=\"DOP853\", events=ground, terminal=True))
    times = Array([0.0, 0.5, 1.0, 5.0])
    show(solve_ivp(fall, (0.0, inf), y0, events=ground, terminal=True, t_eval=times))
    show(solve_ivp(fall, (0.0, inf), y0, events=ground, terminal=True, max_step=0.5))
    show(solve_ivp(fall, (0.0, inf), y0, events=ground, terminal=True, first_step=0.25))
";
    let directory = package("solve-ivp-events-infinite", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    agree(
        "\
1 20 4 2.02576900653033
1 14 3 -1.006401014685277
1 29 3 2.0257690065303318
1 29 3 -1.0064010146852769
1 20 3 1.0
1 32 6 2.0257690065303326
1 13 3 2.0257690065303335
",
        &String::from_utf8_lossy(&ran.stdout),
        1e-9,
    );
}

/// An infinite end time without a terminal event, an infinite start and a NaN time still panic
/// in both methods, where `SciPy`'s run never ends (issues #1263 and #2089).
#[test]
fn an_infinite_time_no_event_ends_panics() {
    for (index, call) in [
        "(0.0, inf), 1.0",
        "(0.0, inf), 1.0, events=half",
        "(0.0, -inf), 1.0, method=\"DOP853\", events=half, terminal=False",
        "(inf, 0.0), 1.0, events=half, terminal=True",
        "(inf, inf), 1.0, method=\"DOP853\", events=half, terminal=True",
        "(0.0, nan), 1.0, events=half, terminal=True",
    ]
    .iter()
    .enumerate()
    {
        let program = format!(
            "\
from math import inf, nan
from integrate import solve_ivp


def decay(t: f64, y: f64) -> f64:
    return -y


def half(t: f64, y: f64) -> f64:
    return y - 0.5


def main():
    result = solve_ivp(decay, {call})
    print(inf, nan, result.status)
"
        );
        let name = format!("solve-ivp-events-endless-{index}");
        let directory = package(&name, &[("main.byn", &program)]).unwrap();
        let (output, program) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&program).output().unwrap();
        assert_eq!(ran.status.code(), Some(101), "{call}: {ran:?}");
        assert!(
            stderr(&ran).contains("`t_span` must hold finite times."),
            "{call}: {ran:?}"
        );
    }
}

/// A `terminal=` without one entry for each event is a mistake in the program and panics, where
/// `SciPy`, which reads each event's own attribute, has no such list (card 73).
#[test]
fn a_terminal_list_of_the_wrong_length_panics() {
    let program = "\
from integrate import solve_ivp

Vec2 = Fixed[f64, (2,)]


def fall(t: f64, y: Vec2) -> Vec2:
    return Vec2(y[1], -9.81)


def marks(t: f64, y: Vec2) -> Vec2:
    return y


def main():
    result = solve_ivp(fall, (0.0, 10.0), Vec2(10.0, 5.0), events=marks, terminal=[1])
    print(result.status)
";
    let directory = package("solve-ivp-events-terminal", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101), "{ran:?}");
    assert_eq!(
        panic_report(&ran),
        "panic: assertion failed: len(terminal) == count, \"`terminal` needs one entry for each \
         event.\"\n  --> <std>/integrate_events.byn:77:9\n"
    );
}

/// The events forms take the event function fourth, so a fourth argument passed by position
/// beside `events=` is a compile error, and the call reports nothing else.
#[test]
fn a_positional_method_beside_events_is_a_compile_error() {
    let program = "\
from integrate import solve_ivp


def decay(t: f64, y: f64) -> f64:
    return -y


def main():
    result = solve_ivp(decay, (0.0, 1.0), 1.0, \"RK45\", events=decay)
    print(result.status)
";
    let directory = package("solve-ivp-events-position", &[("main.byn", program)]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output),
        "\
error: with `events=`, `solve_ivp` takes `method` and the arguments after it by keyword
 --> main.byn:9:48
  |
9 |     result = solve_ivp(decay, (0.0, 1.0), 1.0, \"RK45\", events=decay)
  |                                                ^^^^^^ passed by position
  = note: the event function takes the fourth place

"
    );
}
