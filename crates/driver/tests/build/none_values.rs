//! `None` as a value of its own, in a list, a struct, a tuple or a dict (issue #2286, roadmap
//! 1.9.1434), and values that may be `None` read out of a dict (issue #2287, roadmap 1.9.1433).
//! The check passed these programs, and the build then stopped inside the backend.

use super::none_checks::run;

/// Every way a list that holds only `None` is built, read, changed, copied and printed, and a
/// field, an item and a dict value of the type `None`, written so or by a type argument.
const NONE_VALUES: &str = "\
class Mark(Struct):
    x: None
    n: i64


class Box[T](Struct):
    x: T
    n: i64


def nothing() -> None:
    pass


def pair[T](x: Owned[T]) -> tuple[T, i64]:
    return (x, 3)


def keep[T](x: Owned[T]) -> T | None:
    return x


def entries[T](x: Owned[T]) -> i64:
    d = {\"a\": x}
    print(d)
    return len(d)


def main():
    a: list[None] = [None, None]
    a.append(None)
    b = a.copy()
    for x in b:
        print(x is None, x)
    print(a, a[0], a[1:], len(a))
    last = b.pop()
    print(last, len(b))
    c = [nothing() for i in range(3)]
    c[1] = None
    print(c, [None, None])
    mark = Mark(None, 3)
    print(mark, mark.x, [Mark(None, 4)])
    box = Box(None, 5)
    print(box, box.x is None)
    print(pair(None), keep(a[0]) is None, entries(None))
    print(a[3])
";

/// What [`NONE_VALUES`] prints before its last line reads past the end of the list.
const NONE_VALUES_PRINTED: &str = "\
True None
True None
True None
[None, None, None] None [None, None] 3
None 2
[None, None, None] [None, None]
Mark(x=None, n=3) None [Mark(x=None, n=4)]
Box(x=None, n=5) True
{'a': None}
(None, 3) True 1
";

/// A `None` is stored like any value, though it takes no bytes, and an index past the end of a
/// list of them still panics.
#[test]
fn none_is_a_value_in_a_list_a_field_and_an_item() {
    let (printed, errors) = run("none-values", NONE_VALUES).unwrap();
    assert_eq!(printed, NONE_VALUES_PRINTED, "{errors}");
    assert!(
        errors.starts_with("panic: index 3 is out of range for dimension 0 of length 3\n"),
        "{errors}"
    );
}

/// `get` and `setdefault` of a dict whose values may be `None`: a `None` in the dict is found,
/// and is not the default.
#[test]
fn a_dict_gives_values_that_may_be_none() {
    let program = "\
class Wall(Struct, Copy):
    t: float


def main():
    d: dict[str, i64 | None] = {\"a\": 1, \"b\": None}
    print(d.get(\"a\"), d.get(\"b\"), d.get(\"c\"))
    print(d.get(\"a\", 5), d.get(\"b\", 5), d.get(\"c\", 5), d.get(\"c\", None))
    kept = d.setdefault(\"b\", 7)
    added = d.setdefault(\"z\", 9)
    print(kept, added, d)
    walls: dict[str, Wall | None] = {\"w\": Wall(1.5), \"n\": None}
    print(walls.get(\"w\"), walls.get(\"n\"), walls.get(\"m\"))
";
    let (printed, errors) = run("none-dict-values", program).unwrap();
    assert_eq!(
        printed,
        "\
1 None None
1 None 5 None
None 9 {'a': 1, 'b': None, 'z': 9}
Wall(t=1.5) None None
",
        "{errors}"
    );
}
