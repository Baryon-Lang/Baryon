//! Transforms of every power of two up to 16,384 points (roadmap 2.27): lengths whose passes are
//! made one after the other, from 2,048 up those made in blocks, and with 1,024 those whose points
//! are put in order in squares.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Checks `fft` and `ifft` of each length against the sums that define them, at entries spread
/// over the result, and prints the lengths where one is off by more than 1e-13 of the largest
/// entry, then the entries of a transform of a wave that turns once in four points, which are
/// exactly n / 4 and 0: the points of the circle at its quarters are exact.
const PROGRAM: &str = r#"
from math import cos, pi, sin

from fft import fft, ifft


def direct(x: Array[complex128, 1], k: int, sign: f64) -> complex128:
    n = len(x)
    total = complex(0.0, 0.0)
    for j in range(n):
        angle = 2.0 * pi * ((j * k) % n) / n
        total += x[j] * complex(cos(angle), sign * sin(angle))
    return total


def main():
    n = 1
    while n <= 16384:
        x = Array.zeros(n, complex128)
        state = 12345
        for j in range(n):
            state = (state * 1103515245 + 12345) % 2147483648
            x[j] = complex(state / 2147483648.0 - 0.5, (state % 1009) / 1009.0 - 0.5)
        forward = fft(x)
        back = ifft(x)
        bound = 0.0
        for k in range(n):
            bound = max(bound, abs(forward[k]) * 1e-13)
        for k in range(0, n, max(1, n // 13)):
            if abs(forward[k] - direct(x, k, -1.0)) > bound:
                print("fft", n, k)
            if abs(back[k] * float(n) - direct(x, k, 1.0)) > bound:
                print("ifft", n, k)
        n *= 2
    wave = Array.zeros(4096, complex128)
    for j in range(0, 4096, 4):
        wave[j] = complex(1.0, 0.0)
    comb = fft(wave)
    print(comb[0], comb[1024], comb[2048], comb[3072], comb[1], comb[2047])
"#;

/// No length is off, and the comb is exact.
#[test]
fn powers_of_two_are_the_sums_that_define_them() {
    let directory = package("fft_powers", &[("main.byn", PROGRAM)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "(1024+0j) (1024+0j) (1024+0j) (1024+0j) 0j 0j\n"
    );
}
