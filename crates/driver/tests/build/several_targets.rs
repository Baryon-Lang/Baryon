//! Assignment to several targets, `rows = columns = 100` (roadmap 1.7.98): the value is computed
//! once and goes to each target from left to right, as in Python.

use super::examples::prints;

/// Names new and old, fields inside and outside `__init__`, elements, keys, quantities, tuples,
/// functions and `None`; a call made once; a literal that takes the type of the targets; a call
/// that raises; and names of each iteration of a `prange` loop.
#[test]
fn the_value_goes_to_each_target_in_order() {
    let program = r#"
from astrobaryon import units as u


class Box(Struct):
    x: f64
    y: f64
    n: int

    def __init__(self):
        self.x = self.y = 0
        self.n = 3

    def reset(self: InOut[Self]) -> None:
        self.x = self.y = 1.5


def next_value(calls: InOut[list[int]]) -> int:
    calls.append(len(calls))
    return len(calls)


def risky(k: int) -> Raises[int, ValueError]:
    if k == 0:
        raise ValueError("zero")
    return k


def main():
    ny = nx = 4
    print(ny, nx, Array.zeros((ny, nx)).shape)
    calls: list[int] = []
    a = b = c = next_value(calls)
    print(a, b, c, len(calls))
    xs = [5, 6, 7, 8]
    i = xs[i] = 2
    print(i, xs)
    xs[0] = i = i + 1
    print(i, xs)
    box = Box()
    box.reset()
    print(box)
    box.x = box.y = a / 2
    p = 1.0
    q = 2.0
    p = q = 0
    print(box, p, q)
    grid = Array.zeros((2, 3))
    grid[0, 0] = grid[1, 2] = p = 7.0
    print(grid, p)
    table: dict[str, int] = {}
    table["a"] = table["b"] = n = 3
    print(table, n)
    d1 = d2 = 3.0 * u.km
    print(d1, d2)
    pair = same = (1, 2.5)
    print(pair, same)
    yes = no = True
    print(yes, no)
    m: int | None = None
    k = m = 5
    print(k, m)
    try:
        r = s = risky(0)
        print(r, s)
    except ValueError as error:
        print(error)
    total = 0
    for j in range(3):
        lo = hi = j * 2
        total += lo + hi
    print(total)
    out = Array.zeros(8)
    for j in prange(8):
        left = right = float(j)
        out[j] = left + right
    print(out)
    f = g = next_value
    print(f(calls), g(calls))
    e1 = e2 = None
    print(e1, e2)
"#;
    let printed = "\
4 4 (4, 4)
1 1 1 1
2 [5, 6, 2, 8]
3 [3, 6, 2, 8]
Box(x=1.5, y=1.5, n=3)
Box(x=0.5, y=0.5, n=3) 0.0 0.0
[[7. 0. 0.]
 [0. 0. 7.]] 7.0
{'a': 3, 'b': 3} 3
3.0 km 3.0 km
(1, 2.5) (1, 2.5)
True True
5 5
ValueError(message='zero')
12
[ 0.  2.  4.  6.  8. 10. 12. 14.]
2 3
None None
";
    prints("several-targets", program.trim_start(), printed).unwrap();
}

/// Targets with a store of their own: an indexed class, a slice, chosen elements, a `Fixed` and a
/// column; a value that is a call with an `InOut` argument or has a type of the program's own;
/// loops, and a reduction beside them.
#[test]
fn every_kind_of_place_is_a_target() {
    let program = r#"
class Bag(Struct):
    items: list[int]

    def __getitem__(self, i: int) -> int:
        return self.items[i]

    def __setitem__(self: InOut[Self], i: int, value: int) -> None:
        self.items[i] = value


def twice(xs: list[float], k: InOut[int]) -> float:
    k += 1
    return xs[0] * 2.0


def last(xs: list[int]) -> int:
    n = m = len(xs)
    return xs[n - 1] + m


def main():
    bag = Bag([1, 2, 3])
    bag[0] = bag[2] = v = 9
    print(bag, v)
    a = Array.zeros(6)
    a[1:3] = a[5:6] = 4.0
    print(a)
    a[a > 3.0] = z = 1.0
    print(a, z)
    k = 0
    a[0] = a[1] = w = twice([1.5], k)
    print(a, w, k)
    print(last([4, 5]))
    c = Fixed[f64, (2,)].zeros()
    c[0] = c[1] = 2.0
    p = q = c
    p[0] = 5.0
    print(p, q)
    s = t = 0
    for i in range(3):
        s = t = s + i
    print(s, t)
    while True:
        done = go = s > 0
        if done and go:
            break
    h = g = 1
    print(h, g)
    df = DataFrame({"n": Array([1, 2]), "m": Array([1, 2])})
    df.n[0] = df.m[1] = 7
    print(df)
    small: f32 = 0.0
    tiny: f32 = 0.0
    small = tiny = 0.1
    print(small, tiny)
    best = 0.0
    for i in prange(4):
        best = max(best, float(i))
    print(best)
"#;
    let printed = "\
Bag(items=[9, 2, 9]) 9
[0. 4. 4. 0. 0. 4.]
[0. 1. 1. 0. 0. 1.] 1.0
[3. 3. 1. 0. 0. 1.] 3.0 1
7
[5. 2.] [2. 2.]
3 3
1 1
   n  m
0  7  1
1  2  7
0.1 0.1
3.0
";
    prints("several-places", program.trim_start(), printed).unwrap();
}
