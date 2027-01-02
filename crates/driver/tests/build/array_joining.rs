//! `Array.concatenate` and `Array.stack` of rank-1 arrays (roadmap 1.14.9) and of any rank
//! along an axis (1.14.15), built and run: the program prints what the same lines print in
//! `NumPy` 2.5.3, the arrays joined are still usable afterwards, and joining arrays whose
//! lengths differ where they must match panics.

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

/// Floats, whole numbers, `bool`s, complex numbers, one array alone, the same array several
/// times, empty arrays, borrowed parameters, and views of a reversed array and of a matrix:
/// every line is what `NumPy` prints for the same lines, and `a` and `b` print unchanged after
/// they were joined.
#[test]
fn joined_arrays_are_numpys() {
    let program = "\
def ends(a: Array[f64, 1], b: Array[f64, 1]) -> Array[f64, 1]:
    return Array.concatenate([a[:1], b[len(b) - 1 :]])


def main() -> None:
    a = Array([1.5, 2.5, 3.5])
    b = Array([-1.0, 0.0, 9.0])
    c = Array([7.0])
    print(Array.concatenate([a, b, c]))
    print(Array.concatenate([a]), Array.concatenate([c, c, c, c]))
    print(Array.stack([a, b]))
    print(Array.stack([a, b, a * 2.0]).shape, Array.stack([c]).shape)
    print(a, b, ends(a, b))
    i = Array([1, 2])
    j = Array([30, 40, 50])
    print(Array.concatenate([i, j]), Array.concatenate([j[::-1], i[::2]]))
    print(Array.concatenate([i > 1, j > 35]))
    print(Array.stack([i, j[1:]]), Array.stack([i > 1, i < 2]))
    e: Array[f64, 1] = Array.zeros(0)
    print(Array.concatenate([e, e]), Array.concatenate([e, c, e]), Array.stack([e, e]).shape)
    z = a.astype(complex128)
    print(Array.concatenate([z[:1], z[2:]]))
    grid = Array.stack([a, b])
    print(Array.concatenate([grid[0, :], grid[:, 1]]), Array.stack([grid[:, 0], grid[:, 2]]))
    print(Array.concatenate([i.astype(f64), a]).sum())
";
    let (status, printed, errors) = run("array-joining-values", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[ 1.5  2.5  3.5 -1.   0.   9.   7. ]
[1.5 2.5 3.5] [7. 7. 7. 7.]
[[ 1.5  2.5  3.5]
 [-1.   0.   9. ]]
(3, 3) (1, 1)
[1.5 2.5 3.5] [-1.  0.  9.] [1.5 9. ]
[ 1  2 30 40 50] [50 40 30  1]
[False  True False  True  True]
[[ 1  2]
 [40 50]] [[False  True]
 [ True False]]
[] [7.] (2, 0)
[1.5+0.j 3.5+0.j]
[1.5 2.5 3.5 2.5 0. ] [[ 1.5 -1. ]
 [ 3.5  9. ]]
10.5
"
    );
}

/// `Array.stack` of arrays of different lengths panics at the call, naming the two lengths,
/// where `NumPy` raises `ValueError`.
#[test]
fn stacking_different_lengths_panics() {
    let program = "\
def main() -> None:
    a = Array([1.5, 2.5, 3.5])
    print(Array.stack([a, a[:2]]))
";
    let (status, printed, errors) = run("array-joining-lengths", program).unwrap();
    assert_eq!(status, Some(101));
    assert_eq!(printed, "");
    assert_eq!(
        errors,
        "panic: array lengths differ in dimension 0: 3 and 2"
    );
}

/// Matrices and arrays of rank 3, of floats, whole numbers and `bool`s, joined along every
/// axis, counted from the first or the last, with an axis given by name or by position,
/// columns taken as views, and an empty matrix: every line is what `NumPy` prints.
#[test]
fn arrays_of_any_rank_join_as_numpys() {
    let program = "\
def main() -> None:
    a = Array([[1.0, 2.0], [3.0, 4.0]])
    b = Array([[5.0, 6.0]])
    print(Array.concatenate([a, b]))
    print(Array.concatenate([a, b], axis=0).shape)
    c = Array([[7.0], [8.0]])
    print(Array.concatenate([a, c], axis=1))
    print(Array.concatenate([a, c, a], axis=-1).shape)
    print(Array.stack([a, a * 10.0]))
    print(Array.stack([a, a * 10.0], axis=1))
    print(Array.stack([a, a * 10.0], axis=2))
    print(Array.stack([a, a], axis=-1).shape)
    r = Array([1, 2, 3])
    print(Array.stack([r, r * 2], axis=1))
    print(Array.stack([r, r * 2], 1).shape)
    cube = Array([[[1, 2], [3, 4]], [[5, 6], [7, 8]]])
    print(Array.concatenate([cube, cube], axis=2))
    print(Array.stack([cube, cube], axis=3).shape)
    m = Array([[True, False], [False, True]])
    print(Array.concatenate([m, m], axis=1))
    print(Array.concatenate([a[:, 0:1], a[:, 1:2]], axis=1))
    e = Array.zeros((0, 2))
    print(Array.concatenate([e, a]).shape)
";
    let (status, printed, errors) = run("array-joining-axes", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[[1. 2.]
 [3. 4.]
 [5. 6.]]
(3, 2)
[[1. 2. 7.]
 [3. 4. 8.]]
(2, 5)
[[[ 1.  2.]
  [ 3.  4.]]

 [[10. 20.]
  [30. 40.]]]
[[[ 1.  2.]
  [10. 20.]]

 [[ 3.  4.]
  [30. 40.]]]
[[[ 1. 10.]
  [ 2. 20.]]

 [[ 3. 30.]
  [ 4. 40.]]]
(2, 2, 2)
[[1 2]
 [2 4]
 [3 6]]
(3, 2)
[[[1 2 1 2]
  [3 4 3 4]]

 [[5 6 5 6]
  [7 8 7 8]]]
(2, 2, 2, 2)
[[ True False  True False]
 [False  True False  True]]
[[1. 2.]
 [3. 4.]]
(2, 2)
"
    );
}

/// Matrices whose lengths differ along an axis that is not joined panic, naming the
/// dimension and the two lengths, where `NumPy` raises `ValueError`.
#[test]
fn joining_matrices_of_other_lengths_panics() {
    let program = "\
def main() -> None:
    a = Array([[1.0, 2.0], [3.0, 4.0]])
    c = Array([[7.0], [8.0]])
    print(Array.stack([a, a], axis=1).shape)
    print(Array.concatenate([a, c]))
";
    let (status, printed, errors) = run("array-joining-axis-lengths", program).unwrap();
    assert_eq!(status, Some(101));
    assert_eq!(printed, "(2, 2, 2)\n");
    assert_eq!(
        errors,
        "panic: array lengths differ in dimension 1: 2 and 1"
    );
}

/// Rank-1 arrays beside matrices are columns of `column_stack` and rows of `vstack` (roadmap
/// 1.14.75), wherever they stand in the list, among views and beside an empty matrix: every line
/// is what `NumPy` prints for the same lines.
#[test]
fn columns_and_matrices_join_as_numpys() {
    let program = "\
def main():
    x = Array([1.0, 2.0, 3.0])
    m = Array([[10.0, 11.0], [20.0, 21.0], [30.0, 31.0]])
    print(Array.column_stack([Array.ones(3), m]))
    print(Array.column_stack([m, x, m, x[::-1]]))
    print(Array.vstack([m, Array([7.0, 8.0])]))
    print(Array.vstack([Array([7, 8]), Array([[1, 2], [3, 4]]), Array([5, 6])]))
    print(Array.vstack((m[0, :], m[1:])), Array.vstack([m[:0], x[:2]]))
";
    let (status, printed, errors) = run("array-joining-columns", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[[ 1. 10. 11.]
 [ 1. 20. 21.]
 [ 1. 30. 31.]]
[[10. 11.  1. 10. 11.  3.]
 [20. 21.  2. 20. 21.  2.]
 [30. 31.  3. 30. 31.  1.]]
[[10. 11.]
 [20. 21.]
 [30. 31.]
 [ 7.  8.]]
[[7 8]
 [1 2]
 [3 4]
 [5 6]]
[[10. 11.]
 [20. 21.]
 [30. 31.]] [[1. 2.]]
"
    );
}

/// A column of another length than the matrix panics, where `NumPy` raises `ValueError`.
#[test]
fn a_column_of_another_length_panics() {
    let program = "\
def main():
    m = Array([[10.0, 11.0], [20.0, 21.0], [30.0, 31.0]])
    print(Array.column_stack([Array.ones(4), m]))
";
    let (status, printed, errors) = run("array-joining-column-length", program).unwrap();
    assert_eq!((status, printed.as_str()), (Some(101), ""));
    assert_eq!(
        errors,
        "panic: array lengths differ in dimension 0: 4 and 3"
    );
}

/// The example of the reference's "Joining arrays" prints what its comments say.
#[test]
fn the_reference_example_prints_what_it_says() {
    let program = "\
def main() -> None:
    morning = Array([1.5, 2.5, 3.5])
    evening = Array([-1.0, 0.0, 9.0])
    joined = Array.concatenate([morning, evening, morning[:1]])
    print(joined)
    day = Array.stack([morning, evening])
    print(day.shape)
    print(day[1, :])
    week = Array.concatenate([day, day * 2.0], axis=1)
    print(week.shape)
    pairs = Array.stack([morning, evening], axis=1)
    print(pairs[0, :])
";
    let (status, printed, errors) = run("array-joining-reference", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "[ 1.5  2.5  3.5 -1.   0.   9.   1.5]\n(2, 3)\n[-1.  0.  9.]\n(2, 6)\n[ 1.5 -1. ]\n"
    );
}

/// The arrays of a list filled in a loop, given by a call or by a comprehension, joined in every
/// way: the lines `NumPy` prints for the same lists. The list keeps its arrays, and no arrays at
/// all give `Array` an empty matrix (roadmap 1.14.79).
#[test]
fn the_arrays_of_a_list_join_as_numpys() {
    let program = "\
def parts(n: int) -> list[Array[f64, 1]]:
    out: list[Array[f64, 1]] = []
    for i in range(n):
        out.append(Array.arange(i + 1).astype(f64) + 10.0 * i)
    return out


def main() -> None:
    a = [Array([1.0, 2.0]), Array([3.0, 4.0]), Array([5.0, 6.0])]
    print(Array(a))
    print(Array.stack(a, axis=1))
    print(Array.vstack(a), Array.column_stack(a), Array.hstack(a))
    print(Array.concatenate(parts(4)), Array.concatenate(a))
    print(Array([Array([1, 2]) * i for i in range(3)]))
    m = [Array.ones((2, 2)) * f64(i) for i in range(3)]
    print(Array.concatenate(m, axis=1), Array.vstack(m).shape, Array.hstack(m).shape)
    print(Array.stack(m, axis=-1).shape, Array(m)[2, 1, 1])
    print(Array.concatenate([p > 11.0 for p in parts(3)]), a[0])
    print(Array.concatenate([Array.zeros((i, 0)) for i in range(4)]).shape)
    none: list[Array[f64, 1]] = []
    print(Array(none).shape)
";
    let (status, printed, errors) = run("array-joining-held", program).unwrap();
    assert_eq!((status, errors.as_str()), (Some(0), ""));
    assert_eq!(
        printed,
        "\
[[1. 2.]
 [3. 4.]
 [5. 6.]]
[[1. 3. 5.]
 [2. 4. 6.]]
[[1. 2.]
 [3. 4.]
 [5. 6.]] [[1. 3. 5.]
 [2. 4. 6.]] [1. 2. 3. 4. 5. 6.]
[ 0. 10. 11. 20. 21. 22. 30. 31. 32. 33.] [1. 2. 3. 4. 5. 6.]
[[0 0]
 [1 2]
 [2 4]]
[[0. 0. 1. 1. 2. 2.]
 [0. 0. 1. 1. 2. 2.]] (6, 2) (2, 6)
(2, 2, 3) 2.0
[False False False  True  True  True] [1. 2.]
(6, 0)
(0, 0)
"
    );
}

/// A generic function joins a list of arrays of its `T`, for each type it is called with.
#[test]
fn a_generic_function_joins_the_arrays_of_a_list() {
    let program = "\
def cube_of[T: Copy](frames: list[Array[T, 2]]) -> Array[T, 3]:
    return Array.stack(frames)


def ends[T: Copy](parts: list[Array[T, 1]]) -> Array[T, 1]:
    return Array.concatenate(parts)


def main() -> None:
    cube = cube_of([Array.ones((2, 3)) * f64(i) for i in range(4)])
    print(cube.shape, cube[3, 1, 2])
    print(ends([Array([1, 2]), Array([3])]), ends([Array([True]), Array([False])]))
";
    let (status, printed, errors) = run("array-joining-generic", program).unwrap();
    assert_eq!((status, errors.as_str()), (Some(0), ""));
    assert_eq!(printed, "(4, 2, 3) 3.0\n[1 2 3] [ True False]\n");
}

/// A list whose arrays don't fit together panics at the call with the two lengths, and joining
/// an empty list panics too, where `NumPy` raises `ValueError`.
#[test]
fn a_list_that_does_not_join_panics() {
    for (name, call, expected) in [
        (
            "stack",
            "Array([Array.zeros(i) for i in range(2, 4)])",
            "panic: array lengths differ in dimension 0: 2 and 3",
        ),
        (
            "axis",
            "Array.concatenate([Array.zeros((i, i)) for i in range(2, 4)])",
            "panic: array lengths differ in dimension 1: 2 and 3",
        ),
        (
            "empty",
            "Array.hstack([Array.zeros(i) for i in range(0)])",
            "panic: `Array.hstack([Array.zeros(i) for i in range(0)])` of an empty list",
        ),
    ] {
        let program = format!("def main() -> None:\n    print({call})\n");
        let (status, printed, errors) =
            run(&format!("array-joining-held-{name}"), &program).unwrap();
        assert_eq!((status, printed.as_str()), (Some(101), ""), "{name}");
        assert_eq!(errors, expected, "{name}");
    }
}

/// Matrices made of blocks, and arrays of at least one dimension, print what `NumPy` prints, and
/// the blocks are used again without a copy (roadmap 1.14.83).
#[test]
fn blocks_make_a_matrix_as_numpys() {
    let program = "\
def total(a: Array[f64, 1]) -> f64:
    return Array.atleast_1d(a).sum()


def main() -> None:
    a = Array.ones((2, 2))
    b = Array([[2.0], [3.0]])
    c = Array([[4.0, 5.0]])
    d = Array([[6.0]])
    print(Array.block([[a, b], [c, d]]))
    print(Array.block([a, b * 2.0]))
    x = Array([1.0, 2.0])
    print(Array.block([x, x[:1]]), Array.block([[x], [x * 2.0]]))
    print(Array.block([[x, d[0, :]], [a, b]]))
    print(Array.block([[a[:, :1], a, b]]).shape, Array.block([[a, b], [c, d]]).sum())
    print(Array.block([[a > 0.5, b > 2.0]]))
    print(a.shape, b[1, 0], x)
    print(Array.atleast_1d(2.5), Array.atleast_1d(3), Array.atleast_1d(x), Array.atleast_1d(a).shape, total(x))
    y = Array.atleast_1d(1.5 - x.sum())
    print(y, Array.atleast_1d(True))
";
    let (status, printed, errors) = run("array-joining-blocks", program).unwrap();
    assert_eq!((status, errors.as_str()), (Some(0), ""));
    assert_eq!(
        printed,
        "\
[[1. 1. 2.]
 [1. 1. 3.]
 [4. 5. 6.]]
[[1. 1. 4.]
 [1. 1. 6.]]
[1. 2. 1.] [[1. 2.]
 [2. 4.]]
[[1. 2. 6.]
 [1. 1. 2.]
 [1. 1. 3.]]
(2, 4) 24.0
[[ True  True False]
 [ True  True  True]]
(2, 2) 3.0 [1. 2.]
[2.5] [3] [1. 2.] (2, 2) 3.0
[-1.5] [ True]
"
    );
}

/// Blocks that don't fit panic with the two lengths: another height side by side, or another
/// width below.
#[test]
fn blocks_that_do_not_fit_panic() {
    for (name, rows, expected) in [
        (
            "height",
            "[[a, a], [a, b]]",
            "panic: array lengths differ in dimension 0: 2 and 3",
        ),
        (
            "width",
            "[[a, a], [a, b[:2, :]]]",
            "panic: array lengths differ in dimension 1: 4 and 3",
        ),
    ] {
        let program = format!(
            "def main() -> None:\n    a = Array.ones((2, 2))\n    b = Array.ones((3, 1))\n    \
             print(Array.block({rows}))\n"
        );
        let (status, printed, errors) =
            run(&format!("array-joining-blocks-{name}"), &program).unwrap();
        assert_eq!((status, printed.as_str()), (Some(101), ""), "{name}");
        assert_eq!(errors, expected, "{name}");
    }
}
