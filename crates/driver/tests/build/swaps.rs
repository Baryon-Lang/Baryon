//! Swaps of two elements or fields that own memory, `xs[i], xs[j] = xs[j], xs[i]` (roadmap
//! 1.7.84). The program prints what `CPython` prints for it, read as Python. The ownership sweep's
//! site `swapped` runs every kind of value through one under Valgrind.

use super::examples::prints;

/// Swaps in a list of every kind of element, in a method, in a generic function and in a sort.
const SWAPS: &str = r#"
class Node(Struct):
    name: str
    left: list[str]
    right: list[str]
    kids: list[Node]

    def __init__(self, name: str):
        self.name = name.copy()
        self.left = [name + "l"]
        self.right = [name + "r"]
        self.kids = []

    def mirror(self: InOut[Self]):
        self.left, self.right = self.right, self.left


class Heap(Struct):
    items: list[str]
    where: list[int]

    def __init__(self):
        self.items = ["a", "b", "c", "d"]
        self.where = [3, 2, 1, 0]

    def swap(self: InOut[Self], i: int, j: int):
        self.items[self.where[i]], self.items[self.where[j]] = self.items[self.where[j]], self.items[self.where[i]]


class P(Struct):
    x: int

    def __init__(self, x: int):
        self.x = x


def turn[T](xs: InOut[list[T]]):
    for i in range(len(xs) // 2):
        xs[i], xs[len(xs) - 1 - i] = xs[len(xs) - 1 - i], xs[i]


def sort(xs: InOut[list[str]]):
    for i in range(len(xs)):
        for j in range(len(xs) - 1):
            if xs[j] > xs[j + 1]:
                xs[j], xs[j + 1] = xs[j + 1], xs[j]


def main():
    names = ["a", "b", "c"]
    i = 0
    j = 2
    names[i], names[j] = names[j], names[i]
    print(names)
    j = 0
    names[i], names[j] = names[j], names[i]
    names[0], names[-1] = names[-1], names[0]
    print(names)
    turn(names)
    print(names)
    nums = [1, 2, 3, 4]
    turn(nums)
    print(nums)
    rows = [[1.0], [2.0, 3.0], []]
    rows[0], rows[1] = rows[1], rows[0]
    print(rows)
    words = ["pear", "fig", "kiwi", "apple"]
    sort(words)
    print(words)
    n = Node("n")
    n.mirror()
    n.left, n.right = n.right, n.left
    n.mirror()
    print(n.left, n.right)
    n.kids.append(Node("x"))
    n.kids.append(Node("y"))
    n.kids[0], n.kids[1] = n.kids[1], n.kids[0]
    n.kids[0].left, n.kids[1].left = n.kids[1].left, n.kids[0].left
    print(n.kids[0].name, n.kids[0].left, n.kids[1].left)
    h = Heap()
    h.swap(0, 1)
    print(h.items)
    ps = [P(1), P(2)]
    ps[0], ps[1] = ps[1], ps[0]
    print(ps[0].x, ps[1].x)
    maybe: list[str | None] = ["q", None]
    maybe[0], maybe[1] = maybe[1], maybe[0]
    print(maybe)
    pairs = [(1, "a"), (2, "b")]
    pairs[0], pairs[1] = pairs[1], pairs[0]
    print(pairs)
    n.name, words[0] = words[0], n.name
    print(n.name, words[0])
"#;

/// Two places trade their values: equal indices, negative ones, fields, nested lists, and
/// indices read from another field.
#[test]
fn elements_and_fields_swap() {
    prints(
        "swaps",
        SWAPS,
        "\
['c', 'b', 'a']
['a', 'b', 'c']
['c', 'b', 'a']
[4, 3, 2, 1]
[[2.0, 3.0], [1.0], []]
['apple', 'fig', 'kiwi', 'pear']
['nr'] ['nl']
y ['xl'] ['yl']
['a', 'b', 'd', 'c']
2 1
[None, 'q']
[(2, 'b'), (1, 'a')]
apple n
",
    )
    .unwrap();
}
