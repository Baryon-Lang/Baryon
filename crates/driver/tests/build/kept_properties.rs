//! `@cached_property` (decision 0125), built and run in debug and release, under Valgrind
//! where there is one: a value computed at the first read and kept, dropped when the struct
//! changes, and read by several threads at once.

use super::borrowing_captures::runs_clean;

/// Prints when each property runs: once for any number of reads, again after a field, an element
/// or an embedded value changes, and anew in a copy. `print` leaves kept values out.
const ONCE: &str = r#"from functools import cached_property


class Inner(Struct):
    scale: f64
    names: list[str]

    @cached_property
    def shout(self) -> str:
        print("shout runs")
        return self.names[0] + "!"


class Box(Struct):
    data: Array[f64, 1]
    inner: Inner
    count: int

    @cached_property
    def doubled(self) -> Array[f64, 1]:
        print("doubled runs")
        return self.data * 2.0

    @cached_property
    def total(self) -> f64:
        print("total runs")
        return self.doubled.sum()


def show(box: Box) -> None:
    print(box.doubled[0], box.total, box.inner.shout)


def grow(xs: InOut[Array[f64, 1]]) -> None:
    xs[0] += 1.0


def main() -> None:
    box = Box(Array([1.0, 2.0, 3.0]), Inner(2.0, ["a"]), 4)
    show(box)
    show(box)
    box.data[1] = 20.0
    show(box)
    grow(box.data)
    print(box.total)
    box.inner.names.append("z")
    print(box.inner.shout)
    twin = box.copy()
    print(twin.total)
    print(box)
    kept = box.doubled.copy()
    print(kept, box.doubled)
    print(len(box.inner.shout))
    for x in box.doubled:
        print(x)
"#;

/// What [`ONCE`] prints.
const ONCE_PRINTS: &str = "\
doubled runs
total runs
shout runs
2.0 12.0 a!
2.0 12.0 a!
doubled runs
total runs
2.0 48.0 a!
total runs
doubled runs
50.0
shout runs
a!
total runs
doubled runs
50.0
Box(data=[ 2. 20.  3.], inner=Inner(scale=2.0, names=['a', 'z']), count=4)
doubled runs
[ 4. 40.  6.] [ 4. 40.  6.]
2
4.0
40.0
6.0
";

/// Kept values in an embedded generic struct, in a list of structs, in a struct with an
/// `__init__`, after a call that changes a field and raises, in a loop's condition, and read
/// first by every thread of a `prange` loop at once.
const SHARED: &str = r#"from functools import cached_property


class Table[T](Struct):
    rows: list[T]

    @cached_property
    def size(self) -> int:
        return len(self.rows)

    @cached_property
    def labels(self) -> list[str]:
        return [f"row {i}" for i in range(len(self.rows))]


class Outer(Struct):
    table: Embed[Table[str]]
    note: str | None
    side: Array[f64, 1]

    def __init__(self, n: int) -> None:
        self.table = Table([f"{i}" for i in range(n)])
        self.note = None
        self.side = Array.zeros(n)

    @cached_property
    def heavy(self) -> Array[f64, 1]:
        out = Array.zeros(1000)
        for i in range(1000):
            out[i] = f64(i) * 0.5
        return out

    def clean(self: InOut[Self]) -> None:
        self.side[0] = f64(len(self.labels))
        self.side[1] = self.heavy[2] + self.side[0]
        self.table.rows.append("more")
        self.note = "changed " + self.labels[0]


def fails(xs: InOut[Array[f64, 1]]) -> Raises[None, ValueError]:
    xs[0] = 99.0
    raise ValueError("no")


def many(o: Outer) -> Array[f64, 1]:
    out = Array.zeros(4000)
    for i in prange(4000):
        out[i] = o.heavy[i % 1000] + f64(o.size) + f64(len(o.labels[i % 3]))
    return out


def main() -> None:
    o = Outer(3)
    print(o.size, o.labels[1], o.labels)
    o.clean()
    print(o.size, o.labels, o.side, o.note)
    for turn in range(3):
        p = Outer(3)
        r = many(p)
        q = p.copy()
        assert r[5] == many(q)[5]
        p.side[0] = 1.0
        assert many(p)[7] == r[7]
    try:
        print(o.heavy[1])
        fails(o.side)
    except ValueError as e:
        print(e.message, o.heavy[1], o.side[0])
    boxes = [Outer(2), Outer(4)]
    print(boxes[0].size, boxes[1].labels[3])
    boxes[1].table.rows.append("x")
    print(boxes[1].size, [b.size for b in boxes])
    moved = boxes
    print(moved[1].labels)
    while moved[0].size > 1 and moved[0].heavy[0] == 0.0:
        moved[0].table.rows.pop()
    print(moved[0].labels if moved[0].size == 1 else ["none"])
"#;

/// What [`SHARED`] prints.
const SHARED_PRINTS: &str = "\
3 row 1 ['row 0', 'row 1', 'row 2']
4 ['row 0', 'row 1', 'row 2', 'row 3'] [3. 4. 0.] changed row 0
0.5
no 0.5 99.0
2 row 3
5 [2, 5]
['row 0', 'row 1', 'row 2', 'row 3', 'row 4']
['row 0']
";

/// A property runs once until its struct changes, and frees what it kept.
#[test]
fn a_kept_property_runs_once_until_its_struct_changes() {
    runs_clean("kept_properties", ONCE, ONCE_PRINTS).unwrap();
}

/// Threads that read first at the same time keep one value and free the others.
#[test]
fn a_kept_property_is_read_by_many_threads() {
    runs_clean("kept_properties_shared", SHARED, SHARED_PRINTS).unwrap();
}

/// A property that raises, written `@functools.cached_property`, and one that reads it. An error
/// is not kept, so the next read tries again.
const RAISES: &str = r#"import functools


class Reader(Struct):
    lines: list[str]

    @functools.cached_property
    def number(self) -> Raises[int, ValueError]:
        print("reading")
        return int(self.lines[0])

    @functools.cached_property
    def twice(self) -> Raises[list[int], ValueError]:
        n = self.number
        return [n, n]


def use(reader: Reader) -> Raises[int, ValueError]:
    return reader.number + reader.twice[1]


def main() -> None:
    reader = Reader(["x7"])
    for _ in range(2):
        try:
            print(reader.twice)
        except ValueError as e:
            print(e.message)
    reader.lines[0] = "7"
    try:
        print(reader.number, use(reader), reader.twice)
    except ValueError as e:
        print(e.message)
"#;

/// What [`RAISES`] prints.
const RAISES_PRINTS: &str = "\
reading
invalid literal for int() with base 10: 'x7'
reading
invalid literal for int() with base 10: 'x7'
reading
7 14 [7, 7]
";

/// An error a property raises is not kept: a read after it computes again.
#[test]
fn a_kept_property_that_raises_is_tried_again() {
    runs_clean("kept_properties_raises", RAISES, RAISES_PRINTS).unwrap();
}

/// However a part of a struct changes, by itself or through a call, a loop, a view, a method, a
/// list, a dict or a tuple that holds the struct, the kept value is dropped.
#[test]
fn every_change_of_a_struct_drops_what_it_keeps() {
    let program = include_str!("../fixtures/kept_properties/changes.byn");
    runs_clean("kept_properties_changes", program, "done 2068.25\n").unwrap();
}
