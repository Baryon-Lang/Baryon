//! Unions where `None` meets them, from the 0.4.0 pre-tag re-scan's pass 5: a union where its
//! union with `None` is expected (roadmap 1.9.316), a member stored in a generic's `T | None`
//! with `T` fixed to a union (1.9.314), `except (A, B) as e:` (1.9.315), `is None` on a value
//! whose type is a type parameter (1.9.326), a union of 256 members and `None` (1.9.327), a
//! capture name bound again in a later `case` of a `match` on a union (1.9.328), a copy capture
//! stored in a variable of a wider type (1.9.330) and a capture name bound again by a later
//! `match` (1.9.338), and one generic built at both kinds of union with `None` (1.9.1148).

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

/// A generic's `T | None` with `T` fixed to `Cat | Dog` is `Cat | Dog | None`, and goes where that
/// is expected (roadmap 1.7.29); it was a type of its own, shown as `(Cat | Dog) | None`.
#[test]
fn a_generic_optional_of_a_union_is_the_union_with_none() {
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
    assert_eq!(err, "");
    assert_eq!(out, "some\n");
}

/// One generic function called with `A | B | None` and with a `T | None` whose `T` is `A | B`
/// builds one instance, since the two are one type (roadmap 1.7.29). They were two instances of
/// one name, which clang refused (roadmap 1.9.1148, Neon's issue #1566).
#[test]
fn a_generic_optional_of_a_union_shares_its_instance() {
    let program = "\
class A(Struct):
    s: str


class B(Struct):
    x: i64


def wrap[T](x: Owned[T]) -> T | None:
    return x


def inspect[T](x: T) -> bool:
    return x is None


def check_opt[U](u: Owned[U]) -> bool:
    w: U | None = wrap(u)
    return inspect(w)


def main():
    u1: A | B | None = None
    print(inspect(u1))
    u2: A | B = A(\"heap \" + \"text\")
    print(check_opt(u2))
";
    let (out, err) = run("generic-optional-of-union-instance", program).unwrap();
    assert_eq!((out.as_str(), err.as_str()), ("True\nFalse\n", ""));
}

/// `is None` and `is not None` on a value whose type is a type parameter are decided by the
/// type each instance fixes (roadmap 1.9.326): an optional, a union with `None`, `None` itself,
/// and a type that is never `None`, on a parameter, a loop variable, a list item, a tuple item,
/// a generic struct's field and in a comprehension. Each was a constant before, `False` for
/// `is None`, whatever the instance.
#[test]
fn is_none_on_a_type_parameter_is_decided_per_instance() {
    let program = "\
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


class Box[T](Struct):
    value: T

    def empty(self) -> bool:
        return self.value is None


def missing[T](value: T) -> bool:
    return value is None


def count_missing[T](values: list[T]) -> i64:
    count = 0
    for value in values:
        if value is None:
            count += 1
    return count


def present[T](values: list[T]) -> list[bool]:
    return [value is not None for value in values]


def first[T](pair: tuple[T, i64]) -> bool:
    return pair[0] is None


def main():
    nothing: i64 | None = None
    three: i64 | None = 3
    pet: Cat | Dog | None = None
    dog: Cat | Dog | None = Dog(\"rex\")
    print(missing(nothing), missing(three), missing(None), missing(4))
    print(missing(pet), missing(dog))
    readings: list[f64 | None] = [1.0, None, None]
    print(count_missing(readings), count_missing([1, 2]), present(readings))
    pair: tuple[i64 | None, i64] = (None, 1)
    print(first(pair), Box(nothing).empty(), Box(three).empty(), Box(2).empty())
";
    let (out, err) = run("is-none-on-type-parameter", program).unwrap();
    assert_eq!(err, "");
    assert_eq!(
        out,
        "True False True False\nTrue False\n2 0 [True, False, False]\nTrue True False False\n"
    );
}

/// A union of 256 members and `None` is not narrowed by a `None` check (roadmap 1.9.327): its
/// tag is two bytes and the union of the 256 members alone has a one-byte tag, so the narrowed
/// type would read a one-byte field one byte off. Reading it as a member is refused, where it
/// printed `0` for `201`; 255 members and `None` narrow as before.
#[test]
fn a_union_of_256_members_and_none_is_not_narrowed() {
    let program = |members: usize| {
        let names: Vec<String> = (0..members).map(|index| format!("C{index:03}")).collect();
        let classes: Vec<String> = names
            .iter()
            .map(|name| format!("class {name}(Struct):\n    v: u8\n"))
            .collect();
        let classes = classes.join("\n\n");
        let union = names.join(" | ");
        let last = &names[members - 1];
        format!(
            "{classes}\n\ndef value(x: {union}) -> u8:\n    match x:\n        \
             case {last}(v=a):\n            return a\n        case _:\n            \
             return 0\n\n\ndef main():\n    x: {union} | None = {last}(201)\n    \
             if x is not None:\n        print(value(x))\n"
        )
    };
    let (out, err) = run("union-255-members", &program(255)).unwrap();
    assert_eq!((out.as_str(), err.as_str()), ("201\n", ""));
    let (out, err) = run("union-256-members", &program(256)).unwrap();
    assert_eq!(out, "");
    assert!(err.contains("error: `x` has type `C000 | C001"), "{err}");
    assert!(err.contains("C255`, found `C000 | C001"), "{err}");
}

/// A capture name bound in two cases of a `match` on a union reads the field of the case that
/// matched (roadmap 1.9.328); the borrowed `str` is neither freed nor copied by the rebinding.
#[test]
fn a_capture_name_bound_again_reads_its_own_case() {
    let program = "\
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


def pet(v: Cat | Dog) -> str:
    match v:
        case Cat(name=n):
            return \"cat \" + n
        case Dog(name=n):
            return \"dog \" + n


def main():
    print(pet(Dog(\"d\")), pet(Cat(\"c\")))
";
    let (out, err) = run("capture-bound-again", program).unwrap();
    assert_eq!((out.as_str(), err.as_str()), ("dog d cat c\n", ""));
}

/// A copy capture goes into an existing variable of a wider type wrapped, as an assignment's
/// value does (roadmap 1.9.330); the build stopped in clang, which was given an `f64` to store
/// as an `f64 | None`.
#[test]
fn a_copy_capture_widens_into_its_variable() {
    let program = "\
def show(v: f64):
    x: f64 | None = None
    match v:
        case x:
            print(\"in\", x)
    print(\"after\", x, x is None)


def main():
    show(2.5)
";
    let (out, err) = run("capture-widens", program).unwrap();
    assert_eq!(
        (out.as_str(), err.as_str()),
        ("in 2.5\nafter 2.5 False\n", "")
    );
}

/// A capture name bound in one `match` and again in a later one reads each `match`'s own part
/// (roadmap 1.9.338).
#[test]
fn a_capture_name_bound_by_two_matches_reads_each_part() {
    let program = "\
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


def two(v: Cat | Dog, w: Cat | Dog) -> str:
    out = \"\"
    match v:
        case Cat(name=n):
            out += \"cat \" + n
        case Dog(name=n):
            out += \"dog \" + n
    match w:
        case Cat(name=n):
            out += \" cat \" + n
        case Dog(name=n):
            out += \" dog \" + n
    return out


def main():
    print(two(Cat(\"tom\"), Dog(\"rex\")))
";
    let (out, err) = run("capture-two-matches", program).unwrap();
    assert_eq!((out.as_str(), err.as_str()), ("cat tom dog rex\n", ""));
}

/// A bare `return` in a function that gives a union with `None` returns that member. It wrote no
/// member, so the caller read whatever the memory held.
#[test]
fn a_bare_return_gives_the_none_of_a_union() {
    let program = "\
class Cat(Struct):
    name: str


class Dog(Struct):
    tag: str


def pick(k: int) -> Cat | Dog | None:
    a = Cat(f\"c{k}\")
    if k == 1:
        return
    if k == 0:
        return a
    return


def main():
    for k in range(3):
        print(pick(k) is None)
";
    let (out, err) = run("union-bare-return", program).unwrap();
    assert_eq!((out.as_str(), err.as_str()), ("False\nTrue\nTrue\n", ""));
}
