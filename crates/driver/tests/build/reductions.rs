//! `sum`, `min` and `max` of a sequence built and run (roadmap 1.13.13).

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// A list sums as CPython 3.12 sums it, bit for bit: integers exactly, floats with Neumaier's
/// compensation, so `sum([1e16, 1.0, -1e16])` is `1.0`, the first float added plainly to an
/// integer start, and an infinite sum kept infinite. `min` and `max` of a list scan it, and
/// of an array give what `a.min()` gives; `sum` of an array is `a.sum()`. Each line prints
/// what CPython prints for the same program, with `Array(...)` read as `list(...)`.
#[test]
fn sum_min_and_max_of_sequences_build_and_run() {
    let program = r"
import math


def main():
    tenths = [0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1]
    print(sum(tenths), sum([0.1, 0.2, 0.3]), sum([1e16, 1.0, -1e16]))
    print(sum([1, 2, 3]), sum([1, 2, 3], 10), sum([1, 2], 0.5), sum([0.1, 0.2], start=1))
    print(sum([0.1, 0.2], 1.5), sum([1e100, 1.0, -1e100, 1e-100]), sum([3.0, 1e16, -1e16], 10**17))
    print(sum([-0.0]), sum([1e308, 1e308, -1e308]), sum([math.inf, 1.0]), sum([math.inf, -math.inf]))
    print(min([3, 1, 2]), max([3, 1, 2]), min([2.5, 1.5]), max([1.0, 7.25, 3.0]))
    a = Array([1.0, 2.0, 4.0])
    print(sum(a), min(a), max(a))
";
    let directory = package("builtins-reductions", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "1.0 0.6 1.0\n6 16 3.5 1.3\n1.8 1.0 1e+17\n0.0 inf inf nan\n1 3 1.5 7.25\n7.0 1.0 4.0\n"
    );
}

/// `sum(array, start)` is `start + array.sum()` in their common type (roadmap 1.7.56), as
/// `numpy.sum(array, initial=start)` gives it, for an array held, computed in the call, viewed
/// and empty. Integers add exactly before a float start, and narrow ones cannot overflow.
#[test]
fn sum_of_an_array_starts_from_a_number() {
    let program = r"
def main():
    a = Array([0.1, 0.2, 0.3])
    print(sum(a, 1.0), sum(a, start=2), sum(a * 2.0, 0.5), sum(a[1:], 1.0), sum(a) + 1.0)
    small = Array([u8(200), u8(100)])
    print(sum(small, 0.5), sum(small * u8(1), 0.5), sum(Array.zeros(0), 4.0))
    print(sum(Array([1, 2, 3]), 10), sum(Array([f32(0.1), f32(0.2)]), f32(1.0)))
";
    prints(
        "builtins-sum-start",
        program,
        "1.6 2.6 1.7000000000000002 1.5 1.6\n300.5 300.5 4.0\n16 1.3\n",
    )
    .unwrap();
}

/// `sum` of complex numbers in a list or from a generator, and of any numbers from a complex
/// start, compensates each part as CPython 3.14 does (roadmap 1.7.101): `1e16j + 1j - 1e16j`
/// keeps its `1j`, and an infinity or a NaN in one part leaves the other as it is. After a real
/// start the first element is added plainly, so `1e16 + 1.0 - 1e16` is zero. Each line prints
/// what CPython 3.14 prints for the same program.
#[test]
fn complex_numbers_add_part_by_part() {
    prints(
        "builtins-sum-complex",
        r"
from math import inf, nan


def total[T: Number](values: list[T]) -> T:
    return sum(values)


def main():
    signal = [0.1 + 1e16j, 0.2 + 1.0j, 0.3 - 1e16j]
    print(sum(signal), sum(signal, 1.5), sum(signal, start=2j), sum(signal, 1))
    print(sum([0.1, 0.2, 0.3], 1j), sum([1e16, 1.0, -1e16], 0j), sum([1, 2], 0.5j))
    print(sum(z * z.conjugate() for z in signal[1:2]), sum((z * 2 for z in signal), 1.0))
    print(sum((x for x in [0.1, 0.2, 0.3]), 1j), sum([1.0 + 0j, -1e16 + 0j], 1e16), sum([-1j]))
    print(sum([complex(nan, 1.0), 2j]), sum([complex(1.0, inf), 2.0 + 1j]), sum([inf, 1.0], 2j))
    print(total(signal), total([1, 2]), total([0.1, 0.2, 0.3]))
",
        "\
(0.6+1j) (2.1+1j) (0.6+3j) (1.6+1j)
(0.6+1j) (1+0j) (3+0.5j)
(1.04+0j) (2.2+2j)
(0.6+1j) 0j -1j
(nan+3j) (3+infj) (inf+2j)
(0.6+1j) 3 0.6
",
    )
    .unwrap();
}

/// A NaN anywhere in a list makes its `min` and `max` NaN, as for an array, wherever the NaN
/// is (chief designer, 2026-11-10); Python's answer would depend on the order. An empty list
/// panics.
#[test]
fn min_of_a_list_with_nan_is_nan_and_of_an_empty_list_panics() {
    let program = r"
import math


def main():
    print(min([1.0, math.nan, 0.5]), max([math.nan, 1.0]), min([0.5, 2.0, math.nan]))
    empty: list[i64] = []
    print(max(empty))
";
    let directory = package("builtins-reductions-panic", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "nan nan nan\n");
    assert_eq!(
        panic_report(&ran),
        "panic: `max(empty)` of an empty list\n  --> main.byn:8:11\n"
    );
}
