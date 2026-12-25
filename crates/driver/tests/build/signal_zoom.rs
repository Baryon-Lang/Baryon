//! The spectrum between two frequencies, envelopes, extrema by a comparison and the other measures
//! of the `signal` module (roadmap 3.36.10), against `SciPy` 1.18.1:
//! `tests/fixtures/scipy/more_signal.byn` is a Python program too, and `record.py` wrote what it
//! prints there. The page's examples run in `scipy.rs`.

use super::scipy::matches_scipy;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Transforms of every size and spiral, envelopes of every band and length, and the sequences of
/// every register. The lines hold 11 decimals.
#[test]
fn zooms_envelopes_and_measures_match_scipy() -> io::Result<()> {
    matches_scipy(
        "more-signal",
        include_str!("../fixtures/scipy/more_signal.byn"),
        include_str!("../fixtures/scipy/more_signal.txt"),
        1e-11,
    )
}

/// What `SciPy` 1.18.1 gets wrong or has no value for: the rest above a band that starts at bin 0,
/// which it gives as zeros, here a wave of 20 turns, and the strength of no events.
#[test]
fn the_rest_above_the_lowest_band_is_kept() -> io::Result<()> {
    matches_scipy(
        "envelope-rest",
        "from math import pi, sin\nfrom signal import envelope, vectorstrength\n\n\n\
         def main():\n    \
         wave = Array([sin(2.0 * pi * 0.2 * f64(k)) for k in range(100)])\n    \
         found = envelope(wave + 2.0, (0, 5), residual=\"all\")\n    \
         print(f\"{abs(found[0, :] - 2.0).max():.9f} {abs(found[1, :] - wave).max():.9f}\")\n    \
         print(vectorstrength(Array.zeros(0), 1.0)[0])\n",
        "0.000000000 0.000000000\nnan\n",
        0.0,
    )
}

/// Each case of [`PROGRAM`] stops with its message.
#[test]
fn arguments_out_of_range_stop_the_program() {
    let directory = package("signal-zoom-refused", &[("main.byn", PROGRAM)]).unwrap();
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
const REFUSED: [&str; 11] = [
    "Invalid number of CZT data points specified: n must be positive",
    "Invalid number of CZT output points specified: m must be positive",
    "fn must be a scalar or 2-length sequence",
    "zoom_fft needs m above 1 to give both ends",
    "`-n//2 <= bp_in[0] < bp_in[1] <= (n+1)//2` does not hold",
    "Order must be an int >= 1",
    "periods must be positive",
    "`rtype` must be one of {'max', 'maximum', 'min', 'minimum', 'avg', 'mean'}",
    "nbits must be between 2 and 32 if taps is None",
    "state must not be all zeros",
    "taps must be non-empty with values between zero and nbits (inclusive)",
];

/// Asks for something that cannot be, chosen by the program's argument.
const PROGRAM: &str = r#"import sys

from signal import argrelextrema, czt, envelope, max_len_seq, unique_roots, vectorstrength
from signal import zoom_fft


def main() -> Raises[None, ValueError]:
    case = int(sys.argv[1])
    x = Array([1.0, 3.0, 2.0, 5.0])
    if case == 0:
        print(czt(Array.zeros(0)))
    elif case == 1:
        print(czt(x, 0))
    elif case == 2:
        print(zoom_fft(x, [0.1, 0.2, 0.3]))
    elif case == 3:
        print(zoom_fft(x, 0.5, 1, endpoint=True))
    elif case == 4:
        print(envelope(x, (2, 1)))
    elif case == 5:
        print(argrelextrema(x, lambda one, other: one > other, order=0)[0])
    elif case == 6:
        print(vectorstrength(x, 0.0)[0])
    elif case == 7:
        print(unique_roots(x, rtype="middle")[0])
    elif case == 8:
        print(max_len_seq(40)[0])
    elif case == 9:
        print(max_len_seq(3, [0, 0, 0])[0])
    else:
        print(max_len_seq(3, taps=[4])[0])
"#;
