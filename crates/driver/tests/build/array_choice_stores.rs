//! Assigning to the elements a mask or positions choose (roadmap 1.14.11), built and run:
//! `a[mask] = values`, `a[positions] = values` and the in-place operators print what the
//! same lines print in `NumPy` 2.5.3, and values of the wrong length panic.

use super::{baryon_build, package};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name` and runs it, giving its exit status, what it printed
/// and the first line it wrote to standard error.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable).output()?;
    let errors = String::from_utf8_lossy(&ran.stderr);
    Ok((
        ran.status.code(),
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        errors.lines().next().unwrap_or_default().to_owned(),
    ))
}

/// Arrays assigned through masks and positions, in-place operators with a number and with
/// an array, positions that repeat, one value for all, the array itself and a slice of it as
/// the values, an `InOut` parameter, whole numbers, `bool`s, complex numbers, empty choices
/// and a mask that may hold `None`: every line is what `NumPy` prints for the same lines,
/// but the last two, whose mask `NumPy` has no like of and which were worked out by hand.
#[test]
fn stores_to_chosen_elements_are_numpys() {
    let program = "\
def bump(a: InOut[Array[f64, 1]], m: Array[bool, 1]) -> None:
    a[m] += 0.5


def main() -> None:
    a = Array([1.0, 2.0, 3.0, 4.0])
    m = a > 2.0
    a[m] = Array([9.0, 8.0])
    print(a)
    a[m] += 1.0
    print(a)
    a[[0, 0]] += 1.0
    print(a)
    a[[0, 1]] = Array([5.0, 6.0])
    print(a)
    a[m] *= Array([2.0, 3.0])
    print(a)
    a[[0, 0, 1]] = Array([5.0, 6.0, 7.0])
    print(a)
    a[[0, 0, 1]] += Array([1.0, 10.0, 100.0])
    print(a)
    a[m] = Array([7.0])
    print(a)
    a[[3, 2, 1, 0]] = a
    print(a)
    a[a > 6.5] = a[:4]
    print(a)
    a[m] -= a[m] / 2.0
    print(a)
    a[Array([1, 2])] /= 4.0
    print(a)
    bump(a, m)
    print(a)
    i = Array([1, 2, 3, 4])
    i[i > 2] += 10
    i[[0, 0]] *= 5
    i[i > 100] = Array([1])
    i[[1]] -= Array([7])
    print(i)
    flags = i > 5
    flags[[0, 1]] = Array([True, True])
    print(flags)
    z = a.astype(complex128)
    z[m] *= z[m]
    print(z)
    e: Array[f64, 1] = Array.zeros(0)
    a[a > 900.0] = e
    a[a > 900.0] += e
    a[m] += Array([10.0])
    a[[0, 0]] -= Array([1.0])
    print(a)
    bids: Array[f64 | None, 1] = Array([1.0, None, 3.0, 0.5])
    a[bids > 0.75] = Array([-1.0, -2.0])
    a[bids > 0.75] *= 3.0
    a[[1]] //= 2.0
    a[[3]] %= 5.0
    print(a)
";
    let (status, printed, errors) = run("array-choice-stores-values", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[1. 2. 9. 8.]
[ 1.  2. 10.  9.]
[ 2.  2. 10.  9.]
[ 5.  6. 10.  9.]
[ 5.  6. 20. 27.]
[ 6.  7. 20. 27.]
[ 16. 107.  20.  27.]
[ 16. 107.   7.   7.]
[  7.   7. 107.  16.]
[  7.   7. 107.  16.]
[ 7.   7.  53.5  8. ]
[ 7.     1.75  13.375  8.   ]
[ 7.     1.75  13.875  8.5  ]
[ 5 -5 13 14]
[ True  True  True  True]
[  7.      +0.j   1.75    +0.j 192.515625+0.j  72.25    +0.j]
[ 6.     1.75  23.875 18.5  ]
[-3.   0.  -6.   3.5]
"
    );
}

/// `a[positions] += x` with a position that repeats changes that element once, from its value
/// before the statement, and keeps the last result, as `NumPy`'s buffered `+=` does.
#[test]
fn a_repeated_position_is_changed_once() {
    let program = "\
def main() -> None:
    counts = Array([0, 0, 0])
    counts[[0, 0, 2]] += 1
    print(counts)
    a = Array([1.0, 2.0])
    a[[0, 0, 1, 0]] += Array([10.0, 20.0, 30.0, 40.0])
    print(a)
    a[Array([1, 1])] *= 3.0
    print(a)
";
    let (status, printed, errors) = run("array-choice-stores-repeats", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(printed, "[1 0 1]\n[41. 32.]\n[41. 96.]\n");
}

/// Values that are neither one for each chosen element nor one for all panic before anything
/// is written, naming the number chosen and the number given, where `NumPy` raises
/// `ValueError`; so does an array of another length in an in-place operator.
#[test]
fn values_of_another_length_panic() {
    let cases = [
        ("a[a > 1.5] = Array([1.0, 2.0])", "3 and 2"),
        ("a[[0, 1, 2]] = Array([1.0, 2.0])", "3 and 2"),
        ("a[a > 1.5] = a[:0]", "3 and 0"),
        ("a[a > 2.5] += Array([1.0, 2.0, 3.0])", "2 and 3"),
    ];
    for (index, (statement, lengths)) in cases.into_iter().enumerate() {
        let program = format!(
            "def main() -> None:\n    a = Array([1.0, 2.0, 3.0, 4.0])\n    {statement}\n    \
             print(a)\n"
        );
        let name = format!("array-choice-stores-length-{index}");
        let (status, printed, errors) = run(&name, &program).unwrap();
        assert_eq!(status, Some(101), "{statement}");
        assert_eq!(printed, "", "{statement}");
        let message = format!("panic: array lengths differ in dimension 0: {lengths}");
        assert_eq!(errors, message, "{statement}");
    }
}

/// The example of the reference's "Choosing elements" prints what its comments say.
#[test]
fn the_reference_example_prints_what_it_says() {
    let program = "\
def main() -> None:
    prices = Array([189.5, 410.0, 190.25, 171.0])
    high = prices > 190.0
    prices[high] = Array([400.0, 190.0])
    print(prices)
    prices[high] *= 2.0
    print(prices)
    prices[[0, 3]] -= Array([0.5, 1.0])
    print(prices)
    counts = Array([0, 0, 0])
    counts[[0, 0, 2]] += 1
    print(counts)
";
    let (status, printed, errors) = run("array-choice-stores-reference", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[189.5 400.  190.  171. ]
[189.5 800.  380.  171. ]
[189. 800. 380. 170.]
[1 0 1]
"
    );
}
