//! A conditional expression that is only lent lends the branch that runs in place (roadmap
//! 1.7.53), built and run. The ownership sweep runs its sites for every kind of value under
//! Valgrind; these programs pin what is printed.

use super::examples::prints;

/// Operators, a call, a field and an item of what a conditional lends, a generic function, a union
/// and an optional parameter, a branch whose temporary an error passes, and a key stored in a dict.
const VALUES: &str = r#"class Vec(Struct):
    parts: list[f64]
    name: str

    def __add__(self, other: Self) -> Self:
        return Vec([a + b for a, b in zip(self.parts, other.parts)], self.name + other.name)

    def __eq__(self, other: Self) -> bool:
        return self.name == other.name

    def __call__(self, k: f64) -> f64:
        return self.parts[0] * k


class Row(Struct):
    text: str | None
    data: Array[f64, 1]
    both: tuple[str, i64]


class Circle(Struct, Copy):
    size: i64


class Shape(Struct):
    corners: list[i64]


def blend[T: VectorSpace](a: T, b: T, first: bool) -> T:
    return (a if first else b) + (b if first else a) * 0.5


def corners(shape: Circle | Shape) -> i64:
    match shape:
        case Circle(size):
            return size
        case Shape(corners):
            return len(corners)


def fails(a: str) -> Raises[i64, ValueError]:
    raise ValueError(a + "?")


def run(first: bool):
    v, w = Vec([1.0, 2.0], "v"), Vec([3.0, 4.0], "w")
    print((v if first else w) + (w if first else v), (v if first else w) == v)
    print((v if first else w)(2.0), f"{v if first else w}")
    a, b = Array([1.0, 2.0]), Array([3.0, 4.0])
    print(blend(a, b, first), blend(1.0, 2.0, first))
    square = Shape([1, 2, 3, 4])
    print(corners(Circle(1) if first else square), square.corners)
    p = Row("p" + v.name, a.copy(), ("q" + v.name, 1))
    q = Row(None, b.copy(), ("r" + v.name, 2))
    print(p.text if first else q.text, (p if first else q).text is None)
    print((p if first else q).both[0], (p.both if first else q.both)[1], (p if first else q).both)
    try:
        print(fails((p if first else q).both[0]), v.name if first else w.name)
    except ValueError as error:
        print(error.message, v.name if first else w.name)
    table = {"v": 0}
    table[v.name if first else w.name] = 5
    print(table, (v.name if first else w.name) in table, v.name, w.name)


def main():
    run(True)
    run(False)
"#;

/// Each form gives the branch that runs, and the variables keep their values.
#[test]
fn a_lent_branch_is_read_in_place() {
    prints(
        "lent-conditional-values",
        VALUES,
        "\
Vec(parts=[4.0, 6.0], name='vw') True
2.0 Vec(parts=[1.0, 2.0], name='v')
[2.5 4. ] 2.0
1 [1, 2, 3, 4]
pv False
qv 1 ('qv', 1)
qv? v
{'v': 5} True v w
Vec(parts=[4.0, 6.0], name='wv') False
6.0 Vec(parts=[3.0, 4.0], name='w')
[3.5 5. ] 2.5
4 [1, 2, 3, 4]
None True
rv 2 ('rv', 2)
rv? w
{'v': 0, 'w': 5} True v w
",
    )
    .unwrap();
}

/// Whole-array statements that read an array through a conditional and write the same array, or
/// change it before the result is used.
const ARRAYS: &str = r"def main():
    ok = True
    b = Array([10.0, 20.0, 30.0])
    a = Array([1.0, 2.0, 3.0])
    a[1:3] = (a if ok else b)[0:2]
    print(a)
    a[0:2] = (a if ok else b)[0:2][::-1]
    print(a)
    a += (a if ok else b)[::-1]
    print(a)
    a = a + (a if ok else b)[::-1]
    print(a)
    a[:] = a / (a if ok else b)[0]
    print(a)
    later = (a if ok else b) * 2.0
    kept = (a if ok else b).copy()
    a[0] = 50.0
    print((later * 2.0).sum(), (kept + 1.0).sum())
    total = (a if ok else b[0:2]) + (b[1:2] if ok else a)
    print(total, -(a if ok else b), (a if ok else b).mean(), len(a if ok else b))
    a[(a if ok else b) > 2.0] = 0.0
    print(a)
";

/// A statement computes its value in full before the array it writes changes, also when the array
/// it reads is lent by a conditional, so its name says nothing: each line prints what the same
/// program with `a` in place of `a if ok else b` prints. Taken for another array, the lent one was
/// overwritten while it was read, and `a[1:3] = (a if ok else b)[0:2]` gave `[1. 1. 1.]`.
#[test]
fn a_lent_array_may_be_the_one_written() {
    let expected = "\
[1. 1. 2.]
[1. 1. 2.]
[3. 2. 3.]
[6. 4. 6.]
[1.         0.66666667 1.        ]
10.666666666666666 5.666666666666666
[70.         20.66666667 21.        ] [-50.          -0.66666667  -1.        ] 17.22222222222222 3
[0.         0.66666667 1.        ]
";
    prints("lent-conditional-arrays", ARRAYS, expected).unwrap();
    let named = ARRAYS
        .replace("(a if ok else b)", "(a)")
        .replace("(a if ok else b[0:2])", "a")
        .replace("(b[1:2] if ok else a)", "b[1:2]");
    assert!(!named.contains("if ok"), "{named}");
    prints("lent-conditional-arrays-named", &named, expected).unwrap();
}
