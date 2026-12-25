//! Signals as the rows or the columns of a matrix, by the `axis=` of the `signal` module (roadmap
//! 3.36.8), against `SciPy` 1.18.1, as `scipy.rs` does it.

use super::scipy::matches_scipy;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Filters, states, smoothing, trends, new rates and spectra along both axes, with every argument
/// that follows `axis` by position and by name.
#[test]
fn signals_along_an_axis_match_scipy() -> io::Result<()> {
    matches_scipy(
        "signal-axis",
        include_str!("../fixtures/scipy/signal_axis.byn"),
        include_str!("../fixtures/scipy/signal_axis.txt"),
        1e-11,
    )
}

/// An axis the signal does not have, states of another shape, columns shorter than the padding and
/// a value beside a kind of padding that ignores it stop with the reason. A matrix without signals,
/// which an analysis of nothing gives, stays one.
#[test]
fn wrong_axes_and_states_are_refused() -> io::Result<()> {
    let directory = package("signal-axis-refused", &[("main.byn", REFUSING)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, message) in [
        ("axis", "axis 2 is out of bounds for array of dimension 2"),
        ("line", "axis 1 is out of bounds for array of dimension 1"),
        (
            "states",
            "`zi` must have max(len(a), len(b)) - 1 values for each signal, along `axis`",
        ),
        (
            "short",
            "The length of the input vector x must be greater than padlen",
        ),
        ("cval", "cval has no effect when padtype is mean"),
    ] {
        let run = Command::new(&executable).arg(case).output()?;
        assert_eq!(run.status.code(), Some(101), "{case}");
        let report = panic_report(&run);
        let expected = format!("panic: assertion failed: {message}\n");
        assert!(report.starts_with(&expected), "{case}: {report}");
    }
    let run = Command::new(&executable).arg("none").output()?;
    assert_eq!(stderr(&run), "");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "(0, 5) (5, 0)\n(0, 3)\n"
    );
    Ok(())
}

/// Makes one wrong call, by the program's argument, or filters matrices without signals.
const REFUSING: &str = r#"import sys
from signal import detrend, filtfilt, lfilter, resample_poly, sosfiltfilt, butter


def main():
    case = sys.argv[1].copy()
    x = Array.ones((4, 30))
    b, a = butter(2, 0.3)
    if case == "axis":
        print(lfilter(b, a, x, axis=2))
    elif case == "line":
        print(filtfilt(b, a, x[0, :], axis=1))
    elif case == "states":
        print(lfilter(b, a, x, axis=0, zi=Array.zeros((4, 2)))[0])
    elif case == "short":
        print(sosfiltfilt(butter(2, 0.3, output="sos"), x, axis=0))
    elif case == "cval":
        print(resample_poly(x, 2, 1, padtype="mean", cval=1.0))
    else:
        print(detrend(Array.zeros((0, 5))).shape, detrend(Array.zeros((5, 0)), axis=0).shape)
        print(resample_poly(Array.zeros((0, 6)), 1, 2, axis=1).shape)
"#;
