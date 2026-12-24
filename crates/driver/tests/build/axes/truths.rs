//! `any` and `all` along an axis (roadmap 1.14.37), built and run: they print what `NumPy` 2.5
//! prints for the same program, on an `Array` of rank 1, 2 and 3, a transposed one, one without
//! elements and a `Fixed` array, along one axis or several, with `keepdims` and without.

use super::run;

/// A program that calls `any` and `all` with every kind of axis.
const PROGRAM: &str = "\
from math import isfinite, nan


Mask = Fixed[bool, (2, 3)]


def usable(image: Array[bool, 3]) -> Array[bool, 2]:
    return image.all(axis=0)


def main() -> None:
    m = Array([[True, False, True], [True, True, True]])
    print(m.any(axis=0), m.all(axis=0), m.any(axis=1), m.all(1), m.all(axis=-1))
    print(m.any(axis=(0, 1)), m.all(axis=(1, 0)), m[1, :].all(axis=0))
    print(m.all(axis=1, keepdims=True), m.any(keepdims=True), m.all(axis=1, keepdims=False))
    print(m.T.all(axis=0), m[:, ::-1].all(axis=0), m[:, :0].all(axis=1), m[:, :0].any(axis=1))
    print(m[:0, :].all(axis=0), m[:, :0].any(axis=0).shape)
    c = Array.arange(24).reshape(2, 3, 4).copy()
    print((c % 5 == 0).any(axis=0))
    print((c > 3).all(axis=2), usable(c > 3))
    print((c % 7 == 0).any(axis=(0, 2)), (c != 11).all(axis=(1, 2), keepdims=True).shape)
    f = Mask((True, False, True), (True, True, True))
    print(f.all(axis=0), f.any(axis=1))
    stack = Array([[1.0, nan], [2.0, 3.0]])
    print(isfinite(stack).all(axis=1), stack[isfinite(stack).all(axis=1)])
";

/// The output of `NumPy` 2.5.5 for the same calls, which gives a line without elements `False`
/// for `any` and `True` for `all`.
#[test]
fn any_and_all_along_an_axis_match_numpy() {
    let (code, stdout, report) = run("axes-truths", PROGRAM).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        stdout,
        "\
[ True  True  True] [ True False  True] [ True  True] [False  True] [False  True]
True False True
[[False]
 [ True]] [[ True]] [False  True]
[False  True] [ True False  True] [ True  True] [False False]
[ True  True  True] (0,)
[[ True False False  True]
 [False  True False False]
 [ True False  True False]]
[[False  True  True]
 [ True  True  True]] [[False False False False]
 [ True  True  True  True]
 [ True  True  True  True]]
[ True  True  True] (2, 1, 1)
[ True False  True] [ True  True]
[False  True] [[2. 3.]]
"
    );
}
