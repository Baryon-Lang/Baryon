//! `==` and `!=` on values that may be `None` (card 103, roadmap 1.9.151): equal when both are
//! present with equal values, or both are `None`, as in Python. Before, the checker let them
//! through and the build failed with invalid LLVM IR or a "not yet" message.
use super::examples::prints;

/// Every kind of optional the issue listed, against a plain value, the `None` literal and
/// another optional, present and missing, with `==`, `!=` and a chain.
const PROGRAM: &str = "\
def maybe_int(n: i64) -> i64 | None:
    if n < 0:
        return None
    return n


def maybe_float(n: i64) -> f64 | None:
    if n < 0:
        return None
    return f64(n) / 2.0


def maybe_byte(n: i64) -> u8 | None:
    if n < 0:
        return None
    return u8(n)


def maybe_complex(n: i64) -> complex128 | None:
    if n < 0:
        return None
    return complex128(f64(n), 1.0)


def maybe_flag(n: i64) -> bool | None:
    if n < 0:
        return None
    return n > 0


def maybe_text(n: i64) -> str | None:
    if n < 0:
        return None
    return f\"t{n}\"


def main():
    for k in [-1, 0, 2]:
        i = maybe_int(k)
        print(k, i == 0, i != 0, 0 == i, i == None, None != i, i == maybe_int(k))
        print(k, maybe_float(k) == 1.0, maybe_float(k) == 0, maybe_byte(k) == u8(2))
        print(k, maybe_complex(k) == complex128(2.0, 1.0), maybe_flag(k) == True)
        text = maybe_text(k)
        print(k, text == \"t2\", text != \"t0\", text == maybe_text(k), text == maybe_text(0))
        print(k, maybe_int(k) == maybe_int(-1), 2 == i == maybe_int(2))
";

/// [`PROGRAM`] prints Python's answers.
#[test]
fn equality_on_optionals_is_pythons() {
    prints(
        "optional-equality",
        PROGRAM,
        "\
-1 False True False True False True
-1 False False False
-1 False False
-1 False True True False
-1 True False
0 True False True False True True
0 False True False
0 False False
0 False False True True
0 False False
2 False True False False True True
2 True False True
2 True True
2 True True True False
2 False True
",
    )
    .unwrap();
}

/// `x in c` and `x not in c` with `x` that may be `None` (card 111, roadmap 1.9.152): a missing
/// `x` is in no list, dict or array, as in Python, and a present one is looked for as its
/// value; the `None` literal is in none of them either.
const CONTAINS: &str = "\
def maybe_int(n: i64) -> i64 | None:
    if n < 0:
        return None
    return n


def maybe_text(n: i64) -> str | None:
    if n < 0:
        return None
    return f\"k{n}\"


def main():
    numbers = [0, 2, 4]
    table = {\"k2\": 1.5}
    values = Array([1, 2, 3])
    for n in [-1, 2, 3]:
        i = maybe_int(n)
        t = maybe_text(n)
        print(n, i in numbers, i not in numbers, i in values, t in table, t not in table)
        print(maybe_int(n) in [3], maybe_text(n) in [\"k2\", \"k3\"])
    print(None in numbers, None not in table)
";

#[test]
fn a_value_that_may_be_none_is_looked_for_as_python_does() {
    prints(
        "optional-containment",
        CONTAINS,
        "\
-1 False True False False True
False False
2 True False True True False
False True
3 False True True False True
True True
False True
",
    )
    .unwrap();
}

/// `None in` a tuple whose items may be `None`, which always answered `False`, and in containers
/// that hold none, whose calls ran for a tuple and for nothing else (issue #2260).
const NONE_IN_A_TUPLE: &str = "\
def maybe_float(n: i64) -> f64 | None:
    return None if n > 1 else f64(n)


def maybe_text(n: i64) -> str | None:
    return None if n > 1 else f\"t{n}\"


class Cat(Struct):
    lives: i64


class Dog(Struct):
    name: str


def maybe_pet(n: i64) -> Cat | Dog | None:
    if n == 0:
        return None
    return Cat(9) if n == 1 else Dog(f\"d{n}\")


def loud(n: i64) -> i64:
    print(\"loud\", n)
    return n


def make() -> list[i64]:
    print(\"make\")
    return [1]


def main():
    for a, b in [(1, 1), (1, 2), (2, 1), (2, 2)]:
        t = (maybe_float(a), 1.0, maybe_text(b))
        print(None in t, None not in t, None in (a, b), None not in (a, b))
        if None in (maybe_float(a), maybe_text(b)):
            print(\"missing\")
    for n in range(3):
        print(None in (maybe_pet(n), 1), None not in (maybe_pet(n), 1))
    print(None in (loud(1), loud(2)), None not in make())
";

#[test]
fn none_is_found_in_a_tuple_that_holds_one() {
    prints(
        "none-in-a-tuple",
        NONE_IN_A_TUPLE,
        "\
False True False True
True False False True
missing
True False False True
missing
True False False True
missing
True False
False True
False True
loud 1
loud 2
make
False True
",
    )
    .unwrap();
}

/// `in` a list of literals written in place: they take the type of the value looked for, as the
/// one in `x == 0.1` does, where an `f32` was never equal to the `f64`s they became (issue #2261).
/// Whole numbers beside a float are taken as that float, and a list in a variable keeps its own.
/// Whole numbers alone are compared by value: as an `f32`, 16777217 is 16777216 (issue #2301).
const LITERALS_BESIDE_A_NARROW_FLOAT: &str = "\
def maybe_narrow(n: i64) -> f32 | None:
    return None if n > 1 else f32(0.1)


def main():
    x = f32(0.1)
    print(x == 0.1, x in [0.1, 0.2], x not in [0.5, 0.1], x in [0.2], -x in [0.1, -0.1])
    print(maybe_narrow(1) in [0.1], maybe_narrow(2) in [0.1], maybe_narrow(2) not in [0.1])
    c = complex64(0.1)
    print(c in [0.1, 2.0], c in [0.5], f32(2.0) in [1, 2], 2.5 in [1.0, 2.5], 3 in [1.0, 3.0])
    allowed = [0.1, 0.2]
    print(x in allowed, u8(200) in [200, 300], u8(44) in [300])
    whole = f32(16777216.0)
    print(whole in [16777217, 1], whole not in [-1, 16777217], whole in [1, 16777216])
    print(complex64(16777216.0) in [16777217], -whole in [-16777217], -whole in [-16777216])
    pair = (whole, whole)
    print(pair in [(16777217, 1), (1, 1)], pair in [(16777216, 16777216)], whole in (16777217, 1))
";

#[test]
fn a_narrow_float_is_found_in_a_list_of_literals() {
    prints(
        "literals-beside-a-narrow-float",
        LITERALS_BESIDE_A_NARROW_FLOAT,
        "\
True True False False True
True False True
True False True True True
False True False
False True True
False False True
False True False
",
    )
    .unwrap();
}
