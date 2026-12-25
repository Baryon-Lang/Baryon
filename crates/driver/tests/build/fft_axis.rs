//! `axis`, `s`, `axes` and `norm` of the Fourier transforms of matrices (roadmap 3.10.25), against
//! `SciPy` 1.18.1, as `scipy.rs` does it.

use super::scipy::matches_scipy;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Every argument by position and by name, along both axes, and matrices of more rows or columns
/// than one group of lines holds against the transforms of their vectors.
#[test]
fn transforms_of_matrices_match_scipy() -> io::Result<()> {
    matches_scipy(
        "fft-axis",
        include_str!("../fixtures/scipy/fft_axis.byn"),
        include_str!("../fixtures/scipy/fft_axis.txt"),
        1e-11,
    )
}

/// Matrices whose rows and columns fill their groups of lines and leave some empty, on both sides
/// of one group, each against the transforms of its vectors, bit for bit.
#[test]
fn matrices_of_every_size_transform_as_their_vectors() -> io::Result<()> {
    let directory = package("fft-in-place", &[("main.byn", SIZES)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert!(run.status.success(), "{}", stderr(&run));
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "196 matrices, 0 wrong\n"
    );
    Ok(())
}

/// Counts the entries of `fft`, `ifft` and `fft2` of a matrix that differ from the transforms of
/// its rows and columns taken one by one.
const SIZES: &str = r#"from fft import fft, fft2, ifft


def main():
    sizes = [1, 2, 7, 8, 16, 29, 31, 32, 33, 37, 48, 64, 67, 100]
    wrong = 0
    count = 0
    for m in sizes:
        for n in sizes:
            a = Array.zeros((m, n), complex128)
            for i in range(m):
                for j in range(n):
                    a[i, j] = complex(1.0 / (1 + (i * 7 + j * 3) % 11), 0.1 * ((i + j * j) % 5))
            rows = fft(a)
            back = ifft(a)
            for i in range(m):
                line = fft(a[i, :])
                inverse = ifft(a[i, :])
                for j in range(n):
                    wrong += int(rows[i, j] != line[j]) + int(back[i, j] != inverse[j])
            columns = fft(a, axis=0)
            both = fft2(a)
            for j in range(n):
                line = fft(a[:, j])
                twice = fft(rows[:, j])
                for i in range(m):
                    wrong += int(columns[i, j] != line[i]) + int(both[i, j] != twice[i])
            count += 1
    print(count, "matrices,", wrong, "wrong")
"#;

/// An axis a vector or a matrix does not have, one axis named twice and a length of 0 stop with
/// the reason.
#[test]
fn wrong_axes_and_lengths_are_refused() -> io::Result<()> {
    let directory = package("fft-axis-refused", &[("main.byn", REFUSING)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, message) in [
        ("vector", "`axis` is 0 or -1 for the transform of a vector"),
        ("matrix", "`axis` is 0 for columns or 1 for rows"),
        ("twice", "all axes must be unique"),
        ("empty", "an FFT needs at least one point"),
        ("shift", "`axes` is 0 for columns or 1 for rows"),
        (
            "norm",
            "invalid norm value other; should be \"backward\", \"ortho\" or \"forward\"",
        ),
    ] {
        let run = Command::new(&executable).arg(case).output()?;
        assert_eq!(run.status.code(), Some(101), "{case}");
        let report = panic_report(&run);
        let expected = format!("panic: assertion failed: {message}\n");
        assert!(report.starts_with(&expected), "{case}: {report}");
    }
    Ok(())
}

/// Makes one wrong call, by the program's argument.
const REFUSING: &str = r#"import sys
from fft import fft, fft2, fftshift, ifft, rfft2


def main():
    case = sys.argv[1].copy()
    a = Array([[1.0, 2.0], [3.0, 4.0]])
    if case == "vector":
        print(fft(a[0, :], axis=1))
    if case == "matrix":
        print(ifft(a, axis=2))
    if case == "twice":
        print(rfft2(a, axes=(0, -2)))
    if case == "empty":
        print(fft2(a, (0, 2)))
    if case == "shift":
        print(fftshift(a, axes=2))
    if case == "norm":
        print(fft2(a, norm="other"))
"#;
