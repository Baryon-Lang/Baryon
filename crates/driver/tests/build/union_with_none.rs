//! Unions where `None` meets them, from the 0.4.0 pre-tag re-scan's pass 5: a union where its
//! union with `None` is expected (roadmap 1.9.316), a member stored in a generic's `T | None`
//! with `T` fixed to a union (1.9.314), and `except (A, B) as e:` (1.9.315).

use super::none_checks::run;

/// A `Cat | Dog` returned, assigned, stored in a field and a list and appended where a
/// `Cat | Dog | None` is expected; a `Cat` stored in a `Box[Cat | Dog]`'s `T | None` field; and
/// a tuple `except` with a name, raised again.
const UNIONS: &str = "\
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


class Home(Struct):
    pet: Cat | Dog | None


class Box[T](Struct):
    v: T | None


class Failed(Exception):
    code: i64


class Other(Exception):
    text: str


def whole(k: i64) -> Cat | Dog:
    if k == 0:
        return Cat(\"c\")
    return Dog(\"d\")


def show(v: Cat | Dog | None) -> str:
    match v:
        case None:
            return \"none\"
        case Cat() as c:
            return \"cat \" + c.name
        case Dog() as d:
            return \"dog \" + d.name


def returned(k: i64) -> Cat | Dog | None:
    return whole(k)


def either(n: i64) -> Raises[i64, Failed | Other]:
    if n == 0:
        raise Failed(n)
    raise Other(\"other\")


def again(n: i64) -> Raises[i64, Failed | Other]:
    try:
        return either(n)
    except (Failed, Other) as e:
        print(\"again\", n)
        raise


def main():
    x: Cat | Dog | None = whole(0)
    h = Home(None)
    h.pet = whole(1)
    xs: list[Cat | Dog | None] = [whole(0), None]
    xs.append(whole(1))
    print(show(returned(1)), show(x), show(h.pet), [show(v) for v in xs])
    b = Box[Cat | Dog](None)
    b.v = Cat(\"boxed\")
    print(b.v is None)
    for n in range(2):
        try:
            again(n)
        except (Failed, Other):
            print(\"caught\", n)
";

/// Each builds and prints what Python prints. Before, every `whole(...)` where a
/// `Cat | Dog | None` is expected was refused, `b.v = Cat("boxed")` reached clang with invalid
/// IR, and `except (Failed, Other) as e:` failed to build with a value of unknown type.
#[test]
fn unions_go_where_their_union_with_none_is_expected() {
    let printed = "\
dog d cat c dog d ['cat c', 'none', 'dog d']
False
again 0
caught 0
again 1
caught 1
";
    let (out, err) = run("union-with-none", UNIONS).unwrap();
    assert_eq!(err, "");
    assert_eq!(out, printed);
}

/// A generic's `T | None` with `T` fixed to `Cat | Dog` is held apart from `Cat | Dog | None`
/// and does not convert to it yet (roadmap 1.9.314), so the message shows it with the union in
/// parentheses rather than printing two types that read the same.
#[test]
fn a_generic_optional_of_a_union_is_shown_apart() {
    let program = "\
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


def opt[T](v: Owned[T]) -> T | None:
    return v


def show(v: Cat | Dog | None) -> str:
    return \"none\" if v is None else \"some\"


def main():
    pet: Cat | Dog = Cat(\"c\")
    print(show(opt(pet)))
";
    let (out, err) = run("generic-optional-of-union", program).unwrap();
    assert_eq!(out, "");
    assert!(
        err.contains("`v` has type `Cat | Dog | None`, found `(Cat | Dog) | None`"),
        "{err}"
    );
}
