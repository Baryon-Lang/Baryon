//! A `Callable` parameter with a default, a named module-level function (the decision 0026
//! amendment of 2026-12-20, card 200, roadmap 1.7.36), built and run: leaving the argument out
//! passes that function, as if the call had written it, and a call that names another function,
//! by position or by keyword, passes that one. Before, lowering refused the call that left the
//! argument out.

use super::examples::prints;

/// A centroid with a default function, as Photutils' `centroid_sources` has `centroid_com`,
/// called with the default, by position and by keyword.
const DEFAULT_FUNCTIONS: &str = "\
def com(data: Array[f64, 1], mask: Array[bool, 1] | None) -> f64:
    return data.sum()


def first(data: Array[f64, 1], mask: Array[bool, 1] | None) -> f64:
    return data[0]


Centroid = Callable[[Array[f64, 1], Array[bool, 1] | None], f64]


def centroid(data: Array[f64, 1], func: Centroid = com) -> f64:
    return func(data, None)


def main():
    a = Array([1.0, 2.0, 3.0])
    print(centroid(a), centroid(a, first), centroid(a, func=first))
";

#[test]
fn a_callable_parameter_passes_its_default_function() {
    prints("callable_defaults", DEFAULT_FUNCTIONS, "6.0 1.0 1.0\n").unwrap();
}

/// Functions whose parameters past a `Callable`'s all have defaults, passed where that
/// `Callable` is expected, through a default and as arguments (card 201): a call through the
/// `Callable` passes the defaults it leaves out, an optional, a number and a text the call owns
/// and drops.
const SHORTER_CALLABLES: &str = "\
def com(data: Array[f64, 1], mask: Array[bool, 1] | None = None, scale: f64 = 2.0) -> f64:
    if mask is not None:
        return 0.0
    return data.sum() * scale


def first(data: Array[f64, 1], label: str = \"ab\".copy()) -> f64:
    return data[0] + f64(len(label))


def centroid(data: Array[f64, 1], func: Callable[[Array[f64, 1]], f64] = com) -> f64:
    return func(data)


def main():
    a = Array([1.0, 2.0, 3.0])
    print(centroid(a), centroid(a, first), centroid(a, func=com))
";

#[test]
fn a_function_with_defaulted_extras_fits_a_shorter_callable() {
    prints("shorter_callables", SHORTER_CALLABLES, "12.0 3.0 12.0\n").unwrap();
}

/// Functions whose left-out parameters are themselves `Callable`, one, two or beside a text the
/// call owns, passed as a shorter `Callable`, called through a local and called directly
/// (roadmap 1.9.1209, issue #1728).
const CALLABLE_EXTRAS: &str = "\
def helper(x: int) -> int:
    return x * 10


def plus(x: int) -> int:
    return x + 1


def forward(x: int, g: Callable[[int], int]) -> int:
    return g(x)


def target(x: int, cb: Callable[[int], int] = helper) -> int:
    return forward(x, cb)


def both(x: int, a: Callable[[int], int] = helper, b: Callable[[int], int] = plus) -> int:
    return b(a(x))


def mixed(x: int, label: Owned[str] = \"n\", cb: Callable[[int], int] = plus) -> int:
    return cb(x) + len(label)


def apply(f: Callable[[int], int], x: int) -> int:
    return f(x)


def main() -> None:
    print(apply(target, 5))
    print(apply(both, 5))
    print(apply(mixed, 5))
    local = both
    print(local(2))
    print(local(2, plus))
    print(target(4, plus))
";

/// A left-out `Callable` parameter passes its default function to a call through a shorter
/// `Callable`, as a direct call does; the backend refused the call before.
#[test]
fn a_shorter_callable_passes_a_default_function() {
    let printed = "50\n51\n7\n21\n4\n5\n";
    prints("callable_extras", CALLABLE_EXTRAS, printed).unwrap();
}

/// `Callable` parameters whose defaults themselves have a defaulted `Callable` parameter, two and
/// three deep, and with the chain cut short by a function of the caller's (roadmap 1.9.1307,
/// issue #1847).
const CHAINED: &str = "\
def leaf(x: f64) -> f64:
    return x * 3.0


def mid(x: f64, g: Callable[[f64], f64] = leaf) -> f64:
    return g(x) + 1.0


def outer(x: f64, h: Callable[[f64], f64] = mid) -> f64:
    return h(x) + 2.0


def outermost(x: f64, k: Callable[[f64], f64] = outer) -> f64:
    return k(x) + 5.0


def main() -> None:
    print(outer(4.0))
    print(outermost(4.0))
    print(outer(4.0, h=leaf))
    f: Callable[[f64], f64] = outer
    print(f(4.0))
";

/// A default function brings its own default functions along; the backend refused the innermost
/// call before.
#[test]
fn a_default_function_passes_its_own_default_function() {
    let printed = "15.0\n20.0\n14.0\n15.0\n";
    prints("callable_chain", CHAINED, printed).unwrap();
}

/// A local that holds a function with defaults, with and without an annotation, called with
/// every count of arguments the function takes (roadmap 1.9.1212, issue #1731).
const HELD: &str = "\
def target(x: int, y: int = 10, z: str = \"a\") -> int:
    return x + y + len(z)


def lister(x: int, more: list[int] = [1, 2]) -> int:
    return x + len(more)


def main() -> None:
    f = target
    print(f(5))
    print(f(5, 1))
    print(f(5, 1, \"abc\"))
    g: Callable[[int], int] = target
    print(g(7))
    h = lister
    print(h(1))
    print(h(1, [4]))
";

/// A call through a local that holds a function may leave out the function's defaults, as a
/// call of the function does; the checker asked for `argument 2` before.
#[test]
fn a_held_function_keeps_its_defaults() {
    prints("held_defaults", HELD, "16\n7\n9\n18\n3\n2\n").unwrap();
}

/// A trait method that takes two `Callable`s, called on a union of a plain and a generic
/// struct, in a generic function and in one that names the union (roadmap 1.9.1210, issue
/// #1729).
const UNION_RECEIVER: &str = "\
def inc(x: int) -> int:
    return x + 1


def double(x: int) -> int:
    return x * 2


class Runner(Protocol):
    def run(self, x: int, f: Callable[[int], int], g: Callable[[int], int]) -> int:
        ...


class A(Struct, Runner):
    k: int

    def run(self, x: int, f: Callable[[int], int], g: Callable[[int], int]) -> int:
        return g(f(x + self.k))


class B[T: Number](Struct, Runner):
    k: T
    n: int

    def run(self, x: int, f: Callable[[int], int], g: Callable[[int], int]) -> int:
        return f(g(x)) + self.n


def go[R: Runner](u: R, x: int) -> int:
    return u.run(x, inc, double)


def direct(u: A | B[f64] | B[i64], x: int, f: Callable[[int], int]) -> int:
    return u.run(x, f, double)


def main() -> None:
    items: list[A | B[f64] | B[i64]] = [A(3), B(2.5, 2), B(7, 7)]
    for item in items:
        print(go(item, 5), direct(item, 5, inc))
";

/// A method called on a union gets the functions passed to its `Callable` parameters in every
/// member's method; the backend refused the methods before.
#[test]
fn a_union_receiver_passes_functions_to_each_member() {
    prints("union_callables", UNION_RECEIVER, "18 18\n13 13\n18 18\n").unwrap();
}

/// Functions that can raise, passed where a shorter `Callable` that raises the same is expected
/// (roadmap 1.7.49): an error of the function, or of a default computed for the call, reaches
/// the caller, and what was computed before it is dropped.
const RAISING: &str = "\
def risky(n: int) -> Raises[str, ValueError]:
    print(\"risky\", n)
    if n > 2:
        raise ValueError(f\"no {n}\")
    return f\"t{n}\"


def one(x: f64, label: str = risky(1), other: str = risky(3)) -> Raises[f64, ValueError]:
    return x + f64(len(label))


def two(x: f64, label: str = risky(1), other: str = risky(2)) -> Raises[f64, ValueError]:
    if x < 0.0:
        raise ValueError(f\"negative {label}\")
    return x + f64(len(label) + len(other))


def owned(x: f64, label: Owned[str] = \"a\".copy(), scale: f64 = 2.0) -> Raises[f64, ValueError]:
    if x < 0.0:
        raise ValueError(label)
    return x * scale


def apply(f: Callable[[f64], Raises[f64, ValueError]], x: f64) -> Raises[f64, ValueError]:
    kept = f\"kept{x}\"
    y = f(x)
    print(kept)
    return y


def caught(f: Callable[[f64], Raises[f64, ValueError]], x: f64) -> f64:
    held = f\"held{x}\"
    try:
        return f(x)
    except ValueError as e:
        print(\"caught\", e.message, held)
    return -1.0


def main() -> Raises[None, ValueError]:
    for x in [1.0, -1.0]:
        print(caught(one, x))
        print(caught(two, x))
        print(caught(owned, x))
    print(apply(two, 1.0))
    g = owned
    print(g(3.0), g(3.0, \"b\"))
";

#[test]
fn a_function_that_raises_fits_a_shorter_callable() {
    prints(
        "raising-callable-defaults",
        RAISING,
        "\
risky 1
risky 3
caught no 3 held1.0
-1.0
risky 1
risky 2
5.0
2.0
risky 1
risky 3
caught no 3 held-1.0
-1.0
risky 1
risky 2
caught negative t1 held-1.0
-1.0
caught a held-1.0
-1.0
risky 1
risky 2
kept1.0
5.0
6.0 6.0
",
    )
    .unwrap();
}
