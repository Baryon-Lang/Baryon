//! Differential oracle tests for documented panic behaviors across `fft`
//! (`docs/reference/linear-algebra.md`) and `stats` (`docs/reference/statistics.md`,
//! `docs/decisions/0042-statistics.md`).

use super::CaseOutcomes;
use crate::harness::{baryon_build, package, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fmt::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Known mismatches in `fft_invalid_inputs_panic`.
const KNOWN_FFT_PANICS: &[KnownMismatch] = &[
    KnownMismatch {
        case: "fft2_0x0",
        roadmap: "1.9.850",
        summary: "transform_2d runs 0 row/col loops on (0, 0) instead of panicking",
    },
    KnownMismatch {
        case: "ifft2_0x0",
        roadmap: "1.9.850",
        summary: "transform_2d runs 0 row/col loops on (0, 0) instead of panicking",
    },
    KnownMismatch {
        case: "fftn_3d_0x0x3",
        roadmap: "1.9.851",
        summary: "_along_3 loops over zero outer dims and skips transform on >=2 zero axes",
    },
    KnownMismatch {
        case: "ifftn_3d_0x0x3",
        roadmap: "1.9.851",
        summary: "_along_3 loops over zero outer dims and skips transform on >=2 zero axes",
    },
    KnownMismatch {
        case: "fftn_4d_0x0x3x4",
        roadmap: "1.9.851",
        summary: "_along_4 loops over zero outer dims and skips transform on >=2 zero axes",
    },
    KnownMismatch {
        case: "ifftn_4d_0x0x0x0",
        roadmap: "1.9.851",
        summary: "_along_4 loops over zero outer dims and skips transform on >=2 zero axes",
    },
];

/// Known mismatches in `stats_invalid_inputs_panic`.
const KNOWN_STATS_PANICS: &[KnownMismatch] = &[];

/// Runs one compiled panic-dispatcher case under a 2-second watchdog and checks for exit 101
/// containing `needle`.
fn run_watchdog_panic(exe: &std::path::Path, name: &str, needle: &str) -> Result<(), String> {
    let mut child = Command::new(exe)
        .arg(name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| err.to_string())?;
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait().map_err(|err| err.to_string())? {
            let out = child.wait_with_output().map_err(|err| err.to_string())?;
            let err_text = stderr(&out);
            if status.code() != Some(101) || !err_text.contains(needle) {
                return Err(format!(
                    "expected exit 101 containing `{needle}`, got {:?}: `{}`",
                    status.code(),
                    err_text.trim()
                ));
            }
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = child.kill();
    let _ = child.wait();
    Err(format!("`{name}` timed out (>2s)"))
}

/// Builds one dispatcher binary for `specs` and returns each case's panic verification outcome.
///
/// # Errors
///
/// Returns an error if packaging or compiling the panic dispatcher binary fails.
fn run_panic_suite(
    pkg_name: &str,
    imports: &str,
    specs: &[(&str, &str, &str)],
) -> Result<CaseOutcomes, String> {
    let mut program = format!(
        "import sys\n\
         {imports}\n\n\n\
         def main():\n\
         \x20   args = sys.argv\n\
         \x20   tag = args[1].copy()\n"
    );
    for (idx, &(name, body, _)) in specs.iter().enumerate() {
        let branch = if idx == 0 { "if" } else { "elif" };
        let _ = writeln!(program, "    {branch} tag == \"{name}\":\n        {body}");
    }
    let dir = package(pkg_name, &[("main.byn", &program)]).map_err(|err| err.to_string())?;
    let (built, exe) = baryon_build(&dir).map_err(|err| err.to_string())?;
    if !built.status.success() {
        return Err(stderr(&built));
    }

    Ok(specs
        .iter()
        .map(|&(name, _, needle)| (name.to_owned(), run_watchdog_panic(&exe, name, needle)))
        .collect())
}

/// Invalid FFT shape and size panic cases: `(case_id, expression, expected_panic_substring)`.
const FFT_PANIC_SPECS: &[(&str, &str, &str)] = &[
    (
        "fft_empty",
        "print(fft(Array.zeros(0, complex128)))",
        "at least one point",
    ),
    (
        "ifft_empty",
        "print(ifft(Array.zeros(0, complex128)))",
        "at least one point",
    ),
    (
        "rfft_empty",
        "print(rfft(Array.zeros(0)))",
        "at least one point",
    ),
    (
        "irfft_empty_default",
        "print(irfft(Array.zeros(0, complex128)))",
        "at least 1",
    ),
    (
        "irfft_len1_default",
        "print(irfft(Array([1.0 + 0.0j])))",
        "at least 1",
    ),
    (
        "irfft_n_zero",
        "print(irfft(Array([1.0 + 0.0j, 2.0 + 0.0j]), n=0))",
        "at least 1",
    ),
    (
        "irfft_n_neg",
        "print(irfft(Array([1.0 + 0.0j, 2.0 + 0.0j]), n=-3))",
        "at least 1",
    ),
    (
        "fft2_0x3",
        "print(fft2(Array.zeros((0, 3), complex128)))",
        "at least one point",
    ),
    (
        "fft2_3x0",
        "print(fft2(Array.zeros((3, 0), complex128)))",
        "at least one point",
    ),
    (
        "fft2_0x0",
        "print(fft2(Array.zeros((0, 0), complex128)))",
        "at least one point",
    ),
    (
        "ifft2_0x0",
        "print(ifft2(Array.zeros((0, 0), complex128)))",
        "at least one point",
    ),
    (
        "rfft2_0x3",
        "print(rfft2(Array.zeros((0, 3))))",
        "at least one point",
    ),
    (
        "rfft2_3x0",
        "print(rfft2(Array.zeros((3, 0))))",
        "at least one point",
    ),
    (
        "rfft2_0x0",
        "print(rfft2(Array.zeros((0, 0))))",
        "at least one point",
    ),
    (
        "irfft2_0x2_default",
        "print(irfft2(Array.zeros((0, 2), complex128)))",
        "at least one row",
    ),
    (
        "irfft2_2x0_default",
        "print(irfft2(Array.zeros((2, 0), complex128)))",
        "negative",
    ),
    (
        "irfft2_2x1_default",
        "print(irfft2(Array.zeros((2, 1), complex128)))",
        "at least 1",
    ),
    (
        "irfft2_s_row0",
        "print(irfft2(Array.zeros((2, 2), complex128), s=(0, 4)))",
        "at least one row",
    ),
    (
        "irfft2_s_col0",
        "print(irfft2(Array.zeros((2, 2), complex128), s=(2, 0)))",
        "at least 1",
    ),
    (
        "fftn_3d_0x3x4",
        "print(fftn(Array.zeros((0, 3, 4), complex128)))",
        "at least one point",
    ),
    (
        "fftn_3d_0x0x3",
        "print(fftn(Array.zeros((0, 0, 3), complex128)))",
        "at least one point",
    ),
    (
        "ifftn_3d_0x0x3",
        "print(ifftn(Array.zeros((0, 0, 3), complex128)))",
        "at least one point",
    ),
    (
        "fftn_4d_2x0x3x4",
        "print(fftn(Array.zeros((2, 0, 3, 4), complex128)))",
        "at least one point",
    ),
    (
        "fftn_4d_0x0x3x4",
        "print(fftn(Array.zeros((0, 0, 3, 4), complex128)))",
        "at least one point",
    ),
    (
        "ifftn_4d_0x0x0x0",
        "print(ifftn(Array.zeros((0, 0, 0, 0), complex128)))",
        "at least one point",
    ),
];

/// Invalid `stats` argument and narrow integer `mean` overflow panic cases.
const STATS_PANIC_SPECS: &[(&str, &str, &str)] = &[
    (
        "quantile_empty",
        "print(quantile(Array.zeros(0), 0.5))",
        "empty",
    ),
    (
        "quantile_neg",
        "print(quantile(Array([1.0, 2.0]), -0.1))",
        "0 to 1",
    ),
    (
        "quantile_gt1",
        "print(quantile(Array([1.0, 2.0]), 1.1))",
        "0 to 1",
    ),
    (
        "quantile_nan",
        "print(quantile(Array([1.0, 2.0]), nan))",
        "0 to 1",
    ),
    (
        "percentile_empty",
        "print(percentile(Array.zeros(0), 50.0))",
        "empty",
    ),
    (
        "percentile_neg",
        "print(percentile(Array([1.0, 2.0]), -1.0))",
        "0 to 100",
    ),
    (
        "percentile_gt100",
        "print(percentile(Array([1.0, 2.0]), 100.1))",
        "0 to 100",
    ),
    (
        "percentile_nan",
        "print(percentile(Array([1.0, 2.0]), nan))",
        "0 to 100",
    ),
    (
        "average_len_mismatch",
        "print(average(Array([1.0, 2.0]), Array([1.0])))",
        "as long as",
    ),
    (
        "average_empty",
        "print(average(Array.zeros(0), Array.zeros(0)))",
        "zero",
    ),
    (
        "average_zero_weights",
        "print(average(Array([1.0, 2.0]), Array([1.0, -1.0])))",
        "zero",
    ),
    (
        "histogram_bins_0",
        "print(histogram(Array([1.0, 2.0]), 0))",
        "at least one bin",
    ),
    (
        "histogram_bins_neg",
        "print(histogram(Array([1.0, 2.0]), -2))",
        "at least one bin",
    ),
    (
        "histogram_nan",
        "print(histogram(Array([1.0, nan]), 2))",
        "finite",
    ),
    (
        "histogram_pos_inf",
        "print(histogram(Array([1.0, inf]), 2))",
        "finite",
    ),
    (
        "histogram_neg_inf",
        "print(histogram(Array([1.0, -inf]), 2))",
        "finite",
    ),
    (
        "cov_len_mismatch",
        "print(cov(Array([1.0, 2.0]), Array([1.0])))",
        "same length",
    ),
    (
        "corrcoef_len_mismatch",
        "print(corrcoef(Array([1.0, 2.0]), Array([1.0, 2.0, 3.0])))",
        "same length",
    ),
    // NumPy sums a narrow-int mean in a wider type and returns 210.0; since roadmap 1.9.178 so
    // does Baryon. This suite checks panics, so the case panics exactly when the mean is 210.0.
    (
        "u8_mean_overflow",
        "assert Array([200, 210, 220]).astype(u8).mean() != 210.0",
        "!= 210.0",
    ),
];

/// Tests documented empty-input and invalid-size panics across `fft`, `ifft`, `rfft`, `irfft`,
/// `fft2`, `ifft2`, `rfft2`, `irfft2`, `fftn`, and `ifftn`.
#[test]
fn fft_invalid_inputs_panic() {
    let results = run_panic_suite(
        "fft_panics",
        "from fft import fft, fft2, fftn, ifft, ifft2, ifftn, irfft, irfft2, rfft, rfft2",
        FFT_PANIC_SPECS,
    )
    .expect("run fft panic dispatcher");
    assert_oracle_results("fft_stats::fft_panics", KNOWN_FFT_PANICS, &results);
}

/// Tests documented argument and data panics across `quantile`, `percentile`, `average`,
/// `histogram`, `cov`, `corrcoef`, and narrow integer `u8` `mean` overflow.
#[test]
fn stats_invalid_inputs_panic() {
    let results = run_panic_suite(
        "stats_panics",
        "from math import inf, nan\n\
         from stats import average, corrcoef, cov, histogram, percentile, quantile",
        STATS_PANIC_SPECS,
    )
    .expect("run stats panic dispatcher");
    assert_oracle_results("fft_stats::stats_panics", KNOWN_STATS_PANICS, &results);
}
