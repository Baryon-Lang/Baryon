//! `and`, `or` and chained comparisons assigned to a variable they read (roadmap 1.9.167,
//! issue #836): `found = hit or found` kept the first operand's value in the target before it
//! read the second, so it read the new value. Each program prints what CPython prints.

use super::examples::prints;

/// Every pair of truth values through `b = x or b` and `b = x and b`, on a variable, a field, a
/// list element and an `InOut` parameter, with a longer chain, a nested form, an `is None`
/// first operand and a comparison chain whose last link calls a function of the target.
const PROGRAM: &str = "\
class Flags(Struct):
    seen: bool


def above(b: bool) -> f64:
    if b:
        return 10.0
    return 0.0


def update(flag: InOut[bool], x: bool) -> None:
    flag = x or flag


def main():
    for x in [False, True]:
        for start in [False, True]:
            b = start
            b = x or b
            c = start
            c = x and c
            print(x, start, b, c)
    flags = Flags(True)
    flags.seen = False or flags.seen
    print(flags.seen)
    marks = [False, True]
    marks[1] = False and marks[1]
    print(marks)
    kept = True
    update(kept, False)
    print(kept)
    d = True
    d = False or False or d
    e = False
    e = True and (False or e)
    print(d, e)
    n: i64 | None = 3
    m = True
    m = n is None or m
    print(m)
    g = True
    g = 0.0 < 1.0 < above(g)
    print(g)
";

#[test]
fn a_chain_that_reads_its_target_gives_pythons_value() {
    let expected = "\
False False False False
False True True False
True False True False
True True True True
True
[False, False]
True
True False
True
True
";
    prints("boolean_targets", PROGRAM, expected).unwrap();
}

/// The library's one use of the form: `sproot`, behind `roots()`, keeps `rising = z0 and
/// rising`, so a spline whose data hold an exact zero on an inner knot listed that zero twice
/// (hunt finding P16). `SciPy` 1.18.1 lists three zeros, the knot's once.
const KNOT_ZERO: &str = "\
from interpolate import UnivariateSpline


def main():
    x = Array([-4.405957693356725, -1.7801393989183123, -1.4072860461883274, -1.2324022686866032, 0.842691706106331, 4.249290726258485, 4.4143232328823245])
    y = Array([2.0, -0.0, -1.0, -1.0, 0.0, -1.0, -1.0])
    roots = UnivariateSpline(x, y, k=3, s=0.0).roots()
    print(len(roots))
";

#[test]
fn a_zero_on_a_knot_is_one_root() {
    prints("boolean_targets_roots", KNOT_ZERO, "3\n").unwrap();
}
