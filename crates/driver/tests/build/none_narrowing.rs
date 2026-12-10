//! The narrowing siblings of `is None` on a union, found by the 0.4.0 pre-tag re-scan after
//! roadmap 1.9.305: `None` first in a conditional expression (1.9.309), assigning a member to a
//! union with `None` (1.9.310), `match` after `case None:` on a union and a class pattern on a
//! `T | None` (1.9.311), and `== None` and `!= None`, which now narrow as `is` does, with a
//! comprehension's filter (1.9.312).

use super::none_checks::run;

/// Each form the re-scan found refused, with what CPython prints for it but for `3.0`, an
/// `f64`.
const SIBLINGS: &str = "\
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


class Box(Struct):
    pet: Cat | Dog | None


def name(p: Cat | Dog) -> str:
    match p:
        case Cat() as c:
            return \"cat \" + c.name
        case Dog() as d:
            return \"dog \" + d.name


def pick(k: i64) -> Cat | Dog | None:
    if k == 0:
        return None
    return Dog(\"d\")


def take(v: list[f64] | None) -> i64:
    return -1 if v is None else len(v)


def first(k: i64) -> f64 | None:
    return None if k == 0 else 3


def again(v: Cat | Dog | None) -> str:
    return \"none\" if v is None else \"some\"


def reassigned(k: i64) -> str:
    x = pick(k)
    if x is None:
        x = Cat(\"new\")
    return name(x) + \" \" + again(x)


def equality(x: f64 | None, v: Cat | Dog | None) -> str:
    if x != None and None != v:
        return name(v) + \" \" + f\"{x + 1.0}\"
    if v == None:
        return \"no pet\"
    return name(v)


def captured(v: Cat | Dog | None) -> str:
    match v:
        case None:
            return \"none\"
        case w:
            return name(w)


def wildcard(v: Cat | Dog | None) -> str:
    match v:
        case None:
            return \"none\"
        case _:
            return name(v)


def class_first(v: Cat | None) -> str:
    match v:
        case Cat() as c:
            return \"cat \" + c.name
        case None:
            return \"none\"


def main():
    print(first(0), first(1), take(None if first(0) is None else [1, 2]))
    b = Box(None if first(1) is None else Cat(\"boxed\"))
    p = b.pet
    print(name(p) if p is not None else \"empty\")
    ys: list[list[f64] | None] = [None if j == 0 else [] for j in range(2)]
    print(ys)
    print(reassigned(0), reassigned(1))
    print(equality(1.5, Cat(\"c\")), equality(None, None), equality(None, Dog(\"e\")))
    print(captured(None), captured(Dog(\"w\")), wildcard(None), wildcard(Cat(\"x\")))
    print(class_first(None), class_first(Cat(\"y\")))
    xs: list[f64 | None] = [1.0, None, 2.5]
    print([x + 1.0 for x in xs if x is not None])
";

/// Each sibling builds and prints what Python prints. Before, every function here but `name`,
/// `pick` and `take` was refused: `None if ... else 3` as found `None` and `i64`, the
/// assignment and `case w:` as leaving `None` in `x` and `w`, `case Cat()` before `case None:`
/// as not matching a `Cat | None`, `!= None` as leaving `x` a `f64 | None`, and the filter as
/// leaving each `x` one.
#[test]
fn none_tests_narrow_in_every_form() {
    let printed = "\
None 3.0 -1
cat boxed
[None, []]
cat new some dog d some
cat c 2.5 no pet dog e
none dog w none cat x
none cat y
[2.0, 3.5]
";
    let (out, err) = run("none-narrowing", SIBLINGS).unwrap();
    assert_eq!(err, "");
    assert_eq!(out, printed);
}
