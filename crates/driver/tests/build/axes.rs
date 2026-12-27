//! Reductions along one axis (roadmap 3.9), built and run: `sum`, `min` and `max` with an axis
//! print what `NumPy` 2.5 prints for the same program, bit for bit, and a `min` along an empty
//! axis panics as `NumPy`'s raises.
//!
//! Reductions along several axes at once (roadmap 1.14.19) are here too: `sum`, `min`, `max`,
//! `mean`, `var` and `std` with a tuple of axes, against `NumPy` the same way.

/// `min` and `max` along the last axes, a stretch of each row at a time (roadmap 3.10.18).
mod extremes;
/// `keepdims=True` on the reductions (roadmap 1.14.19).
mod kept;
mod large;
/// Sums along an axis of a transposed array or one with an axis of length 1 (issue #853).
mod layout;
/// `prod`, whole and along an axis (roadmap 1.14.21).
mod products;
mod stacks;
/// `any` and `all` along an axis (roadmap 1.14.37).
mod truths;

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns its exit code, standard output
/// and panic report.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    Ok((
        run.status.code(),
        String::from_utf8_lossy(&run.stdout).into_owned(),
        panic_report(&run),
    ))
}

/// Float sums along the last axis, pairwise per row, along the first, one element at a time,
/// and through a strided view; sums, minimums and maximums of a rank-3 array and of integers;
/// a NaN that wins its row and column; and a vector reduced to one number. Every line is what
/// `NumPy` prints, and each float sum is printed in full so a different order would show.
#[test]
fn axis_reductions_print_what_numpy_prints() {
    let program = "\
import math


def show(v: Array[f64, 1]):
    for i in range(v.shape[0]):
        print(v[i])


def main():
    a = Array.zeros((3, 20))
    for i in range(3):
        for j in range(20):
            a[i, j] = 1.0 / (i + j + 1.0) + 0.1 * j
    show(a.sum(axis=1))
    show(a.sum(axis=0))
    show(a.sum(-1))
    show(a[:, 1:19:2].sum(axis=1))
    c = Array.zeros((4, 3, 5))
    for i in range(4):
        for j in range(3):
            for k in range(5):
                c[i, j, k] = 0.1 * i + 0.3 * j - 0.7 * k
    s = c.sum(axis=1)
    print(s.shape)
    print(s)
    print(c.min(axis=0))
    print(c.max(axis=2))
    n = Array.zeros((2, 3), dtype=i64)
    for i in range(2):
        for j in range(3):
            n[i, j] = i * 10 + j
    print(n.sum(axis=0))
    print(n.max(axis=1))
    print(n.min(axis=-2))
    a[1, 4] = math.nan
    print(a.max(axis=1))
    print(a.min(axis=0)[4])
    v = Array([3.0, -1.0, 2.0])
    print(v.sum(axis=0))
    print(v.min(axis=-1))
";
    let (code, stdout, report) = run("axes-numpy", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        stdout,
        "\
22.59773965714368
21.645358704762735
21.190813250217275
1.8333333333333333
1.3833333333333333
1.3833333333333333
1.5166666666666666
1.7095238095238097
1.9345238095238093
2.178968253968254
2.436111111111111
2.7020202020202024
2.9742424242424246
3.2511655011655005
3.5316849816849816
3.8150183150183157
4.100595238095238
4.387990196078432
4.67687908496732
4.967010663914689
5.258187134502925
5.550250626566417
5.843073593073593
22.59773965714368
21.645358704762735
21.190813250217275
9.514484126984128
9.233255530159557
9.064484126984128
(4, 5)
[[ 0.9 -1.2 -3.3 -5.4 -7.5]
 [ 1.2 -0.9 -3.  -5.1 -7.2]
 [ 1.5 -0.6 -2.7 -4.8 -6.9]
 [ 1.8 -0.3 -2.4 -4.5 -6.6]]
[[ 0.  -0.7 -1.4 -2.1 -2.8]
 [ 0.3 -0.4 -1.1 -1.8 -2.5]
 [ 0.6 -0.1 -0.8 -1.5 -2.2]]
[[0.  0.3 0.6]
 [0.1 0.4 0.7]
 [0.2 0.5 0.8]
 [0.3 0.6 0.9]]
[10 12 14]
[ 2 12]
[0 1 2]
[1.95              nan 1.94545455]
nan
4.0
-1.0
"
    );
}

/// `Fixed` arrays reduce to `Fixed` arrays, and a view that walks both axes backwards sums each
/// row in `NumPy`'s order.
#[test]
fn fixed_arrays_and_reversed_views_reduce_as_numpy_does() {
    let program = "\
Mat = Fixed[f64, (2, 3)]


def main():
    m = Mat((1.5, -2.0, 0.25), (4.0, 0.5, -1.0))
    print(m.sum(axis=0))
    print(m.sum(axis=1))
    print(m.max(axis=-1))
    a = Array.zeros((2, 12))
    for i in range(2):
        for j in range(12):
            a[i, j] = 1.0 / (j + 1.0) + i
    r = a[::-1, ::-1].sum(axis=1)
    print(r[0])
    print(r[1])
";
    let (code, stdout, report) = run("axes-fixed", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        stdout,
        "\
[ 5.5  -1.5  -0.75]
[-0.25  3.5 ]
[1.5 4. ]
15.103210678210678
3.103210678210678
"
    );
}

/// A `min` along an axis of length 0 panics even though the other axis is long, and a `max`
/// along a long axis of an array with no rows gives an empty array, as `NumPy`'s do.
#[test]
fn an_extreme_along_an_empty_axis_panics() {
    let program = "\
def main():
    a = Array.zeros((0, 3))
    print(a.sum(axis=0))
    print(a.max(axis=1))
    print(a.min(axis=0))
";
    let (code, stdout, report) = run("axes-empty", program).unwrap();
    assert_eq!(code, Some(101));
    assert_eq!(stdout, "[0. 0. 0.]\n[]\n");
    assert_eq!(
        report,
        "panic: `a.min(axis=0)` of an empty array\n  --> main.byn:5:11\n"
    );
}

/// A sum of `bool` elements counts the `True` ones and gives an `int`, whole or along an axis,
/// as `NumPy` does, so `values.isna().sum()` is the number of missing values (roadmap 1.9.36).
/// Before, the checker typed the sum as a `bool` and the backend could not add two of them.
#[test]
fn sums_of_bools_count_the_true_elements() {
    let program = "\
def main():
    grid = Array.ones((2, 3))
    grid[0, 1] = -1.0
    mask = grid > 0.0
    print(mask.sum(axis=0), mask.sum(axis=1), mask.sum())
    flags = Array([True, False, True])
    count: int = flags.sum()
    print(count, flags.sum(axis=0), Array([False]).sum())
    values: list[f64 | None] = [1.0, None, 3.0, None, None]
    print(Array(values).isna().sum())
";
    let (code, stdout, report) = run("axes-bools", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, "[2 1 2] [2 3] 5\n2 2 0\n3\n");
}

/// `min` and `max` of `bool` elements order `False` before `True`, as `NumPy` does, whole or
/// along an axis (roadmap 1.9.40); before, the backend could not compare two `bool`s.
#[test]
fn extremes_of_bools_order_false_first() {
    let program = "\
def main():
    grid = Array.ones((2, 3))
    grid[0, 1] = -1.0
    mask = grid > 0.0
    print(mask.min(), mask.max(), mask.min(axis=0), mask.max(axis=1))
    print(Array([True, True]).min(), Array([False]).max())
";
    let (code, stdout, report) = run("axes-bool-extremes", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        stdout,
        "False True [ True False  True] [ True  True]\nTrue False\n"
    );
}

/// A program that reduces arrays of rank 2, 3 and 4 along every kind of tuple of axes.
const TUPLE_PROGRAM: &str = "\
Cube = Fixed[f64, (2, 3, 4)]


def show(v: Array[f64, 1]):
    for i in range(v.shape[0]):
        print(v[i])


def main():
    a = Array.zeros((5, 9))
    for i in range(5):
        for j in range(9):
            a[i, j] = ((i * 7 + j * 3) % 11 - 5) * 1000.0 + 1.0 / (i + 2 * j + 1.0)
    c = Array.zeros((4, 3, 21))
    for i in range(4):
        for j in range(3):
            for k in range(21):
                step = (i * 7 + j * 3 + k * 5) % 11 - 5
                c[i, j, k] = step * 1e3 + 1.0 / (i + 2 * j + 3 * k + 1.0)
    d = Array.zeros((3, 4, 2, 13))
    for i in range(3):
        for j in range(4):
            for k in range(2):
                for m in range(13):
                    step = (i + j * 3 + k * 5 + m * 7) % 13 - 6
                    d[i, j, k, m] = step * 1e2 + 0.1 * m / (i + j + k + 1.0)
    n = Array.zeros((2, 3, 4), dtype=i64)
    for i in range(2):
        for j in range(3):
            for k in range(4):
                n[i, j, k] = i * 100 + j * 10 + k
    print(a.sum(axis=(0, 1)), a.sum(), a.sum((1, 0)), a.sum(axis=(-1, -2)))
    print(a.min(axis=(0, 1)), a.max(axis=(0, 1)), a.mean(axis=(0, 1)), a.mean())
    print(a.var(axis=(0, 1)), a.var(), a.std(axis=(0, 1), ddof=1), a.std(ddof=1))
    show(a.sum(axis=(0,)))
    show(c.sum(axis=(0, 1)))
    show(c.sum(axis=(0, 2)))
    show(c.sum(axis=(1, 2)))
    show(c.sum(axis=(-1, 0)))
    print(c.sum(axis=(0, 1, 2)), c.sum(), c.var(axis=(0, 1, 2)), c.var())
    show(c.mean(axis=(0, 2)))
    show(c.var(axis=(0, 2), ddof=1))
    show(c.std(axis=(1, 2)))
    show(c.min(axis=(1, 2)))
    show(c.max(axis=(0, 2)))
    show(d.sum(axis=(0, 1, 2)))
    show(d.sum(axis=(0, 1, 3)))
    show(d.sum(axis=(0, 2, 3)))
    show(d.sum(axis=(1, 2, 3)))
    show(d.mean(axis=(0, 1, 3)))
    show(d.std(axis=(0, 2, 3), ddof=1))
    e = d.sum(axis=(0, 3))
    print(e.shape, e[0, 0], e[0, 1], e[3, 0], e[3, 1])
    print(d.sum(axis=(0, 1, 2, 3)), d.sum(), d.max(axis=(1, 3)).shape)
    print(n.sum(axis=(0, 1)), n.sum(axis=(0, 2)), n.sum(axis=(1, 2)), n.sum(axis=(0, 1, 2)))
    print(n.min(axis=(0, 2)), n.max(axis=(1, 2)), (n > 12).sum(axis=(0, 2)))
    kept = c.sum(axis=(0, 2), keepdims=True)
    print(kept.shape, kept[0, 0, 0], kept[0, 1, 0], kept[0, 2, 0])
    print(c.mean(axis=(1, 2), keepdims=True).shape, c.sum(axis=(0, 1, 2), keepdims=True).shape)
    print(n.sum(axis=(0, 2), keepdims=True))
    z = (c - c.mean(axis=(0, 2), keepdims=True)) / c.std(axis=(0, 2), keepdims=True)
    show(z.sum(axis=(0, 2)))
    show((c * c).sum(axis=(1, 2)))
    show(c[:, :, 1:20:2].sum(axis=(0, 2)))
    show(c[:, ::-1, ::2].sum(axis=(1, 2)))
    show(d[:, ::2, :, :].sum(axis=(0, 2, 3)))
    c.fill(-0.0)
    print(c.sum(axis=(1, 2)), c.sum(axis=(0, 2)), c.sum(axis=(0, 1, 2)), c.min(axis=(1, 2)))
    empty = Array.zeros((0, 3, 4))
    print(empty.sum(axis=(0, 1)), empty.sum(axis=(1, 2)).shape, empty.sum(axis=(0, 2)))
    f = Cube(
        (
            (-4999.0, 0.5, 5000.25, -999.875),
            (-1999.5, 3000.25, -2999.875, 2000.0625),
            (1000.25, -4999.875, 0.0625, 5000.03125),
        ),
        (
            (2000.5, -3999.75, 1000.125, -4999.9375),
            (5000.25, -999.875, 4000.0625, -1999.96875),
            (-2999.875, 2000.0625, -3999.96875, 1000.015625),
        ),
    )
    s = f.sum(axis=(0, 2))
    print(s[0], s[1], s[2], f.sum(axis=(0, 1, 2)), f.sum())
    q = f.var(axis=(1, 2), ddof=1)
    print(q[0], q[1], f.max(axis=(-1, 1)), f.mean(axis=(0, 1)))
";

/// What `NumPy` 2.5 prints for [`TUPLE_PROGRAM`] written with `numpy`.
const TUPLE_PRINTED: &str = "\
10006.440388979783 10006.440388979783 10006.440388979783 10006.440388979783
-4999.916666666667 5000.25 222.3653419773285 222.3653419773285
10083789.267616509 10083789.267616509 3211.3807461006513 3211.3807461006513
1002.2833333333331
5001.092857142857
-1999.2543650793648
2000.5698773448776
-4999.537723387723
-999.61073926074
3000.3363418444305
7000.2961773305815
0.2646297115343259
3003.667857142857
-2998.2678210678214
2001.1869158619152
7000.908935917025
-9999.261925269433
6000.62186869998
0.5375301586291243
-5999.52653966501
10000.423104432388
-6999.617530906084
-1999.6510211162667
3000.3208966770176
-2999.7029925101133
2000.2764356355076
7000.258533813416
-9999.757186900588
6000.228897235134
0.2164919040242239
-5999.794636447743
10000.195324462078
-6999.813777976813
-1994.1998810931486
-2995.8437867308376
7003.493027904087
-995.7563494809117
3.4257090855219303
1003.0242008922255
2002.7557995832647
-1994.1998810931486
-2995.8437867308376
7003.493027904087
2013.4493600800943 2013.4493600800943 10007849.000319308 10007849.000319308
-23.740474774918436
-35.66480698489092
83.37491699885818
10288505.88302745
10107148.301622447
9980923.287684513
3154.6755347847043
3192.2571116216945
3154.6980566033044
3152.0682795197054
-4999.981481481482
-4999.984375
-4999.983606557377
-4999.984375
5000.25
5000.25
5000.090909090909
-400.0
-499.2690476190477
701.4619047619049
-697.8071428571429
502.92380952380955
403.6547619047619
304.38571428571424
205.1166666666668
105.84761904761906
6.578571428571479
-92.690476190476
-191.9595238095239
-291.2285714285715
33.6699999999998
23.344285714285416
22.749999999999602
14.560000000000173
10.92000000000024
8.784285714285929
26.26000000000022
17.419999999999447
13.33428571428567
0.21583333333333207
0.14964285714285522
376.6380667368818
376.56926644896356
376.599216958821
376.5749923018328
(4, 2) 14.299999999999965 8.449999999999875 4.810000000000002 3.974285714285756
57.014285714285506 57.014285714285506 (3, 2)
[360 366 372 378] [412 492 572] [ 138 1338] 1476
[ 0 10 20] [ 23 123] [4 5 8]
(1, 3, 1) -1994.1998810931486 -2995.8437867308376 7003.493027904087
(4, 1, 1) (1, 1, 1)
[[[412]
  [492]
  [572]]]
4.440892098500626e-16
1.2212453270876722e-15
1.1102230246251565e-15
626990335.558116
642001844.5883327
626999518.3526316
626002336.7969625
-1997.917861636093
-2998.249108289576
7001.537844681805
2.730027921369583
2.044399112867268
1.7449532945067858
1.5591049952181493
22.749999999999602
10.92000000000024
[0. 0. 0. 0.] [0. 0. 0.] 0.0 [-0. -0. -0. -0.]
[0. 0. 0. 0.] (0,) [0. 0. 0.]
-6997.1875 6001.40625 -2999.296875 -3995.078125 -3995.078125
11635528.485995205 10969935.625286678 [5000.25 5000.25] [-3.32895833e+02 -8.33114583e+02  5.00109375e+02  5.46875000e-02]
";

/// Tuples that name every axis, the first axes, the last axes, and axes with one kept between
/// them, in any order and counted from the last; floats, whose sums are printed in full so a
/// different order of additions would show, integers and a mask; statistics with `ddof`;
/// `keepdims=True`; whole-array expressions, strided and reversed views; sums of `-0.0`; an
/// empty array; and a `Fixed` array. Every line is what `NumPy` prints.
#[test]
fn reductions_along_tuples_of_axes_print_what_numpy_prints() {
    let (code, stdout, report) = run("tuple-axes-numpy", TUPLE_PROGRAM).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, TUPLE_PRINTED);
}

/// A `min` along axes of which one has length 0 panics, as `NumPy` raises, and a sum does not.
#[test]
fn an_extreme_along_an_empty_axis_of_a_tuple_panics() {
    let program = "\
def main():
    empty = Array.zeros((3, 0, 4))
    print(empty.sum(axis=(1, 2)))
    print(empty.min(axis=(0, 1)))
";
    let (code, stdout, report) = run("tuple-axes-empty", program).unwrap();
    assert_eq!(stdout, "[0. 0. 0.]\n");
    assert_eq!(code, Some(101));
    assert_eq!(
        report,
        "panic: `empty.min(axis=(0, 1))` of an empty array\n  --> main.byn:4:11\n"
    );
}
