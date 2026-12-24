//! `try` with `finally` (roadmap 1.7.96): the block runs on every way out of its `try`, in
//! Python's order, and each value is freed once. The expected output is what Python 3 prints
//! for the same program. The compile errors are in `tests/finally_checks.rs`.

use super::examples::prints;

/// Every way out of one `try`, of a `try` in a loop and of nested ones, and errors that a clause,
/// an outer `try` or `main` catches.
const WAYS_OUT: &str = r#"
class Oops(Exception):
    text: str


class Other(Exception):
    pass


def risky(n: i64) -> Raises[str, Oops]:
    if n > 1:
        raise Oops("bad " + f"{n}")
    return "ok " + f"{n}"


def falls(n: i64):
    try:
        print(risky(n))
    except Oops as e:
        print("caught", e.text)
    finally:
        print("done", n)
    print("after", n)


def returns(n: i64) -> str:
    try:
        words = ["a", "b"]
        if n == 0:
            return "zero " + words[0]
        return risky(n)
    except Oops as e:
        return "handler " + e.text
    finally:
        print("returns finally", n)


def passes(n: i64) -> Raises[str, Oops]:
    try:
        name = "x" + f"{n}"
        return name + risky(n)
    finally:
        print("passes finally", n)


def loops():
    for i in range(5):
        try:
            names = [f"{i}", "n"]
            if i == 1:
                continue
            if i == 3:
                break
            print(names[0])
        finally:
            print("pass", i)
    print("end")


def nested(n: i64) -> Raises[i64, Oops | Other]:
    for i in range(4):
        try:
            try:
                if i == n:
                    return i
                if n == 9:
                    raise Other()
                print(risky(i))
            finally:
                print("inner", i)
                if n == 8:
                    raise Other()
        except Oops as e:
            print("outer caught", e.text)
        finally:
            print("outer", i)
    return -1


def main():
    falls(1)
    falls(2)
    print(returns(0))
    print(returns(1))
    print(returns(2))
    for n in range(3):
        try:
            print(passes(n))
        except Oops as e:
            print("main", e.text)
    loops()
    for n in [2, 9, 8]:
        try:
            print(nested(n))
        except (Oops, Other):
            print("error")
"#;

#[test]
fn the_block_runs_on_every_way_out() {
    prints(
        "finally-ways-out",
        WAYS_OUT,
        "\
ok 1
done 1
after 1
caught bad 2
done 2
after 2
returns finally 0
zero a
returns finally 1
ok 1
returns finally 2
handler bad 2
passes finally 0
x0ok 0
passes finally 1
x1ok 1
passes finally 2
main bad 2
0
pass 0
pass 1
2
pass 2
pass 3
end
ok 0
inner 0
outer 0
ok 1
inner 1
outer 1
inner 2
outer 2
2
inner 0
outer 0
error
ok 0
inner 0
outer 0
error
",
    )
    .unwrap();
}

/// `finally` around the forms that carry something of their own out: `__init__`, a file closed in
/// the block, a returned tuple and `None`, a `while True:`, a `prange` pass and a `match`.
const FORMS: &str = r#"
class Oops(Exception):
    pass


class Table(Struct):
    names: list[str]
    count: i64

    def __init__(self, n: i64) -> Raises[None, Oops]:
        self.names = [f"{n}"]
        try:
            if n > 3:
                raise Oops()
            self.count = n
            if n == 2:
                return
        finally:
            print("init", self.names[0])


def read(path: str) -> Raises[str, OSError | ValueError]:
    f = open(path)
    try:
        return f.read()
    finally:
        f.close()


def narrow(x: str | None) -> str:
    try:
        if x is None:
            return "none"
        print("in", x)
    finally:
        if x is not None:
            print("fin", x)
    return "end"


def tuples(n: i64) -> tuple[str, list[i64]]:
    while True:
        try:
            return ("t", [n, n])
        finally:
            print("tuple")


def optional(n: i64) -> str | None:
    try:
        if n > 0:
            return None
        return "some"
    finally:
        print("optional")


def forever(n: i64) -> i64:
    k = n
    while True:
        try:
            k += 1
            if k < 5:
                continue
            break
        finally:
            print("k", k)
    else:
        print("never")
    return k


def always() -> Raises[i64, Oops]:
    try:
        return 1
    finally:
        raise Oops()


def every_pass(n: i64):
    a = Array.zeros(n)
    for i in prange(n):
        try:
            a[i] = i * 1.0
            if i % 2 == 0:
                continue
            a[i] += 1.0
        finally:
            a[i] += 100.0
    print(a[0], a[1], a[2])


def pick(n: i64) -> str:
    try:
        match n:
            case 1:
                return "one"
            case _:
                pass
    finally:
        print("pick")
    return "many"


def main():
    for n in [1, 2, 5]:
        try:
            t = Table(n)
            print(t.count, t.names[0])
        except Oops:
            print("no table")
    try:
        print(read("/dev/null"))
        print(read("/nowhere"))
    except OSError:
        print("os")
    except ValueError:
        print("value")
    print(narrow("a"), narrow(None))
    pair = tuples(3)
    print(pair[0], len(pair[1]))
    print(optional(1) is None, optional(0) is None)
    print(forever(1))
    try:
        print(always())
    except Oops:
        print("always")
    every_pass(8)
    print(pick(1), pick(2))
"#;

#[test]
fn the_block_runs_in_every_kind_of_function() {
    prints(
        "finally-forms",
        FORMS,
        "\
init 1
1 1
init 2
2 2
init 5
no table

os
in a
fin a
end none
tuple
t 2
optional
optional
True False
k 2
k 3
k 4
k 5
5
always
100.0 102.0 102.0
pick
pick
one many
",
    )
    .unwrap();
}

/// A bare `return` beside one with a value, whichever comes first: both leave by the one way
/// that carries a value. The value was lost, or a value never written was returned.
const BARE_RETURN: &str = r#"
def bare(n: int) -> str | None:
    try:
        if n == 1:
            return
        if n == 0:
            return "value" + f"{n}"
    finally:
        print("f", n)
    return


def value(n: int) -> str | None:
    try:
        if n == 0:
            return "value" + f"{n}"
        if n == 1:
            return
    finally:
        print("f", n)
    return


class Box(Struct):
    n: int

    def __init__(self, n: int):
        self.n = n
        try:
            if n == 1:
                return
        finally:
            print("init", n)
        self.n = n + 1


def nothing(n: int):
    try:
        if n == 1:
            return
        if n == 2:
            return None
    finally:
        print("n", n)


def main():
    for n in range(3):
        print(bare(n), value(n), Box(n).n)
        nothing(n)
"#;

#[test]
fn a_bare_return_beside_a_value_carries_none() {
    prints(
        "finally-bare-return",
        BARE_RETURN,
        "\
f 0
f 0
init 0
value0 value0 1
n 0
f 1
f 1
init 1
None None 1
n 1
f 2
f 2
init 2
None None 3
n 2
",
    )
    .unwrap();
}

/// A `__getitem__` that hands out an element from inside a `try`: the block runs between
/// `return` and the element's use, and the caller still reaches the element it chose.
#[test]
fn a_handed_out_element_waits_for_the_block() {
    let program = r#"
class Shelf(Struct):
    names: list[str]

    def __getitem__(self, i: int) -> Raises[Borrow[str], IndexError]:
        try:
            if i > 1:
                raise IndexError("no such name")
            return self.names[1 - i]
        finally:
            print("looked for", i)


def main() -> Raises[None, IndexError]:
    shelf = Shelf(["a" * 3, "b" * 3])
    print(shelf[0])
    print(shelf[1].upper())
    try:
        print(shelf[2])
    except IndexError as error:
        print(error.message)
"#;
    prints(
        "finally-handed-out",
        program,
        "looked for 0\nbbb\nlooked for 1\nAAA\nlooked for 2\nno such name\n",
    )
    .unwrap();
}
