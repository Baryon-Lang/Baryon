//! Methods that take over their value, `self: Owned[Self]`, called on a union (issue #4076): the
//! whole union moves into the call, and the method of the member it holds takes the member.

use super::wider_counters::prints_cleanly;

/// A union of a copy type, a struct that owns text and a generic struct that owns a list, taken
/// over from a list's last element, from a function's result and from a variable; by a method
/// that stores the value, one that raises it away, and not at all because a later argument fails
/// or the call is skipped.
const PROGRAM: &str = r#"class Lost(Exception):
    what: str


class Small(Struct, Copy):
    x: f64

    def into(self: Owned[Self]) -> str:
        return "small"

    def join(self: Owned[Self], others: InOut[list[str]], ok: bool) -> Raises[int, Lost]:
        others.append("small")
        return len(others)


class Named(Struct):
    name: str

    def into(self: Owned[Self]) -> str:
        return self.name

    def join(self: Owned[Self], others: InOut[list[str]], ok: bool) -> Raises[int, Lost]:
        if not ok:
            raise Lost(self.name)
        others.append(self.name)
        return len(others)


class Tree[T](Struct):
    label: str
    parts: list[T]

    def into(self: Owned[Self]) -> str:
        return self.label + str(len(self.parts))

    def join(self: Owned[Self], others: InOut[list[str]], ok: bool) -> Raises[int, Lost]:
        return len(self.parts)


Thing = Small | Named | Tree[str]


def made(i: int) -> Thing:
    if i % 3 == 0:
        return Small(1.0)
    if i % 3 == 1:
        return Named("named" + str(i))
    return Tree("tree" + str(i), ["a" + str(i), "b"])


def flag(ok: bool) -> Raises[bool, Lost]:
    if not ok:
        raise Lost("the flag")
    return ok


def main():
    things = [made(i) for i in range(6)]
    last = things.pop()
    print(last.into())
    print(made(1).into(), made(0).into())
    seen: list[str] = []
    while len(things) > 0:
        thing = things.pop()
        try:
            print(thing.join(seen, len(things) != 1))
        except Lost as e:
            print("lost", e.what)
    print(seen)
    kept = made(4)
    try:
        print(kept.join(seen, flag(False)))
    except Lost as e:
        print("lost", e.what)
    other = made(5)
    if len(seen) > 100:
        print(other.into())
    print("end")
"#;

/// What [`PROGRAM`] prints.
const PRINTED: &str = "\
tree52
named1 small
1
2
2
lost named1
3
['named4', 'small', 'small']
lost the flag
end
";

/// Each value is given away once: nothing is freed twice, read after or lost.
#[test]
fn a_method_takes_over_the_member_a_union_holds() {
    prints_cleanly("union_owned_methods", PROGRAM, PRINTED).unwrap();
}
