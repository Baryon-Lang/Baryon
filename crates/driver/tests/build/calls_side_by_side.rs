//! Two calls that change the same variable in one statement, built and run: they run one after
//! the other, left to right, each on the whole variable, as Python's do, through `+`, f-strings,
//! short-circuit `and` and `or`, a `while` condition and a list display; and when an inner call
//! binds the variable to a new value, the outer call sees the new one (decision 0075, point 4).

use super::{baryon_build, package};
use std::io;
use std::process::Command;

/// Methods that each change their struct, called twice or three times in one statement; the
/// log of calls shows the order and that `and` and `or` stop where Python's do. Then a receiver
/// whose argument rebinds it, an array whose argument replaces it with a longer one, and a
/// moved argument next to a call that rebinds it.
#[test]
fn calls_side_by_side_run_left_to_right() -> io::Result<()> {
    let program = r#"
from random import Philox


class Feed(Struct):
    items: list[i64]
    log: list[str]

    def take(self: InOut[Self]) -> i64:
        for i in range(2000):
            self.items.append(i)
        value = self.items[0]
        self.items = [value + 1]
        self.log.append(f"take {value}")
        return value

    def more(self: InOut[Self]) -> bool:
        self.items = [self.items[0] + 1]
        self.log.append("more")
        return self.items[0] < 5

    def label(self: InOut[Self]) -> str:
        self.items = [self.items[0] + 1]
        return f"L{self.items[0]}"


def push(xs: InOut[list[i64]]) -> i64:
    for i in range(2000):
        xs.append(i)
    xs = [7]
    return 5


def grow(a: InOut[Array[f64, 1]]) -> f64:
    a = Array.zeros(1000)
    return 2.0


def keep(xs: Owned[list[i64]], n: i64) -> i64:
    return len(xs) + n


def main() -> None:
    g = Philox(1)
    h = Philox(1)
    first = h.uniform()
    print(g.uniform() + g.uniform() == first + h.uniform())
    f = Feed([0], [])
    print(f.take() + f.take() * 10)
    print(f"{f.take()} {f.take()} {f.label()}")
    print(f.more() and f.more())
    print(f.more() or f.more())
    while f.more() and f.more():
        print("loop")
    print(f.log)
    print([f.label(), f.label()])
    xs = [1, 2, 3]
    xs.append(push(xs))
    print(xs)
    a = Array([1.0, 2.0])
    a.fill(grow(a))
    print(a.shape, a[999])
    ys = [1, 2, 3]
    print(keep(ys, push(ys)))
"#;
    let directory = package("calls_side_by_side", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable).output()?;
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "True\n10\n2 3 L5\nFalse\nFalse\n\
         ['take 0', 'take 1', 'take 2', 'take 3', 'more', 'more', 'more', 'more']\n\
         ['L10', 'L11']\n[7, 5]\n(1000,) 2.0\n6\n"
    );
    Ok(())
}
