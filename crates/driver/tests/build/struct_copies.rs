//! `.copy()` of a struct, a list and a `dict`, built and run (roadmap 1.9.428): the copy owns
//! every part of its own, so changing it leaves the original alone, and a struct that defines
//! `copy` is copied by it wherever it is held.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Builds `main.byn`, runs it, and returns what it printed followed by what went wrong, if
/// anything did.
fn printed(name: &str, program: &str) -> std::io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, program) = baryon_build(&directory)?;
    if !output.status.success() {
        return Ok(stderr(&output));
    }
    let ran = Command::new(&program).output()?;
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned() + &stderr(&ran))
}

/// A struct with a field of each kind, copied and changed: a nested struct, one with its own
/// `copy`, alone, in a list, in a union and generic, lists of lists, a `dict` of lists, a tuple,
/// two optionals, an array and a `Path`; then the same through a type parameter.
#[test]
fn every_kind_of_field_is_copied() {
    let program = r#"
from pathlib import Path


class Plain(Struct):
    x: f64
    name: str
    small: i8


class Tag(Struct):
    label: str

    def copy(self) -> Tag:
        return Tag(self.label + "!")


class Count(Struct):
    n: i64

    def copy(self) -> Count:
        return Count(self.n + 1)


class Box[T](Struct):
    item: T

    def copy(self) -> Box[T]:
        print("box copied")
        return Box(self.item.copy())


class Big(Struct):
    plain: Plain
    tag: Tag
    counts: list[Count]
    rows: list[list[str]]
    table: dict[str, list[i64]]
    pair: tuple[str, list[f64]]
    maybe: str | None
    none: list[str] | None
    one: Plain | Tag | None
    values: Array[f64, 2]
    box: Box[str]
    path: Path


def same[T](x: T) -> T:
    return x.copy()


def show(big: Big):
    match big.one:
        case Tag() as held:
            print(held.label)
        case Plain() as plain:
            print(plain.name)
        case None:
            print("none")


def main():
    big = Big(Plain(1.5, f"p{1}", 3), Tag(f"t{2}"), [Count(1), Count(2)],
              [[f"a{3}", "b"], []], {f"k{1}": [1, 2], "z": []},
              (f"pair{9}", [0.5]), f"maybe{1}", None, Tag(f"one{1}"),
              Array([[1.0, 2.0], [3.0, 4.0]]), Box(f"in{1}"), Path("runs") / "a.txt")
    other = big.copy()
    other.plain.name = "changed"
    other.rows[0].append(f"new{1}")
    other.table["k1"].append(7)
    other.table[f"fresh{1}"] = [9]
    other.values[0, 0] = 100.0
    print(big.plain.name, big.rows, big.table, big.values[0, 0], big.maybe, big.path)
    print(other.plain.name, other.rows, other.table, other.values[0, 0], other.maybe)
    print(other.tag.label, other.counts[0].n, other.counts[1].n, other.pair, other.none is None)
    show(other)
    print(other.box.item, other.path)
    third = same(big)
    print(third.plain.small, third.one)
    several = same([Plain(1.0, f"q{1}", 1)])
    print(several[0].name, same({"a": 1}), same({(1, f"b{1}"): Plain(2.0, "r", 2)}))
    print(same(Path("x") / "y"), same(Array([f"m{1}"])), same(Array([None, 2.0])))
    xs = [[1, 2], [3]]
    ys = xs.copy()
    ys[0].append(4)
    print(xs, ys, sorted([3, 1]))
"#;
    assert_eq!(
        printed("struct-copies", program).unwrap(),
        "\
box copied
p1 [['a3', 'b'], []] {'k1': [1, 2], 'z': []} 1.0 maybe1 runs/a.txt
changed [['a3', 'b', 'new1'], []] {'k1': [1, 2, 7], 'z': [], 'fresh1': [9]} 100.0 maybe1
t2! 2 3 ('pair9', [0.5]) True
one1!
in1 runs/a.txt
box copied
3 Tag(label='one1!')
q1 {'a': 1} {(1, 'b1'): Plain(x=2.0, name='r', small=2)}
x/y ['m1'] [None 2.0]
[[1, 2], [3]] [[1, 2, 4], [3]] [1, 3]
"
    );
}

/// A linked list of 100,000 structs and a tree are copied without a stack frame per link.
#[test]
fn a_struct_that_holds_itself_is_copied_link_by_link() {
    let program = r#"
class Node(Struct):
    value: str
    next: Node | None


class Tree(Struct):
    name: str
    left: Tree | None
    right: Tree | None
    extra: list[Tree]


def grow(depth: i64) -> Tree | None:
    if depth == 0:
        return None
    return Tree(f"t{depth}", grow(depth - 1), grow(depth - 1), [])


def total(tree: Tree) -> i64:
    count = len(tree.name)
    match tree.left:
        case Tree() as t:
            count += total(t)
        case None:
            pass
    match tree.right:
        case Tree() as t:
            count += total(t)
        case None:
            pass
    for child in tree.extra:
        count += total(child)
    return count


def main():
    chain: Node | None = None
    for i in range(100000):
        chain = Node(f"n{i}", chain)
    if chain is not None:
        copied = chain.copy()
        chain.value = "gone"
        print(copied.value)
        length = 0
        rest: Node | None = copied
        while rest is not None:
            length += 1
            rest = rest.next
        print(length)
    tree = grow(8)
    if tree is not None:
        tree.extra.append(Tree("extra", None, None, []))
        twin = tree.copy()
        twin.extra[0].name = "longer name"
        print(total(tree), total(twin))
"#;
    assert_eq!(
        printed("linked-struct-copies", program).unwrap(),
        "n99999\n100000\n515 521\n"
    );
}

/// Generic structs, copied by their own methods and by generic functions, a frame through a
/// type parameter, a narrowed optional, and a `dict` copied after entries were removed.
#[test]
fn generic_structs_frames_and_dicts_are_copied() {
    let program = r#"
class Point(Struct):
    x: f64
    name: str


class Holder[T](Struct):
    items: list[T]
    first: T | None


class Pair[T](Struct):
    a: T
    b: Holder[T]

    def twin(self) -> Pair[T]:
        return self.copy()


def same[T](x: T) -> T:
    return x.copy()


def twice[T](x: Holder[T]) -> list[Holder[T]]:
    return [x.copy(), x.copy()]


def main():
    df = DataFrame({"a": Array([1, 2]), "b": Array(["x", "y"])})
    kept = same(df)
    print(kept)
    h = Holder([Point(1.0, f"p{1}")], Point(2.0, f"q{2}"))
    both = twice(h)
    both[0].items[0].name = "zz"
    print(h, both)
    p = Pair(f"s{1}", Holder([f"t{1}"], None))
    q = p.twin()
    q.b.items.append("u")
    print(p, q)
    maybe: Point | None = Point(1.0, f"m{1}")
    if maybe is not None:
        other = maybe.copy()
        other.name = "n"
        print(maybe, other)
    empty: dict[str, list[str]] = {}
    print(empty.copy(), same(empty))
    d = {f"a{1}": [f"b{1}"]}
    e = d.copy()
    v = e.pop("a1")
    print(d, e, v)
    for i in range(100):
        e[f"k{i}"] = [f"v{i}"]
    for i in range(0, 100, 2):
        del e[f"k{i}"]
    f = e.copy()
    f["new"] = []
    print(len(e), len(f), "k1" in f, "k0" in f, f["k99"])
"#;
    assert_eq!(
        printed("generic-struct-copies", program).unwrap(),
        "   a  b
0  1  x
1  2  y
Holder(items=[Point(x=1.0, name='p1')], first=Point(x=2.0, name='q2')) \
[Holder(items=[Point(x=1.0, name='zz')], first=Point(x=2.0, name='q2')), \
Holder(items=[Point(x=1.0, name='p1')], first=Point(x=2.0, name='q2'))]
Pair(a='s1', b=Holder(items=['t1'], first=None)) Pair(a='s1', b=Holder(items=['t1', 'u'], \
first=None))
Point(x=1.0, name='m1') Point(x=1.0, name='n')
{} {}
{'a1': ['b1']} {} ['b1']
50 51 True False ['v99']
"
    );
}

/// A tuple, a union and a `T | None` have a `.copy()` of their own (roadmap 1.9.2275): of a
/// variable, a parameter, a field, an element and a value of a type parameter. A copy of `None` is
/// `None`, and a member that defines `copy` is copied by it.
#[test]
fn a_tuple_a_union_and_an_optional_are_copied_whole() {
    let program = r#"
class Cow(Struct):
    names: list[str]


class Pig(Struct):
    names: list[str]
    weight: f64

    def copy(self) -> Pig:
        return Pig(["twin"], self.weight)


class Hen(Struct, Copy):
    eggs: i64


class Barn(Struct):
    first: Cow | Pig | None
    pair: tuple[str, list[i64]]
    note: str | None


def twin(animal: Cow | Pig) -> Cow | Pig:
    return animal.copy()


def keep(name: list[str] | None) -> list[str] | None:
    return name.copy()


def both[T](a: T, b: T | None) -> tuple[T, T | None]:
    return (a.copy(), b.copy())


def main():
    animals: list[Cow | Pig] = [Cow(["Berta"]), Pig(["Rosa"], 9.0)]
    for i in range(len(animals)):
        other = animals[i].copy()
        match other:
            case Cow() as cow:
                print(cow.names)
            case Pig() as pig:
                print(pig)
        animals.append(twin(animals[i]))
    print(animals)
    a = keep(["x"])
    b = a.copy()
    if b is not None:
        b.append("y")
    print(a, b, keep(None))
    t = ("a", [1, 2])
    u = t.copy()
    print(t, u, u[1].copy())
    barn = Barn(None, ("p", [3]), "n")
    note = barn.note.copy()
    first = barn.first.copy()
    barn.first = Cow(["Z"])
    pair = barn.pair.copy()
    print(note, first, barn, pair)
    print(both([1], [2]), both("s", None), both(3, 4))
    h: Hen | Cow = Hen(3)
    g = h.copy()
    print(g, h)
    union_or_none: Cow | Pig | None = None
    print(union_or_none.copy())
    print(last([t]), last([b]), last(animals), last([(1, 2)]))


def last[T](values: list[T]) -> T:
    return values[len(values) - 1].copy()
"#;
    let expected = "\
['Berta']
Pig(names=['twin'], weight=9.0)
[Cow(names=['Berta']), Pig(names=['Rosa'], weight=9.0), Cow(names=['Berta']), Pig(names=['twin'], weight=9.0)]
['x'] ['x', 'y'] None
('a', [1, 2]) ('a', [1, 2]) [1, 2]
n None Barn(first=Cow(names=['Z']), pair=('p', [3]), note='n') ('p', [3])
([1], [2]) ('s', None) (3, 4)
Hen(eggs=3) Hen(eggs=3)
None
('a', [1, 2]) ['x', 'y'] Pig(names=['twin'], weight=9.0) (1, 2)
";
    assert_eq!(printed("copies-whole", program).unwrap(), expected);
}
