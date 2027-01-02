//! The code that the notes for `NumPy`'s and pandas's names show (`numpy_names` and
//! `pandas_names` in the checker, roadmap 1.7.99), built and run, so that no error tells its
//! reader to write something that does not compile.

use super::examples::prints;

/// What the notes for arrays show, one after another.
#[test]
fn the_notes_for_arrays_show_code_that_runs() {
    let program = "\
from math import asin, acos, atan, atan2, degrees, isnan, nan, radians, sqrt
from integrate import trapezoid
from stats import median, quantile, corrcoef


def largest(row: Array[f64, 1]) -> f64:
    return row.max()


def main():
    a = Array([0.5, 0.25, 1.0])
    b = Array([0.5, 0.5, 1.0])
    print(Array.zeros(a.shape), Array.ones(a.shape), Array.fill((2, 3), 7.5))
    n = 3
    m = Array.zeros((n, n))
    for i in range(n):
        m[i, i] = 1.0
    print(m, Array([m[i, i] for i in range(n)]), m.reshape(m.size), m[::-1, :], m[:, ::-1], m[:, :2], m[:2, :], m[0, :])
    print(a.max() - a.min(), a[None, :], a[:, None], a.dot(b), m @ m, a ** 2, abs(a), a ** b, a % b)
    print(asin(a), acos(a), atan(a), atan2(a, b), (a > 1.0) & (a < 2.0), (a < 1.0) | (a > 2.0), ~(a > 0.3))
    print((a != 0).sum(), (a == b).all(), abs(a - b).max() < 1e-8, Array.concatenate([a, b]), a[a != 0.5])
    print(trapezoid(a, b), [x for x in a], a[[0, 2]], Array([sqrt(x) for x in a]), a[:2], a[-2:])
    print(median(a), quantile(a, 0.5), a.argmax(), a.argmin(), Array.diff(a), corrcoef(a, b))
    print(Array.concatenate([Array([nan]), a[:-1]]), (a >= 1.0) & (a <= 2.0), isnan(a), ~isnan(a), a.astype(f32))
    print(a[Array([0, 2])], a[a > 0.3], m[:2, :].T, -a, radians(a), degrees(b))
    z = a * 2j
    print(Array.repeat(a, 2), Array.searchsorted(b, 0.5), Array.trace(m), Array.diag(m), z.conj())
    x = Array.linspace(0.0, 1.0, 3)
    c = Array([1.0, 0.0, -4.0])
    rows, columns = Array.meshgrid(x, x, indexing=\"ij\")
    print(rows[2, 0], columns[2, 0], Array.polyval(c, x), Array.polyder(c))
    print(Array([largest(m[i, :]) for i in range(m.shape[0])]), Array.allclose(a, b))
    print(Array.vstack([Array.hstack([a, b]), Array.hstack([b, a])]), a[0:0 + 3])
";
    let expected = "\
[0. 0. 0.] [1. 1. 1.] [[7.5 7.5 7.5]
 [7.5 7.5 7.5]]
[[1. 0. 0.]
 [0. 1. 0.]
 [0. 0. 1.]] [1. 1. 1.] [1. 0. 0. 0. 1. 0. 0. 0. 1.] [[0. 0. 1.]
 [0. 1. 0.]
 [1. 0. 0.]] [[0. 0. 1.]
 [0. 1. 0.]
 [1. 0. 0.]] [[1. 0.]
 [0. 1.]
 [0. 0.]] [[1. 0. 0.]
 [0. 1. 0.]] [1. 0. 0.]
0.75 [[0.5  0.25 1.  ]] [[0.5 ]
 [0.25]
 [1.  ]] 1.375 [[1. 0. 0.]
 [0. 1. 0.]
 [0. 0. 1.]] [0.25   0.0625 1.    ] [0.5  0.25 1.  ] [0.70710678 0.5        1.        ] [0.   0.25 0.  ]
[0.52359878 0.25268026 1.57079633] [1.04719755 1.31811607 0.        ] [0.46364761 0.24497866 0.78539816] [0.78539816 0.46364761 0.78539816] [False False False] [ True  True False] [False  True False]
3 False False [0.5  0.25 1.   0.5  0.5  1.  ] [0.25 1.  ]
0.3125 [0.5, 0.25, 1.0] [0.5 1. ] [0.70710678 0.5        1.        ] [0.5  0.25] [0.25 1.  ]
0.5 0.5 2 1 [-0.25  0.75] [[1.         0.94491118]
 [0.94491118 1.        ]]
[ nan 0.5  0.25] [False False  True] [False False False] [ True  True  True] [0.5  0.25 1.  ]
[0.5 1. ] [0.5 1. ] [[1. 0.]
 [0. 1.]
 [0. 0.]] [-0.5  -0.25 -1.  ] [0.00872665 0.00436332 0.01745329] [28.64788976 28.64788976 57.29577951]
[0.5  0.5  0.25 0.25 1.   1.  ] 0 3.0 [1. 1. 1.] [0.-1.j  0.-0.5j 0.-2.j ]
1.0 0.0 [-4.   -3.75 -3.  ] [2. 0.]
[1. 1. 1.] False
[[0.5  0.25 1.   0.5  0.5  1.  ]
 [0.5  0.5  1.   0.5  0.25 1.  ]] [0.5  0.25 1.  ]
";
    prints("borrowed-names-arrays", program, expected).unwrap();
}

/// What the notes for frames show.
#[test]
fn the_notes_for_frames_show_code_that_runs() {
    let program = "\
from math import isnan, nan, sqrt
from stats import corrcoef


def main():
    print(\"rows and columns\")
    df = DataFrame({\"a\": Array([1.0, 2.0, 3.0]), \"b\": Array([\"x\", \"y\", \"x\"]), \"c\": Array([1.0, 5.0, 2.0])})
    print(df[df[\"a\"] > 1.0], df[[\"a\", \"b\"]], df[\"a\"][0], df[1:3], df.columns, df.shape)
    print(Array.stack([df[\"a\"], df[\"c\"]], axis=1), len(df) == 0, len(df) * len(df.columns))
    print(df.sort_values(\"a\", ascending=False).head(3), isnan(df[\"a\"]))
    print(df.groupby([\"a\", \"b\"])[[\"c\"]].mean())
    print(df.copy().assign(b=sqrt(df[\"a\"])), df.copy().assign(a=df[\"a\"].astype(f64)))
    print(Array.concatenate([Array([nan]), df[\"a\"][:-1]]), corrcoef(df[\"a\"], df[\"c\"]))
    other = DataFrame({\"b\": Array([\"x\"]), \"d\": Array([1])})
    print(df.merge(other, on=\"b\"), concat([df, df]), df.value_counts(\"b\"))
    print(Array([name.upper() for name in df[\"b\"]]))
    print(df.copy().assign(a=df[\"a\"] * 2.0))
";
    let expected = "\
rows and columns
     a  b    c
0  2.0  y  5.0
1  3.0  x  2.0      a  b
0  1.0  x
1  2.0  y
2  3.0  x 1.0      a  b    c
0  2.0  y  5.0
1  3.0  x  2.0 ['a', 'b', 'c'] (3, 3)
[[1. 1.]
 [2. 5.]
 [3. 2.]] False 9
     a  b    c
0  3.0  x  2.0
1  2.0  y  5.0
2  1.0  x  1.0 [False False False]
     a  b    c
0  1.0  x  1.0
1  2.0  y  5.0
2  3.0  x  2.0
     a         b    c
0  1.0  1.000000  1.0
1  2.0  1.414214  5.0
2  3.0  1.732051  2.0      a  b    c
0  1.0  x  1.0
1  2.0  y  5.0
2  3.0  x  2.0
[nan  1.  2.] [[1.         0.24019223]
 [0.24019223 1.        ]]
     a  b    c  d
0  1.0  x  1.0  1
1  3.0  x  2.0  1      a  b    c
0  1.0  x  1.0
1  2.0  y  5.0
2  3.0  x  2.0
3  1.0  x  1.0
4  2.0  y  5.0
5  3.0  x  2.0    b  count
0  x      2
1  y      1
['X' 'Y' 'X']
     a  b    c
0  2.0  x  1.0
1  4.0  y  5.0
2  6.0  x  2.0
";
    prints("borrowed-names-frames", program, expected).unwrap();
}

/// What the notes for pandas's functions, for a column's methods and for a grouping's show.
#[test]
fn the_notes_for_columns_and_groups_show_code_that_runs() {
    let program = r#"
from stats import cov


class Sale(Struct):
    shop: str
    price: f64


def main() -> Raises[None, ValueError]:
    days = Array(["2024-01-05", "2024-02-01", "2024-01-09"])
    df = DataFrame({"b": Array(["x", "y", "x"]), "d": days.copy(), "a": Array([1.0, 2.0, 4.0])})
    a = df["a"].copy()
    b = Array([3.0, 1.0, 2.0])
    print(Array.where(a > b, a, b), Array.where(a < b, a, b), a.clip(min=2.0), a.clip(max=1.0))
    print(Array.where(a > 1.0, a, 0.0), Array.where(a > 1.0, 0.0, a), cov(a, b), a.corr(b))
    codes = {"x": 1, "y": 2}
    full = {"x": "ex", "y": "why"}
    names = df["b"].copy()
    print(Array([codes[name] for name in names]), Array([full[name].copy() for name in names]))
    print(Array([float(text) for text in ["1.5", "2"]]), Array([day[:7] for day in days]))
    print(df.count(), df.take([2, 0]), df.copy().assign(is_x=df["b"] == "x"))
    for key, rows in df.groupby("b"):
        print(key, rows["a"].quantile(0.9))
    print(df[df.groupby("b")["a"].transform("count") > 1])
    print(df.groupby("b").agg(low=("a", "min"), high=("a", "max")))
    print(df.groupby(["b", "d"]).size(), Array([[1, 2], [3, 5]]).astype(f64).mean(axis=1))
    print(df.copy().assign(c=df["a"] * 2.0)[["c", "a", "b"]])
    sales: DataFrame[Sale] = DataFrame({"shop": names.copy(), "price": a.copy()})
    for row in sales.itertuples():
        print(row.shop, row.price)
"#;
    let expected = r"[3. 2. 4.] [1. 1. 2.] [2. 2. 4.] [1. 1. 1.]
[0. 2. 4.] [1. 0. 0.] [[ 2.33333333 -0.5       ]
 [-0.5         1.        ]] -0.3273268353539886
[1 2 1] ['ex' 'why' 'ex']
[1.5 2. ] ['2024-01' '2024-02' '2024-01']
   b  d  a
0  3  3  3    b           d    a
0  x  2024-01-09  4.0
1  x  2024-01-05  1.0    b           d    a   is_x
0  x  2024-01-05  1.0   True
1  y  2024-02-01  2.0  False
2  x  2024-01-09  4.0   True
x 3.7
y 2.0
   b           d    a
0  x  2024-01-05  1.0
1  x  2024-01-09  4.0
   b  low  high
0  x  1.0   4.0
1  y  2.0   2.0
   b           d  size
0  x  2024-01-05     1
1  x  2024-01-09     1
2  y  2024-02-01     1 [1.5 4. ]
     c    a  b
0  2.0  1.0  x
1  4.0  2.0  y
2  8.0  4.0  x
x 1.0
y 2.0
x 4.0
";
    prints("borrowed-names-columns", program, expected).unwrap();
}
