//! Joining and repeating lists and text (roadmap 1.7.51): `xs + ys`, `xs * n`, `"-" * 10`, the
//! same in place, and `xs.extend(ys)`. Every expected text is what Python prints for the same
//! program, with the floats Baryon gives a number written in a list of floats.

use super::examples::prints;

/// Both operators and their in-place forms on numbers, text, lists and structs, from variables,
/// fields, elements and calls, in the order Python computes them, with an error on the way.
const JOINED: &str = "\
class P(Struct):
    name: str
    v: list[f64]


class Box(Struct):
    xs: list[i64]


def made(n: i64) -> list[i64]:
    print(\"made\", n)
    return [n, n + 1]


def n3() -> i64:
    print(\"n3\")
    return 3


def risky(n: i64) -> Raises[list[str], ValueError]:
    if n > 1:
        raise ValueError(\"no\")
    return [\"r\"]


def main():
    xs = [1, 2]
    ys = [3]
    print(xs + ys, xs, ys, xs + [9] + ys + made(4))
    xs += ys
    xs += xs
    xs += [len(xs), len(xs)]
    xs += []
    print(xs, xs * 2, 0 * xs, -1 * xs)
    xs.extend([7])
    xs.extend(ys)
    xs *= 2
    print(xs, len(xs))
    f = [1.5]
    f += [1, 2]
    print(f + [3], [0.0] * 4, [True, False] * 2)
    s = [\"a\", \"b\"]
    t = s + [\"c\"] + s
    t += s
    t += t
    t.extend(s + [\"z\"])
    print(s, s * 3)
    print(t)
    s *= n3()
    print(s)
    print(\"-\" * 10, 3 * \"ab\", \"x\" * 0 + \"|\", \"é\" * 5, \"ab\" * -2)
    w = \"ab\"
    w *= 3
    w += \"c\" * 2
    print(w)
    b = Box([1])
    b.xs += [2]
    b.xs *= 2
    b.xs.extend(made(8))
    print(b.xs)
    nested = [[1], [2]]
    nested += [[3], [4]]
    nested.extend([[5]])
    nested[0] += [10, 11]
    print(nested, len(nested))
    ps = [P(\"a\", [1.0])]
    ps += [P(\"b\", [2.0]), P(\"c\", [])]
    ps.extend([P(f\"d{i}\", [f64(i)]) for i in range(3)])
    print([p.name.copy() for p in ps])
    print(([[1]] + [[2], [3]] + [[4]]))
    for k in range(3):
        try:
            u = [\"q\"] + risky(k)
            u += risky(k + 1)
            print(u)
        except ValueError as e:
            print(\"caught\", e.message)
    small: i32 = 2
    print([1] * small, made(1) * 2, 2 * made(5))
    big = [0] * 1_000_000
    print(len(big), len(\"xyz\" * 1_000_000))
    print([1, 2] + [3] == [1, 2, 3], 3 in xs + ys, sum([1] * 5))
";

#[test]
fn lists_and_texts_join_and_repeat_as_in_python() {
    prints(
        "joining",
        JOINED,
        "\
made 4
[1, 2, 3] [1, 2] [3] [1, 2, 9, 3, 4, 5]
[1, 2, 3, 1, 2, 3, 6, 6] [1, 2, 3, 1, 2, 3, 6, 6, 1, 2, 3, 1, 2, 3, 6, 6] [] []
[1, 2, 3, 1, 2, 3, 6, 6, 7, 3, 1, 2, 3, 1, 2, 3, 6, 6, 7, 3] 20
[1.5, 1.0, 2.0, 3.0] [0.0, 0.0, 0.0, 0.0] [True, False, True, False]
['a', 'b'] ['a', 'b', 'a', 'b', 'a', 'b']
['a', 'b', 'c', 'a', 'b', 'a', 'b', 'a', 'b', 'c', 'a', 'b', 'a', 'b', 'a', 'b', 'z']
n3
['a', 'b', 'a', 'b', 'a', 'b']
---------- ababab | ééééé 
abababcc
made 8
[1, 2, 1, 2, 8, 9]
[[1, 10, 11], [2], [3], [4], [5]] 5
['a', 'b', 'c', 'd0', 'd1', 'd2']
[[1], [2], [3], [4]]
['q', 'r', 'r']
caught no
caught no
made 1
made 5
[1, 1] [1, 2, 1, 2] [5, 6, 5, 6]
1000000 3000000
True True 5
",
    )
    .unwrap();
}

/// The same in generic functions, through `InOut` and `Owned` parameters and a dict's entry, on
/// optionals, and with the type of an annotation.
const HELD: &str = "\
def twice[T: Copy](xs: list[T]) -> list[T]:
    return xs + xs


def rep[T: Copy](x: T, n: i64) -> list[T]:
    ys = [x] * n
    ys += [x]
    return ys


def add(xs: InOut[list[str]], ys: list[str]):
    xs += ys
    xs.extend(ys)


def add2(xs: Owned[list[str]]) -> list[str]:
    return [\"0\"] + xs


def main():
    print(twice([1.5]), rep(True, 2))
    xs = [\"a\"]
    add(xs, [\"b\"])
    xs.extend(xs)
    print(xs, add2(xs.copy()))
    xs = xs + xs
    xs = [\"k\"] + xs
    ys = [i * 2 for i in range(3)] + [j for j in range(2)] if len(xs) > 1 else [1]
    print(xs, ys, (xs + [\"w\"])[0], len(xs + xs), (xs * 2)[1:3])
    d = {\"a\": [1]}
    d[\"a\"] += [2]
    d[\"a\"].extend([3])
    print(d)
    v: list[f64 | None] = [None, 1.0]
    print(v + [2.0], v * 2, v + [None])
    e: list[f64] = [] + [1.0]
    u: list[f64] = [1] * 3
    for q in xs + [\"n\"]:
        print(q, end=\" \")
    print(e, u)
";

#[test]
fn lists_join_through_parameters_and_annotations() {
    prints(
        "joining-held",
        HELD,
        "\
[1.5, 1.5] [True, True, True]
['a', 'b', 'b', 'a', 'b', 'b'] ['0', 'a', 'b', 'b', 'a', 'b', 'b']
['k', 'a', 'b', 'b', 'a', 'b', 'b', 'a', 'b', 'b', 'a', 'b', 'b'] [0, 2, 4, 0, 1] k 26 ['a', 'b']
{'a': [1, 2, 3]}
[None, 1.0, 2.0] [None, 1.0, None, 1.0] [None, 1.0, None]
k a b b a b b a b b a b b n [1.0] [1.0, 1.0, 1.0]
",
    )
    .unwrap();
}
