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
