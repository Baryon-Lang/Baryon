//! Assigning to the elements or rows a mask or positions choose from an `Array` of rank 2 or
//! more (roadmap 1.14.18 and 1.14.20), and a `list` or `**=` stored into a choice of any rank
//! (1.14.22), and a choice taken from the array it stores into (1.9.94), built and run: each
//! program prints what the same lines print in `NumPy` 2.5.3, and values of the wrong count or
//! shape panic before anything is written.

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

/// One value, an array of one element for each chosen element, an array of one for all, and
/// in-place operators, through masks of the matrix's shape; then rows chosen by a rank-1 mask
/// and by positions, a row that repeats, one row for all, a matrix assigned to its own rows
/// reordered, and an array of rank 3: every line is `NumPy`'s.
#[test]
fn stores_into_matrices_are_numpys() {
    let program = "\
def main() -> None:
    m = Array([[1.0, -2.0, 3.0], [-4.0, 5.0, -6.0]])
    m[m < 0.0] = 0.0
    print(m)
    m[m > 2.0] = Array([30.0, 50.0])
    print(m)
    m[m == 0.0] = Array([7.0])
    print(m)
    m[m > 10.0] += 1.0
    print(m)
    m[m < 10.0] *= Array([2.0, 3.0, 4.0, 5.0])
    print(m)
    g = Array([[1, 2, 3], [4, 5, 6], [7, 8, 9]])
    g[Array([True, False, True])] = 0
    print(g)
    g[[1, 1]] = Array([[10, 20, 30], [40, 50, 60]])
    print(g)
    g[[0, 2]] = Array([[-1, -2, -3]])
    print(g)
    g[Array([False, True, True])] += Array([[100, 100, 100]])
    print(g)
    g[[2, 2]] -= 1
    print(g)
    g[g > 50] = g[g > 50] * 2
    print(g)
    rows = Array([[1, 2], [3, 4]])
    rows[[1, 0]] = rows
    print(rows)
    cube = Array([[[1, 2], [3, 4]], [[5, 6], [7, 8]]])
    cube[cube % 2 == 0] = 0
    cube[[1]] = Array([[[9, 9], [9, 9]]])
    print(cube)
";
    let (status, printed, errors) = run("chosen-stores", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[[1. 0. 3.]
 [0. 5. 0.]]
[[ 1.  0. 30.]
 [ 0. 50.  0.]]
[[ 1.  7. 30.]
 [ 7. 50.  7.]]
[[ 1.  7. 31.]
 [ 7. 51.  7.]]
[[ 2. 21. 31.]
 [28. 51. 35.]]
[[0 0 0]
 [4 5 6]
 [0 0 0]]
[[ 0  0  0]
 [40 50 60]
 [ 0  0  0]]
[[-1 -2 -3]
 [40 50 60]
 [-1 -2 -3]]
[[ -1  -2  -3]
 [140 150 160]
 [ 99  98  97]]
[[ -1  -2  -3]
 [140 150 160]
 [ 98  97  96]]
[[ -1  -2  -3]
 [280 300 320]
 [196 194 192]]
[[3 4]
 [1 2]]
[[[1 0]
  [3 0]]

 [[9 9]
  [9 9]]]
"
    );
}

/// Values of a lower rank broadcast over the chosen rows (roadmap 1.14.20): a rank-1 row into
/// rows chosen by positions and by a mask, a row of one element, a column that gives each
/// chosen row one value, one row for all, and rows of a rank-3 array: every line is `NumPy`'s.
#[test]
fn values_broadcast_over_chosen_rows_as_numpys() {
    let program = "\
def main() -> None:
    m = Array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]])
    m[[0, 2]] = Array([10.0, 20.0, 30.0])
    print(m)
    m[m[:, 0] > 5.0] = Array([-1.0, -2.0, -3.0])
    print(m)
    m[[1]] = Array([[0.5], [0.25], [0.125]])[0, :]
    print(m)
    c = Array([[1, 2, 3], [4, 5, 6]])
    c[[1, 0]] = Array([[7], [8]])
    print(c)
    c[[0, 1, 0]] = Array([[9, 9, 9]])
    print(c)
    t = Array([[[1, 2], [3, 4]], [[5, 6], [7, 8]]])
    t[[1]] = Array([0, 1])
    print(t)
    t[t[:, 0, 0] > 0] = Array([[7], [8]])
    print(t)
";
    let (status, printed, errors) = run("chosen-stores-broadcast", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[[10. 20. 30.]
 [ 4.  5.  6.]
 [10. 20. 30.]]
[[-1. -2. -3.]
 [ 4.  5.  6.]
 [-1. -2. -3.]]
[[-1.  -2.  -3. ]
 [ 0.5  0.5  0.5]
 [-1.  -2.  -3. ]]
[[8 8 8]
 [7 7 7]]
[[9 9 9]
 [9 9 9]]
[[[1 2]
  [3 4]]

 [[0 1]
  [0 1]]]
[[[7 7]
  [8 8]]

 [[0 1]
  [0 1]]]
"
    );
}

/// A `list` stored into a choice, flat or nested, written out or held in a variable, gives each
/// chosen element or row its own value as the array it builds would, and `**=` raises each
/// chosen element, on arrays of rank 1 and 2 (roadmap 1.14.22): every line is `NumPy`'s.
#[test]
fn lists_and_powers_store_into_choices_as_numpys() {
    let program = "\
def main():
    a = Array([1.0, -2.0, 3.0, -4.0])
    a[a < 0.0] **= 2.0
    print(a)
    a[a > 2.0] = [10.0, 20.0, 30.0]
    print(a)
    a[[3, 0]] **= 0.5
    print(a)
    xs = [1.0, 2.0]
    a[[0, 1]] = xs
    print(a)
    a[a > 15.0] = [0.25]
    print(a)
    n = Array([1, 2, 3, 4, 5])
    n[n % 2 == 1] **= 3
    print(n)
    n[[4, 0]] = [7, 8]
    print(n)
    m = Array([[1.0, 2.0], [3.0, 4.0]])
    m[m > 1.5] = [7.0, 8.0, 9.0]
    print(m)
    m[[0]] = [[5.0, 6.0]]
    print(m)
    m[[1, 0]] = [0.5, 1.5]
    print(m)
    m[m > 1.0] **= 2.0
    print(m)
    rows = [[1.0, 2.0], [3.0, 4.0]]
    m[[1, 0]] = rows
    print(m)
";
    let (status, printed, errors) = run("chosen-stores-lists", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[ 1.  4.  3. 16.]
[ 1. 10. 20. 30.]
[ 1.         10.         20.          5.47722558]
[ 1.          2.         20.          5.47722558]
[1.         2.         0.25       5.47722558]
[  1   2  27   4 125]
[ 8  2 27  4  7]
[[1. 7.]
 [8. 9.]]
[[5. 6.]
 [8. 9.]]
[[0.5 1.5]
 [0.5 1.5]]
[[0.5  2.25]
 [0.5  2.25]]
[[3. 4.]
 [1. 2.]]
"
    );
}

/// Values whose count is neither the number chosen nor 1, rows of another length, a position
/// past the first axis, and an in-place operand of another row length panic before anything
/// is written, naming the dimension, where `NumPy` raises `ValueError` or `IndexError`.
#[test]
fn stores_of_the_wrong_shape_panic() {
    let cases = [
        (
            "g[g > 2] = Array([1, 2])",
            "panic: array lengths differ in dimension 0: 4 and 2",
        ),
        (
            "g[[0, 1]] = Array([[1, 2], [3, 4]])",
            "panic: array lengths differ in dimension 1: 3 and 2",
        ),
        (
            "g[[0, 1]] = Array([[1, 2, 3], [4, 5, 6], [7, 8, 9]])",
            "panic: array lengths differ in dimension 0: 2 and 3",
        ),
        (
            "g[[0, 1]] = Array([1, 2])",
            "panic: array lengths differ in dimension 1: 3 and 2",
        ),
        (
            "g[[0, 1, 0]] = Array([[1], [2]])",
            "panic: array lengths differ in dimension 0: 3 and 2",
        ),
        (
            "g[g > 2] = [1, 2]",
            "panic: array lengths differ in dimension 0: 4 and 2",
        ),
        (
            "g[[0, 5]] = 1",
            "panic: index 5 is out of range for dimension 0 of length 2",
        ),
        (
            "g[[0]] += Array([[1, 2]])",
            "panic: array lengths differ in dimension 1: 3 and 2",
        ),
    ];
    for (number, (store, report)) in cases.into_iter().enumerate() {
        let program = format!(
            "\
def main() -> None:
    g = Array([[1, 2, 3], [4, 5, 6]])
    {store}
    print(g)
"
        );
        let name = format!("chosen-stores-panic-{number}");
        let (status, printed, errors) = run(&name, &program).unwrap();
        assert_eq!(status, Some(101), "{store}");
        assert_eq!(printed, "", "{store}");
        assert_eq!(errors, report, "{store}");
    }
}

/// A mask or positions taken from the array they store into, or from a view of it, by `=`
/// and by `op=`, of rank 1 and 2, with one value and with an array of values (roadmap 1.9.94,
/// Neon's 1.9.955): the choice is read as it was before the store, as `NumPy` reads it, where
/// before the fix the store overwrote it as it went, giving `[1 2 2]` for `idx[idx] = 2` and
/// a false out-of-range panic for `a[a] += 10`. Every line is `NumPy`'s.
#[test]
fn choices_taken_from_the_stored_array_are_read_first() {
    let program = "\
def main() -> None:
    m = Array([[True, True], [True, True]])
    m[m[0, :]] = False
    print(m)
    idx = Array([1, 0, 2])
    idx[idx] = 2
    print(idx)
    b = Array([2, 0, 1])
    b[b] = b
    print(b)
    k = Array([1, 0, 2])
    k[k[:]] *= 3
    print(k)
    g = Array([[1, 0], [0, 1]])
    g[g[0, :]] = Array([7, 8])
    print(g)
    a = Array([1, 0, 2])
    a[a] += 10
    print(a)
    h = Array([[1, 0, 1], [2, 2, 0], [0, 1, 1]])
    h[h[:, 0]] += 5
    print(h)
    f = Array([[True, False], [False, True]])
    f[f] = Array([False, True])
    print(f)
    c = Array([2, 2, 0, 1])
    c[c[1:]] = Array([9, 8, 7])
    print(c)
    p = Array([True, False, True])
    p[p] = p[::-1][p]
    print(p)
";
    let (status, printed, errors) = run("aliased-choices", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[[False False]
 [False False]]
[2 2 2]
[0 1 2]
[3 0 6]
[[7 8]
 [7 8]]
[11 10 12]
[[6 5 6]
 [7 7 5]
 [5 6 6]]
[[False False]
 [False  True]]
[8 7 9 1]
[ True False  True]
"
    );
}

/// A `Fixed` value stored into an array of `Fixed` elements through a mask or positions is one
/// element, not an array of them (roadmap 1.9.872, Neon's issue #1325); a scalar into a float array
/// still fills every chosen place.
#[test]
fn a_fixed_value_stored_through_a_mask_or_positions() {
    let program = r"F22 = Fixed[i64, (2, 2)]


def main():
    af = Array([F22.zeros(), F22.ones(), F22.zeros()])
    v = F22.fill(1)
    af[Array([True, False, False])] = v
    af[Array([2])] = F22.fill(5)
    print(af[0], af[1], af[2])
    xs = Array([1.0, 2.0, 3.0])
    xs[Array([True, False, True])] = 9.0
    print(xs)
";
    let (status, printed, report) =
        run("a-fixed-value-stored-through-a-mask-or-positions", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[[1 1]
 [1 1]] [[1 1]
 [1 1]] [[5 5]
 [5 5]]
[9. 2. 9.]
"
    );
}
