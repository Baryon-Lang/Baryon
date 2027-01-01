//! The `stats` module (roadmap 3.16, decision 0042), built and run: `median`, `quantile`,
//! `percentile`, `average`, `histogram`, `cov` and `corrcoef` print what `NumPy` 2.5 prints for
//! the same arrays, and a program that never calls them carries none of their code.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// The program the test builds and runs.
const PROGRAM: &str = "\
from math import inf, nan
from stats import average, median, percentile, quantile


def main():
    for n in range(1, 10):
        a = Array.zeros(n)
        for i in range(n):
            a[i] = ((i * 7919 + n) % 13) * 0.1 - 0.35 + i * 1.0e-3
        print(median(a))
        for k in range(9):
            print(percentile(a, k * 12.5))
    n = 1001
    b = Array.zeros(n)
    w = Array.zeros(n)
    for i in range(n):
        b[i] = ((i * 7919) % 1009) * 0.37 - 50.0
        w[i] = ((i * 31) % 17) * 0.3
    print(median(b))
    print(median(b[0:1000]))
    print(percentile(b, 33.3))
    print(quantile(b[1:], 0.7))
    print(average(b, w))
    print(median(Array([1.0, nan, 2.0])))
    print(percentile(Array([3.0, nan]), 0.0))
    print(percentile(Array([1.0, inf]), 100.0))
    print(quantile(Array([-inf, 1.0, 2.0]), 0.25))
    for value in percentile(Array([1.0, 2.0, 4.0, 8.5]), [2, 50, 97.5]):
        print(value)
";

/// What `NumPy` 2.5 prints for the same arrays.
const EXPECTED: &str = "-0.24999999999999997\n\
-0.24999999999999997\n\
-0.24999999999999997\n\
-0.24999999999999997\n\
-0.24999999999999997\n\
-0.24999999999999997\n\
-0.24999999999999997\n\
-0.24999999999999997\n\
-0.24999999999999997\n\
-0.24999999999999997\n\
-0.04949999999999996\n\
-0.14999999999999997\n\
-0.12487499999999996\n\
-0.09974999999999996\n\
-0.07462499999999997\n\
-0.04949999999999996\n\
-0.024374999999999952\n\
0.0007500000000000423\n\
0.025875000000000044\n\
0.051000000000000045\n\
0.15100000000000002\n\
-0.04999999999999993\n\
0.00025000000000005573\n\
0.050500000000000045\n\
0.10075000000000003\n\
0.15100000000000002\n\
0.20125000000000004\n\
0.25150000000000006\n\
0.3017500000000001\n\
0.3520000000000001\n\
0.3515000000000001\n\
0.050000000000000044\n\
0.12537500000000007\n\
0.2007500000000001\n\
0.2761250000000001\n\
0.3515000000000001\n\
0.42687500000000006\n\
0.5022500000000001\n\
0.577625\n\
0.653\n\
0.3510000000000001\n\
-0.346\n\
-0.09799999999999998\n\
0.15000000000000002\n\
0.25050000000000006\n\
0.3510000000000001\n\
0.45150000000000007\n\
0.552\n\
0.6525000000000001\n\
0.7530000000000001\n\
0.3505000000000001\n\
-0.24599999999999997\n\
-0.12037499999999995\n\
0.028750000000000074\n\
0.21312500000000012\n\
0.3505000000000001\n\
0.4761250000000001\n\
0.60175\n\
0.7273750000000001\n\
0.8530000000000002\n\
0.2560000000000001\n\
-0.347\n\
-0.19624999999999998\n\
-0.045499999999999964\n\
0.10525000000000007\n\
0.2560000000000001\n\
0.3265000000000001\n\
0.45050000000000007\n\
0.6012500000000001\n\
0.7520000000000001\n\
0.4030000000000001\n\
-0.24699999999999997\n\
-0.07112499999999994\n\
0.10475000000000004\n\
0.28062500000000007\n\
0.4030000000000001\n\
0.49012500000000003\n\
0.5805\n\
0.6761250000000001\n\
0.8520000000000002\n\
0.45600000000000007\n\
-0.348\n\
-0.14699999999999996\n\
0.05400000000000005\n\
0.2550000000000001\n\
0.45600000000000007\n\
0.55\n\
0.657\n\
0.7510000000000001\n\
0.8580000000000002\n\
136.85\n\
137.035\n\
74.68999999999998\n\
211.33099999999996\n\
135.34461010605116\n\
nan\n\
nan\n\
nan\n\
-inf\n\
1.06\n\
3.0\n\
8.1625\n\
";

/// Medians and nine percentiles of every length from 1 to 9, so each interpolation weight and
/// both of `NumPy`'s interpolation formulas are reached; a long array of odd and even length and
/// a strided view; a weighted average; a NaN anywhere; and infinite elements, whose
/// interpolation gives infinity or NaN exactly as `NumPy`'s does. Every line is what `NumPy`
/// prints.
#[test]
fn stats_functions_print_what_numpy_prints() -> io::Result<()> {
    let directory = package("stats-functions", &[("main.byn", PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), EXPECTED);
    Ok(())
}

/// A quantile of a long array, whose pivots come from a sample (roadmap 4.2.10.2), is the element
/// sorting puts there, at both ends, near them and in the middle, for values in no order, rising,
/// falling, and with a few values many times over. Percentiles asked for together, few or so many
/// that the array is sorted, are those asked for one by one, and all NaN with a NaN in the array.
#[test]
fn quantiles_of_long_arrays_are_the_sorted_elements() -> io::Result<()> {
    let program = "\
from math import inf, isnan, nan
from random import Philox
from stats import median, percentile, quantile


def main():
    draws = Philox(7)
    wrong = 0
    for n in [601, 602, 5001, 40001]:
        for kind in range(4):
            values: list[f64] = []
            for i in range(n):
                if kind == 0:
                    values.append(draws.uniform() - 0.5)
                elif kind == 1:
                    values.append(float(i))
                elif kind == 2:
                    values.append(float(-i))
                else:
                    values.append(float(int(draws.uniform() * 5.0)))
            ordered = sorted(values)
            array = Array(values)
            for k in [0, 1, 5, n // 200, n // 3, n // 2, n - 30, n - 2, n - 1]:
                # Where the position rounds below or above `k`, the result lies between
                # neighbours, never outside them.
                found = quantile(array, k / (n - 1))
                if found < ordered[max(0, k - 1)] or found > ordered[min(n - 1, k + 1)]:
                    wrong += 1
                if k * 1.0 / (n - 1) * (n - 1) == k and found != ordered[k]:
                    wrong += 1
            if n % 2 == 1 and median(array) != ordered[n // 2]:
                wrong += 1
            asked = [0.0, 12.5, 50.0, 99.9, 100.0]
            for found, q in zip(percentile(array, asked), asked):
                if found != percentile(array, q):
                    wrong += 1
            many = Array([k * 2.5 for k in range(41)])
            for found, q in zip(percentile(array, many), many):
                if found != percentile(array, q):
                    wrong += 1
            array[n // 2] = nan
            for found in percentile(array, asked):
                if not isnan(found):
                    wrong += 1
            for found in percentile(array, many):
                if not isnan(found):
                    wrong += 1
    few = Array([4.0, 1.0, inf, 2.0])
    for found, q in zip(percentile(few, [0.0, 40.0, 50.0]), [0.0, 40.0, 50.0]):
        if found != percentile(few, q):
            wrong += 1
    if not isnan(percentile(few, 100.0)) or not isnan(percentile(few, [0.0, 50.0, 100.0])[2]):
        wrong += 1
    print(wrong)
";
    let directory = package("stats-long-quantiles", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert!(run.status.success(), "{}", stderr(&run));
    assert_eq!(String::from_utf8_lossy(&run.stdout), "0\n");
    Ok(())
}

/// The second program: histograms, covariances and correlations.
const HISTOGRAMS: &str = "\
from stats import corrcoef, cov, histogram


def main():
    n = 1003
    a = Array.zeros(n)
    b = Array.zeros(n)
    for i in range(n):
        a[i] = ((i * 7919) % 1009) * 0.37 - 50.0 + 1.0 / (i + 1.0)
        b[i] = 0.3 * a[i] + ((i * 31) % 17) * 0.7
    for bins in [1, 3, 10, 37]:
        counts, edges = histogram(a, bins)
        for k in range(bins):
            print(counts[k], edges[k])
        print(edges[bins])
    counts, edges = histogram(Array([2.0, 2.0, 2.0]), 4)
    print(counts)
    print(edges)
    counts, edges = histogram(Array.zeros(0), 2)
    print(counts)
    print(edges)
    c = cov(a, b)
    r = corrcoef(a, b)
    for i in range(2):
        for j in range(2):
            print(f\"{c[i, j]:.14g} {r[i, j]:.14g}\")
    print(f\"{corrcoef(a, a * -2.0)[0, 1]:.14g}\")
    print(cov(Array([1.0]), Array([2.0]))[0, 1])
";

/// What `NumPy` 2.5 prints for the same arrays. The covariances and correlations are printed
/// to 14 significant digits, since `NumPy` forms their products through BLAS, whose last bit
/// depends on the machine (decision 0042).
const HISTOGRAMS_EXPECTED: &str = "1003 -49.62591836734694\n\
322.9613054830287\n\
335 -49.62591836734694\n\
334 74.56982291611159\n\
334 198.76556419957012\n\
322.9613054830287\n\
102 -49.62591836734694\n\
100 -12.367195982309383\n\
101 24.891526402728175\n\
99 62.15024878776573\n\
100 99.40897117280329\n\
101 136.66769355784086\n\
99 173.9264159428784\n\
100 211.18513832791595\n\
101 248.44386071295352\n\
100 285.7025830979911\n\
322.9613054830287\n\
29 -49.62591836734694\n\
27 -39.55599339841787\n\
27 -29.4860684294888\n\
27 -19.41614346055973\n\
28 -9.346218491630658\n\
26 0.7237064772984141\n\
27 10.79363144622748\n\
27 20.863556415156552\n\
27 30.933481384085624\n\
28 41.0034063530147\n\
27 51.07333132194377\n\
26 61.14325629087284\n\
27 71.2131812598019\n\
28 81.28310622873099\n\
27 91.35303119766004\n\
27 101.42295616658913\n\
26 111.49288113551819\n\
27 121.56280610444725\n\
28 131.63273107337633\n\
27 141.7026560423054\n\
27 151.77258101123448\n\
27 161.84250598016354\n\
26 171.91243094909262\n\
28 181.98235591802168\n\
27 192.05228088695074\n\
27 202.12220585587983\n\
27 212.1921308248089\n\
28 222.26205579373797\n\
26 232.33198076266703\n\
27 242.4019057315961\n\
27 252.4718307005252\n\
27 262.54175566945423\n\
28 272.6116806383833\n\
26 282.68160560731235\n\
27 292.7515305762414\n\
27 302.8214555451706\n\
28 312.89138051409964\n\
322.9613054830287\n\
[0 0 3 0]\n\
[1.5  1.75 2.   2.25 2.5 ]\n\
[0 0]\n\
[0.  0.5 1. ]\n\
11638.732926211 1\n\
3484.8594436771 0.99440826997729\n\
3484.8594436771 0.99440826997729\n\
1055.2014393742 1\n\
-1\n\
nan\n\
";

/// Histograms with 1, 3, 10 and 37 bins, of equal elements and of no elements, match
/// `NumPy`'s counts and edges exactly; covariance and correlation matrices match `NumPy`'s to 14
/// digits, a perfectly anticorrelated pair gives -1, and one element gives NaN.
#[test]
fn histograms_and_covariances_print_what_numpy_prints() -> io::Result<()> {
    let directory = package("stats-histograms", &[("main.byn", HISTOGRAMS)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), HISTOGRAMS_EXPECTED);
    Ok(())
}

/// Bins narrower than the spacing of `f64` at the data panic with `NumPy`'s words, where ten
/// bins over `1e16` to `1e16 + 4` gave edges that took three values (roadmap 1.9.395, issue
/// #1147); two bins there still give `NumPy`'s `[1 2]`.
#[test]
fn histogram_with_too_many_bins_panics() -> io::Result<()> {
    let program = "\
from stats import histogram


def main():
    counts, edges = histogram(Array([1.0e16, 1.0e16 + 2.0, 1.0e16 + 4.0]), 2)
    print(counts)
    print(histogram(Array([1.0e16, 1.0e16 + 2.0, 1.0e16 + 4.0]), 10))
";
    let directory = package("stats-histogram-bins", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert!(!run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "[1 2]\n");
    assert!(
        stderr(&run).contains("Too many bins for data range"),
        "{}",
        stderr(&run)
    );
    Ok(())
}

/// Arguments no histogram has, each with `NumPy`'s words: a range that falls, edges that fall, and
/// weights for other elements.
#[test]
fn histogram_arguments_that_do_not_fit_panic() -> io::Result<()> {
    let calls = [
        (
            "3, range=(2.0, 1.0)",
            "max must be larger than min in range parameter.",
        ),
        (
            "Array([0.0, 2.0, 1.0])",
            "`bins` must increase monotonically, when an array",
        ),
        (
            "3, weights=Array([1.0])",
            "weights should have the same shape as a.",
        ),
    ];
    for (index, (arguments, message)) in calls.iter().enumerate() {
        let program = format!(
            "from stats import histogram\n\n\ndef main():\n    \
             print(histogram(Array([1.0, 2.0]), {arguments}))\n"
        );
        let name = format!("stats-histogram-refused-{index}");
        let directory = package(&name, &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output()?;
        assert!(stderr(&run).contains(message), "{}", stderr(&run));
    }
    Ok(())
}

/// A library function is compiled only into a program that calls it: a program that never
/// calls `median` has no `median` in its module, so the library costs it nothing.
#[test]
fn library_functions_are_compiled_only_when_called() {
    let compiled = |program: &str| {
        let mut session = driver::Session::new();
        session.add_file("main.byn", program).unwrap();
        session.compile(None, driver::Profile::Debug).unwrap()
    };
    let unused = compiled("def main():\n    print(1)\n");
    assert!(!unused.contains("<std>.stats.median"), "{unused}");
    let used = compiled(
        "from stats import median\n\n\ndef main():\n    print(median(Array([2.0, 1.0])))\n",
    );
    assert!(used.contains("@\"<std>.stats.median\""), "{used}");
}

/// Medians and quantiles of arrays long enough to be read where they lie, against the element at
/// that place of the array sorted.
const LONG_ARRAYS: &str = "\
from math import floor, inf, nan
from stats import median, quantile


def filled(kind: int, n: int) -> Array[f64, 1]:
    a = Array.zeros(n)
    for i in range(n):
        if kind == 0:
            a[i] = float((i * 7919) % 100003) * 0.1
        elif kind == 1:
            a[i] = float(i)
        elif kind == 2:
            a[i] = float(-i)
        elif kind == 3:
            a[i] = 4.0
        elif kind == 4:
            a[i] = float(i % 3)
        elif kind == 5:
            a[i] = inf if i % 5 == 0 else float((i * 31) % 1013)
        elif kind == 6:
            # What the sample of 5,000 elements reads, every 17th from the 9th, is far above the
            # rest, so it misleads.
            a[i] = 1.0e6 + float(i) if i % 17 == 8 else float((i * 31) % 1013)
    return a


def between(ordered: list[f64], q: f64) -> f64:
    place = float(len(ordered) - 1) * q
    below = min(floor(place), len(ordered) - 2)
    share = place - float(below)
    apart = ordered[below + 1] - ordered[below]
    if share >= 0.5:
        return ordered[below + 1] - apart * (1.0 - share)
    return ordered[below] + apart * share


def main():
    checked = 0
    for n in [2499, 2500, 2501, 5000, 140000, 140001]:
        for kind in range(7):
            a = filled(kind, n)
            ordered = sorted([value for value in a])
            half = n // 2
            middle = ordered[half]
            if n % 2 == 0:
                middle = (ordered[half - 1] + ordered[half]) / 2.0
            if median(a) != middle:
                print(\"median\", n, kind, median(a), middle)
            for q in [0.0, 0.001, 0.3, 0.5, 0.75, 0.9999, 1.0]:
                expected = between(ordered, q)
                found = quantile(a, q)
                if found != expected and not (found != found and expected != expected):
                    print(\"quantile\", n, kind, q, found, expected)
                checked += 1
            a[n - 1] = nan
            print(median(a), quantile(a, 0.25), end=\" \")
        print(n)
    print(checked)
";

/// The median and the quantiles of a long array, which is read twice where it lies instead of
/// copied and partitioned, are the elements of the sorted array: for values in any order, all
/// equal, with infinities, on both sides of the shortest long array and of the elements one core
/// reads, and where the sample that brackets the element misleads. A NaN gives NaN.
#[test]
fn long_arrays_give_the_elements_of_the_sorted_array() -> io::Result<()> {
    let directory = package("stats-long", &[("main.byn", LONG_ARRAYS)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert!(run.status.success(), "{}", stderr(&run));
    let gaps = "nan nan ".repeat(7);
    let mut expected: Vec<String> = [2499, 2500, 2501, 5000, 140_000, 140_001]
        .iter()
        .map(|n| format!("{gaps}{n}"))
        .collect();
    expected.push("294\n".to_owned());
    assert_eq!(String::from_utf8_lossy(&run.stdout), expected.join("\n"));
    Ok(())
}
