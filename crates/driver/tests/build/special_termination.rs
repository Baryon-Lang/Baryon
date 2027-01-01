//! Every scalar function of `special` returns at extreme and non-finite arguments (roadmap
//! 1.9.352). A hang is worse than a wrong value: a wrong value shows in the output, a hang stops
//! the whole program. The fifth pre-tag re-scan found one (`pbdv` at a huge x, roadmap
//! 1.9.332), and a run of this test over the whole module found two more kinds: series that ran
//! all `MOST_STEPS` steps on a NaN or ∞ term or on a factor that never reaches 0, and the
//! orthogonal polynomials, whose recurrences take a step per degree up to the largest `int`.
//!
//! The functions and their parameters are read from the library source, so a function added to
//! `special` is covered without editing this file. Each function whose required parameters
//! are all `f64` or `int`, and whose result is neither an array nor complex, is called with each
//! parameter in turn set to every extreme value below, and the others set to ordinary values;
//! its `f64` and `int` parameters with a default count too, up to the first of another kind.

use super::special_sweep::matches;
use super::{baryon_build, package, stderr};
use std::fmt::Write as _;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// The extreme `f64` arguments: ±∞, NaN, ±1e300, ±1.4e154 (where x² overflows), ±1e20, the
/// smallest subnormals, the largest `f64`, and 2⁵³, past which every `f64` is a whole number.
const FLOATS: &str = "[inf, -inf, nan, 1e300, -1e300, 1.4e154, -1.4e154, 1e20, -1e20, 5e-324, \
                      -5e-324, 1.7976931348623157e308, -1.7976931348623157e308, \
                      9007199254740992.0]";

/// The extreme `int` arguments: the largest and least `int`, 2³¹ and −1. A degree of 1e9, the
/// largest the polynomials run their recurrence to, is left out: it takes about a second.
const INTS: &str = "[9223372036854775807, -9223372036854775807 - 1, 2147483648, -1]";

/// The extreme counts, for an `int` parameter with a default, such as the order of a
/// derivative: the largest `int`, 2³¹, 10⁶ and 0. A negative count panics, as `SciPy` raises.
const COUNTS: &str = "[9223372036854775807, 2147483648, 1000000, 0]";

/// The two sets of ordinary values for the parameters not set to an extreme, `f64` then `int`.
const ORDINARY: [(&str, &str); 2] = [("0.5", "2"), ("-1.5", "0")];

/// How long one call may take before the test calls it a hang. The slowest call takes under
/// half a second, and the whole test, building included, about 8 seconds; the limit leaves room
/// for a loaded machine.
const LIMIT: Duration = Duration::from_secs(20);

/// The scalar functions of `special` and the kinds of their required parameters, `f64` or
/// `int`, read from `special.byn`'s re-exports and the signatures in the files they name.
fn scalar_functions(library: &Path) -> io::Result<Vec<(String, Vec<String>)>> {
    let module = std::fs::read_to_string(library.join("special.byn"))?;
    let mut functions = Vec::new();
    for line in module.lines() {
        let Some((file, names)) = line
            .strip_prefix("from ")
            .and_then(|rest| rest.split_once(" import "))
        else {
            continue;
        };
        let source = std::fs::read_to_string(library.join(format!("{file}.byn")))?;
        for name in names.split(',') {
            let name = name.split(" as ").next().unwrap_or_default().trim();
            if let Some(kinds) = scalar_parameters(&source, name) {
                functions.push((name.to_owned(), kinds));
            }
        }
    }
    Ok(functions)
}

/// The kinds of the parameters of `name` in `source` up to the first with a default that is
/// neither `f64` nor `int`, or `None` where a required one is neither or the result holds an
/// array or a complex number. Defaulted counts and sizes are included: the Bessel derivatives'
/// order `n` has a default, and the test skipped it until the sixth re-scan found them taking
/// an hour at n = 1e6 (roadmap 1.9.382).
fn scalar_parameters(source: &str, name: &str) -> Option<Vec<String>> {
    let start = source.find(&format!("\ndef {name}("))? + name.len() + 6;
    let mut depth = 0;
    let mut end = start;
    for (offset, character) in source[start..].char_indices() {
        match character {
            '(' | '[' => depth += 1,
            ')' if depth == 0 => {
                end = start + offset;
                break;
            }
            ')' | ']' => depth -= 1,
            _ => {}
        }
    }
    let result = source[end..].split(":\n").next()?;
    if result.contains("Array") || result.contains("complex") {
        return None;
    }
    let mut kinds = Vec::new();
    for parameter in split_top_level(&source[start..end]) {
        let (_, kind) = parameter.split_once(':')?;
        let (kind, defaulted) = match kind.split_once('=') {
            Some((kind, _)) => (kind, true),
            None => (kind, false),
        };
        let kind = kind.trim();
        if kind != "f64" && kind != "int" {
            if defaulted {
                break;
            }
            return None;
        }
        kinds.push(
            if defaulted && kind == "int" {
                "count"
            } else {
                kind
            }
            .to_owned(),
        );
    }
    Some(kinds)
}

/// `text` split at the commas outside brackets, each part trimmed, empty parts dropped.
fn split_top_level(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut from = 0;
    for (offset, character) in text.char_indices() {
        match character {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(text[from..offset].trim());
                from = offset + 1;
            }
            _ => {}
        }
    }
    parts.push(text[from..].trim());
    parts.retain(|part| !part.is_empty());
    parts
}

/// The program, and the calls it makes in order as text. Before each call it prints the call's
/// index, and after it the result, so a release build cannot drop the call and the test can
/// name the call that never returned. Each loop is a function of its own: one `main` holding
/// all of them took the compiler 40 times as long to build.
fn program(functions: &[(String, Vec<String>)]) -> (String, Vec<String>) {
    let floats: Vec<&str> = FLOATS[1..FLOATS.len() - 1].split(", ").collect();
    let floats: Vec<String> = floats.iter().map(|value| value.trim().to_owned()).collect();
    let ints: Vec<String> = INTS[1..INTS.len() - 1]
        .split(", ")
        .map(str::to_owned)
        .collect();
    let counts: Vec<String> = COUNTS[1..COUNTS.len() - 1]
        .split(", ")
        .map(str::to_owned)
        .collect();
    let names: Vec<&str> = functions.iter().map(|(name, _)| name.as_str()).collect();
    let mut text = format!(
        "from math import inf, nan\nfrom special import {}\n",
        names.join(", ")
    );
    let mut main = String::from("\n\ndef main():\n    count = 0\n");
    let mut loops = 0;
    let mut calls = Vec::new();
    for (name, kinds) in functions {
        for (position, kind) in kinds.iter().enumerate() {
            // Each kind of value gets its own loop variable: a variable keeps one type.
            let (list, variable, extremes, values) = match kind.as_str() {
                "int" => ("ints", "whole", &ints, INTS),
                "count" => ("ints", "whole", &counts, COUNTS),
                _ => ("floats", "real", &floats, FLOATS),
            };
            for other in 0..ORDINARY.len() {
                let arguments: Vec<String> = kinds
                    .iter()
                    .enumerate()
                    .map(|(index, each)| {
                        let (float, int) = ORDINARY[(other + index) % 2];
                        match (index == position, each.as_str()) {
                            (true, _) => variable.to_owned(),
                            (false, "int" | "count") => int.to_owned(),
                            _ => float.to_owned(),
                        }
                    })
                    .collect();
                let _ = write!(
                    text,
                    "\n\ndef check_{loops}(start: int) -> int:\n    {list} = {}\n    \
                     count = start\n    for {variable} in {list}:\n        \
                     print(count, flush=True)\n        print({name}({}))\n        \
                     count += 1\n    return count\n",
                    values,
                    arguments.join(", ")
                );
                let _ = writeln!(main, "    count = check_{loops}(count)");
                loops += 1;
                for extreme in extremes {
                    let shown: Vec<&str> = arguments
                        .iter()
                        .map(|each| {
                            if each == variable {
                                extreme.as_str()
                            } else {
                                each
                            }
                        })
                        .collect();
                    calls.push(format!("{name}({})", shown.join(", ")));
                }
            }
        }
    }
    text.push_str(&main);
    text.push_str("    print(count)\n");
    (text, calls)
}

/// Every scalar function of `special` returns at every extreme argument within `LIMIT`.
#[test]
fn every_scalar_special_function_returns_at_extreme_arguments() -> io::Result<()> {
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("library");
    let functions = scalar_functions(&library)?;
    assert!(
        functions.len() > 150,
        "found only {} functions",
        functions.len()
    );
    let (text, calls) = program(&functions);
    let directory = package("special-termination", &[("main.byn", &text)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let mut child = Command::new(&executable)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("no stdout"))?;
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    let mut current: Option<usize> = None;
    let mut last = String::new();
    loop {
        match receiver.recv_timeout(LIMIT) {
            Ok(line) => {
                let line = line?;
                if let Ok(index) = line.parse::<usize>() {
                    current = Some(index);
                }
                last = line;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                child.kill()?;
                child.wait()?;
                let call = current.and_then(|index| calls.get(index));
                panic!("{call:?} did not return within {LIMIT:?}");
            }
        }
    }
    let ran = child.wait_with_output()?;
    let call = current.and_then(|index| calls.get(index));
    assert!(ran.status.success(), "{call:?} failed: {}", stderr(&ran));
    assert_eq!(last, calls.len().to_string());
    Ok(())
}

/// What the early exits return, not only that they return: past degree 1e9 every `eval_`
/// polynomial and `sph_harm_y` is NaN, as the integrals-and-polynomials reference says, while
/// degree 1e9 itself still runs its recurrence (T at 1 is 1 exactly, step by step).
#[test]
fn polynomials_are_nan_past_degree_one_billion() -> io::Result<()> {
    let program = "\
from special import eval_chebyt, eval_chebyu, eval_gegenbauer, eval_genlaguerre, eval_hermite
from special import eval_hermitenorm, eval_jacobi, eval_laguerre, eval_legendre, sph_harm_y


def main():
    print(eval_legendre(1000000001, 0.5))
    print(eval_chebyt(1000000001, 0.5))
    print(eval_chebyu(1000000001, 0.5))
    print(eval_hermite(1000000001, 0.5))
    print(eval_hermitenorm(1000000001, 0.5))
    print(eval_laguerre(1000000001, 0.5))
    print(eval_genlaguerre(1000000001, 0.5, 0.5))
    print(eval_jacobi(1000000001, 0.5, 0.5, 0.5))
    print(eval_gegenbauer(1000000001, 0.5, 0.5))
    print(eval_legendre(-1000000002, 0.5))
    print(sph_harm_y(1000000001, 0, 0.5, 0.5).real)
    print(sph_harm_y(1000000001, 0, 0.5, 0.5).imag)
    print(eval_chebyt(1000000000, 1.0))
";
    let mut expected = vec![(f64::NAN, 0.0); 12];
    expected.push((1.0, 0.0));
    matches("special-termination-degree", program, &expected)
}

/// The searches of `betaincinv` and `kolmogi` stop when a step is too small to move the place it
/// starts from. They bisected on from there instead, 16 and 30 times the time of `betainc` and
/// `kolmogorov` at these arguments; two or three steps take twice as long (roadmap 3.18.53). Each
/// time is the best of five.
#[test]
fn beta_and_kolmogorov_searches_end_at_the_answer() -> io::Result<()> {
    let program = "\
from special import betainc, betaincinv, kolmogi, kolmogorov
from time import perf_counter


def main():
    times = [1e9, 1e9, 1e9, 1e9]
    total = 0.0
    for _ in range(5):
        marks = [perf_counter()]
        for i in range(1, 1000):
            total += betainc(3000.0, 60000.0, 0.0467 + 1.8e-6 * i)
        marks.append(perf_counter())
        for i in range(1, 1000):
            total += betaincinv(3000.0, 60000.0, i / 1000)
        marks.append(perf_counter())
        for i in range(1, 1000):
            total += kolmogorov(3.5 + 0.002 * i)
        marks.append(perf_counter())
        for i in range(1, 1000):
            total += kolmogi(1e-20 * i)
        marks.append(perf_counter())
        for i in range(4):
            times[i] = min(times[i], marks[i + 1] - marks[i])
    assert total > 0.0
    for i in range(0, 4, 2):
        ratio = times[i + 1] / times[i]
        print(1.0 if ratio < 8.0 else ratio)
";
    matches(
        "special-termination-beta",
        program,
        &[(1.0, 0.0), (1.0, 0.0)],
    )
}

/// The series' early exit gives NaN where the documentation says so, as `hyp1f1` at x = 1e9
/// with b below 0, gives the infinity that it has at a b above 0 (roadmap 3.18.18) and further out
/// (roadmap 3.18.36), keeps the infinities the
/// subnormal parameters always gave, and does not fire on ordinary calls next to them: the last
/// three are mpmath's values.
#[test]
fn series_exit_early_only_where_they_cannot_settle() -> io::Result<()> {
    let program = "\
from special import hyp0f1, hyp1f1, hyp2f1


def main():
    print(hyp1f1(50.0, -60.5, 1e9))
    print(hyp1f1(50.0, 60.0, 1e9))
    print(hyp1f1(0.5, -1.5, 1e20))
    print(hyp1f1(0.5, 5e-324, 1e20))
    print(hyp1f1(1e20, 0.5, 0.5))
    print(hyp0f1(-5e-324, 1.0))
    print(hyp2f1(0.5, 0.5, -5e-324, 0.5))
    print(hyp1f1(0.5, -1.5, 600.0))
    print(hyp1f1(-1.5, 0.5, 0.001))
    print(hyp1f1(-1.5, 0.5, 5e-324))
";
    matches(
        "special-termination-series",
        program,
        &[
            (f64::NAN, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NAN, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (1.808_035_101_225_928_2e266, 1e-14),
            (0.997_000_500_033_337, 1e-15),
            (1.0, 0.0),
        ],
    )
}

/// The inverse incomplete gamma functions stop as soon as a step lands on the answer. For shapes
/// near 300 half the searches went on for all 200 steps (roadmap 3.18.52), 90 times the time of
/// `gammainc` at the same arguments; three steps take 4 times. Both times are the best of five.
#[test]
fn inverse_gamma_searches_end_at_the_answer() -> io::Result<()> {
    let program = "\
from special import gammainc, gammainccinv, gammaincinv
from time import perf_counter


def main():
    forward = 1e9
    inverse = 1e9
    total = 0.0
    for _ in range(5):
        start = perf_counter()
        for i in range(1, 1000):
            total += gammainc(300.0, 250.0 + 0.1 * i)
        middle = perf_counter()
        for i in range(1, 1000):
            total += gammaincinv(300.0, i / 1000) - gammainccinv(300.0, 1.0 - i / 1000)
        forward = min(forward, middle - start)
        inverse = min(inverse, perf_counter() - middle)
    assert total > 0.0
    print(1.0 if inverse < 60.0 * forward else inverse / forward)
";
    matches("special-termination-inverse", program, &[(1.0, 0.0)])
}

/// `hyp2f1` just below −1 takes the series in x/(x − 1), near ½ there. It took the one in 1/x, with
/// thousands of terms in double-double: 0.5 ms at −1.0177, more than 500 times the time at −0.9
/// (roadmap 3.18.55). The time is the best of five; the values are mpmath's, on both sides of −2 too.
#[test]
fn hyp2f1_just_below_minus_one_is_a_short_series() -> io::Result<()> {
    let program = "\
from special import hyp2f1
from time import perf_counter


def time_at(x: f64) -> f64:
    best = 1e9
    total = 0.0
    for _ in range(5):
        start = perf_counter()
        for i in range(100):
            total += hyp2f1(0.27, 1.21, 1.03, x - 1e-6 * i)
        best = min(best, perf_counter() - start)
    assert total > 0.0
    return best


def main():
    print(hyp2f1(0.27, 1.21, 1.03, -1.0177))
    print(hyp2f1(2.25, 7.5, 7.6, -1.0452))
    print(hyp2f1(-3.3, 2.2, 1.5, -1.0001))
    print(hyp2f1(4.5, 5.25, 5.9, -1.1425))
    print(hyp2f1(0.5, 0.75, 2.5, -1.999))
    print(hyp2f1(0.5, 0.75, 2.5, -2.001))
    print(hyp2f1(0.1, 0.35, -250.3, -1.5))
    ratio = time_at(-1.0177) / time_at(-0.9)
    print(1.0 if ratio < 20.0 else ratio)
";
    matches(
        "special-termination-hyp2f1",
        program,
        &[
            (0.804_272_039_876_385_1, 5e-15),
            (0.203_324_430_417_807_54, 5e-15),
            (16.954_116_674_309_038, 5e-15),
            (0.046_009_456_556_065_09, 5e-15),
            (0.816_964_118_878_879_4, 5e-15),
            (0.816_844_968_229_378_4, 5e-15),
            (1.000_210_694_816_418_4, 5e-15),
            (1.0, 0.0),
        ],
    )
}
