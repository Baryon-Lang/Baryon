//! `for ... else` and `while ... else` (roadmap 1.7.64): the `else` runs when the loop ends
//! without `break`, over every kind of iterable.

use super::examples::prints;

/// Every kind of loop with an `else`, and what the `else` and each `break` assign.
const LOOPS: &str = r#"class Countdown(Struct):
    left: i64

    def __next__(self: InOut[Self]) -> Raises[i64, StopIteration]:
        if self.left == 0:
            raise StopIteration()
        self.left -= 1
        return self.left

def find(words: list[str], wanted: str) -> str:
    for word in words:
        if word == wanted:
            return "found " + word
    else:
        return "no " + wanted

def make() -> list[str]:
    return ["x".upper(), "yy", "z"]

def ranges(limit: i64) -> None:
    for n in range(2, limit):
        for d in range(2, n):
            if n % d == 0:
                print(n, "=", d, "*", n // d)
                break
        else:
            print(n, "is prime")

def kinds(stop: str) -> None:
    for w in make():
        if w == stop:
            break
    else:
        print("list ran out")
    counts = {"a": 1, "z": 2}
    for k in counts:
        if k == stop:
            break
    else:
        print("dict ran out")
    for k, n in counts.items():
        if k == stop:
            break
    else:
        print("items ran out")
    for i, w in enumerate(make()):
        if w == stop:
            break
    else:
        print("enumerate ran out")
    for a, b in zip(make(), make()):
        if a == stop:
            break
    else:
        print("zip ran out")
    for c in "abz":
        if c == stop:
            break
    else:
        print("text ran out")
    for n in Countdown(3):
        if n == 1 and stop == "z":
            break
    else:
        print("iterator ran out")
    for row in [[1, 2], [3]]:
        if len(row) == 1 and stop == "z":
            break
    else:
        print("rows ran out")

def whiles(limit: i64) -> str:
    n = 0
    while n < 5:
        n += 1
        if n == limit:
            result = f"broke at {n}"
            break
    else:
        result = "ran out"
    return result

def nested() -> None:
    for i in range(3):
        for j in range(3):
            if j == i + 1:
                break
        else:
            print("outer ends at", i)
            break
        print("on", i)
    else:
        print("never")

def owned(words: list[str], wanted: str) -> str:
    kept = "k".upper()
    for word in words:
        if word == wanted:
            out = kept
            break
    else:
        out = kept + "!"
    return out

def cont() -> None:
    for i in range(3):
        if i == 1:
            continue
        print(i)
    else:
        print("done")

def optional(words: list[str]) -> str:
    hit: str | None = None
    for word in words:
        if len(word) == 2:
            hit = word.copy()
            break
    else:
        hit = "none"
    return hit

def main() -> None:
    print(find(["a", "b"], "b"), find(["a"], "c"), find([], "q"))
    ranges(10)
    kinds("z")
    kinds("no")
    print(whiles(3), whiles(9))
    nested()
    print(owned(["a", "b"], "b"), owned(["a"], "b"))
    cont()
    print(optional(["a", "bb"]), optional([]))
    for i in range(0):
        print("no")
    else:
        print("empty")
    while False:
        print("no")
    else:
        print("while false")
"#;

/// What Python prints for [`LOOPS`], with the iterator as a plain class.
#[test]
fn the_else_of_a_loop_runs_as_in_python() {
    prints(
        "loop-else",
        LOOPS,
        "\
found b no c no q
2 is prime
3 is prime
4 = 2 * 2
5 is prime
6 = 2 * 3
7 is prime
8 = 2 * 4
9 = 3 * 3
list ran out
dict ran out
items ran out
enumerate ran out
zip ran out
text ran out
iterator ran out
rows ran out
broke at 3 ran out
on 0
on 1
outer ends at 2
K K!
0
2
done
bb none
empty
while false
",
    )
    .unwrap();
}

/// An `else` or a `break` that leaves the function, a `while True:` whose `else` never runs, and
/// a `continue` in an `else`, which goes on with the loop around it.
const EXITS: &str = r#"def g(n: i64) -> i64:
    for i in range(n):
        if i == 3:
            return i
    else:
        return -1

def h(n: i64) -> i64:
    while n > 0:
        n -= 1
    else:
        return n

def first(xs: list[str]) -> None:
    v: str | None = None
    for i in range(len(xs)):
        if xs[i] != "":
            v = xs[i].copy()
            break
    else:
        return
    print(v + "!")

def forever(n: i64) -> i64:
    while True:
        n += 1
        if n > 5:
            return n
    else:
        print(2)

def counted(n: i64) -> i64:
    while True:
        n += 1
        if n > 5:
            m = n
            break
    else:
        print(2)
    return m

def late(words: list[str]) -> str | None:
    found: str | None = None
    for w in words:
        if w == "b":
            found = w.copy()
            break
    else:
        found = "default"
    for i in range(3):
        while i < 5:
            i += 1
            if i == 4:
                break
        else:
            continue
        print("broke", i)
    return found

def main() -> None:
    print(g(2), g(9), h(3))
    first(["", "a"])
    first([""])
    print(forever(1), counted(1), late(["a", "b"]), late([]))
"#;

/// A function whose loop returns from its body or its `else` needs no `return` after it.
#[test]
fn an_else_may_leave_the_function_or_go_on_with_the_outer_loop() {
    prints(
        "loop-else-exits",
        EXITS,
        "\
-1 3 0
a!
broke 4
broke 4
broke 4
broke 4
broke 4
broke 4
6 6 b default
",
    )
    .unwrap();
}
