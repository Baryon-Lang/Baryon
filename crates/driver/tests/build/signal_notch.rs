//! Filters for one tone and its overtones, and the group delay, of the `signal` module (roadmap
//! 3.36.9), against `SciPy` 1.18.1: `tests/fixtures/scipy/notches.byn` is a Python program too, and
//! `record.py` wrote what it prints there. The page's example runs in `scipy.rs`.

use super::scipy::matches_scipy;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Notches, peaks and combs of every kind, in both units, and the delays of filters with and
/// without feedback.
#[test]
fn notches_and_delays_match_scipy() -> io::Result<()> {
    matches_scipy(
        "notches",
        include_str!("../fixtures/scipy/notches.byn"),
        include_str!("../fixtures/scipy/notches.txt"),
        1e-12,
    )
}

/// A frequency that a filter takes out has no delay, and gives 0.
#[test]
fn a_frequency_taken_out_has_no_delay() -> io::Result<()> {
    matches_scipy(
        "no-delay",
        "from signal import butter, group_delay, iirpeak\n\n\ndef main():\n    \
         print(group_delay(iirpeak(0.25, 5.0), 3)[1][0])\n    \
         print(group_delay(butter(2, [0.2, 0.4], \"bandpass\"), 3)[1][0])\n    \
         print(group_delay((Array([1.0, -1.0]), 1.0), 3)[1])\n",
        "0.0\n0.0\n[0.  0.5 0.5]\n",
        0.0,
    )
}

/// Each case of [`PROGRAM`] stops with its message.
#[test]
fn tones_out_of_range_stop_the_program() {
    let directory = package("signal-notch-refused", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, message) in REFUSED.iter().enumerate() {
        let run = Command::new(&executable)
            .arg(case.to_string())
            .output()
            .unwrap();
        assert_eq!(run.status.code(), Some(101), "{case}");
        let report = panic_report(&run);
        let expected = format!("panic: assertion failed: {message}\n");
        assert!(report.starts_with(&expected), "{case}: {report}");
    }
}

/// The message of each case of [`PROGRAM`], counted from 0.
const REFUSED: [&str; 5] = [
    "w0 should be such that 0 < w0 < 1",
    "the sampling rate fs must be above 0",
    "fs must be divisible by w0.",
    "ftype must be either notch or peak.",
    "w0 must be between 0 and 500.0 (Nyquist)",
];

/// Designs a filter that cannot be, chosen by the program's argument.
const PROGRAM: &str = r#"import sys

from signal import iircomb, iirnotch, iirpeak


def main() -> Raises[None, ValueError]:
    case = int(sys.argv[1])
    if case == 0:
        print(iirnotch(600.0, 30.0, 1000.0)[0])
    elif case == 1:
        print(iirpeak(0.3, 30.0, 0.0)[0])
    elif case == 2:
        print(iircomb(60.0, 30.0, fs=1000.0)[0])
    elif case == 3:
        print(iircomb(50.0, 30.0, "band", 1000.0)[0])
    else:
        print(iircomb(500.0, 30.0, fs=1000.0)[0])
"#;
