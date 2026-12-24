//! Rank-1 arrays unpacked into names, `x, y = centroid`, and `reshape` to a shape held in a
//! tuple, `noise.reshape(data.shape)` (roadmap 1.7.100), with the panics of a wrong length.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The elements of an array, a new one, a parameter, a row, a column or a slice, go into the
/// names, and the array stays usable; so do those of the arrays of a list that a loop or a
/// comprehension takes. Python prints the same lines.
#[test]
fn an_array_unpacks_and_stays() {
    let program = r"
def centre(data: Array[f64, 2]) -> Array[f64, 1]:
    return Array([data.sum(), 2.0])


def add[T: Number](pair: Array[T, 1]) -> T:
    a, b = pair
    return a + b


def turn(pair: InOut[Array[int, 1]]):
    pair[1], pair[0] = pair


def main():
    data = Array([[0.0, 1.0, 2.0], [3.0, 4.0, 5.0]])
    x, y = centre(data)
    print(x, y, add(Array([1, 2])), add(Array([1.5, 2.5])))
    p, q, r = data[1, :]
    print(p, q, r)
    a, b = data[:, 2]
    print(a, b)
    c, d, e = data[0, ::-1]
    print(c, d, e)
    f, g = data[0, :2] * 10.0
    print(f, g)
    pair = Array([5, 7])
    turn(pair)
    m, n = pair
    print(m, n, pair)
    no, yes = Array([1, 2]) > 1
    print(no, yes)
    for u, v in [Array([1, 2]), Array([3, 4])]:
        print(u + v)
    print([u * v for u, v in [Array([1, 2]), Array([3, 4])]])
    (s, t), w = Array([1.0, 2.0]), 3.0
    print(s, t, w)
";
    let expected = "15.0 2.0 3 4.0\n3.0 4.0 5.0\n2.0 5.0\n2.0 1.0 0.0\n0.0 10.0\n7 5 [7 5]\n\
                    False True\n3\n7\n[2, 12]\n1.0 2.0 3.0\n";
    prints("unpacked-arrays", program, expected).unwrap();
}

/// `reshape` takes a tuple that another array, a variable or a call gives, with as many
/// dimensions as it has items, and stays a view that writes the array. Python prints the same
/// lines.
#[test]
fn reshape_takes_a_shape_held_in_a_tuple() {
    let program = r"
def rows_of_two(rows: int) -> tuple[int, int]:
    return rows, 2


def main():
    data = Array([[0.0, 1.0, 2.0], [3.0, 4.0, 5.0]])
    flat = Array.arange(6)
    print(flat.reshape(data.shape)[1, 2])
    shape = (3, 2)
    print((flat * 2).reshape(shape)[2, 1])
    print(flat.reshape(rows_of_two(3)).sum(axis=0))
    flat.reshape(shape)[0, :] = 9
    print(flat)
    print(data.reshape(flat.shape))
";
    let expected = "5\n10\n[6 9]\n[9 9 2 3 4 5]\n[0. 1. 2. 3. 4. 5.]\n";
    prints("reshaped-tuple", program, expected).unwrap();
}

/// An array of another length panics as a list does, and a shape held in a tuple that does not
/// fit panics as one written out does, in a release build too.
#[test]
fn a_wrong_length_or_shape_panics() {
    for (name, body, report) in [
        (
            "array-unpacked-too-many",
            "a, b = Array([1.0, 2.0, 3.0])\n    print(a, b)",
            "panic: too many values to unpack (expected 2, got 3)\n  --> main.byn:2:5\n",
        ),
        (
            "array-unpacked-too-few",
            "for x, y in [Array([1.0])]:\n        print(x, y)",
            "panic: not enough values to unpack (expected 2, got 1)\n  --> main.byn:2:9\n",
        ),
        (
            "reshaped-tuple-too-large",
            "shape = (4, 2)\n    print(Array.arange(6).reshape(shape))",
            "panic: cannot reshape an array of size 6 into a shape of 8 elements\n  \
             --> main.byn:3:11\n",
        ),
    ] {
        let program = format!("def main():\n    {body}\n");
        let directory = package(name, &[("main.byn", &program)]).unwrap();
        let (output, program) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&program).output().unwrap();
        assert_eq!(ran.status.code(), Some(101));
        assert_eq!(panic_report(&ran), report);
    }
}
