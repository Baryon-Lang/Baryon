//! A variable a `None` check has narrowed, passed as an `InOut` argument (roadmap 1.9.313,
//! issue #1045, found by the 0.4.0 pre-tag re-scan as R20 and S22). The function may store
//! `None` in it, so the caller could not go on taking it for what the check showed: after
//! `if pet is not None: clear(pet)`, reading `pet` as a `Cat | Dog` read a member that was not
//! there. A union with `None` is refused as an `InOut` argument where it is narrowed, as a
//! plain `T | None` always was. Where the call is allowed, the parameter has the narrowed type
//! and cannot store `None`, so the variable stays narrowed (roadmap 1.9.337).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The union and the plain optional, narrowed by `is not None`, are both refused, with a note
/// that says why. The refused call does not change what the check showed, so `show(pet)` after
/// it is clean. Passed where it is not narrowed, and checked after, the union is clean.
#[test]
fn a_narrowed_variable_is_not_an_in_out_argument() {
    let program = r#"
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


def clear(pet: InOut[Cat | Dog | None]):
    pet = None


def clear_number(x: InOut[f64 | None]):
    x = None


def show(pet: Cat | Dog):
    pass


def main():
    pet: Cat | Dog | None = Cat("a")
    if pet is not None:
        clear(pet)
        show(pet)
    x: f64 | None = 1.5
    if x is not None:
        clear_number(x)
    kept: Cat | Dog | None = Dog("b")
    clear(kept)
    if kept is not None:
        show(kept)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `pet` is changed by the call, so it must have type `Cat | Dog | None`, found `Cat | Dog`
  --> main.byn:24:15
   |
24 |         clear(pet)
   |               ^^^ type `Cat | Dog`
   = note: a check narrowed `pet` to `Cat | Dog`, and the function may give it any `Cat | Dog | None`; pass it where it is not narrowed, and check it after the call

error: `x` is changed by the call, so it must have type `f64 | None`, found `f64`
  --> main.byn:28:22
   |
28 |         clear_number(x)
   |                      ^ type `f64`
   = note: a check narrowed `x` to `f64`, and the function may give it any `f64 | None`; pass it where it is not narrowed, and check it after the call"
    );
}

/// Every way a union narrows, and every way an `InOut` argument is passed, is refused the same
/// way, in source order: assignment of a member, an early return, the cases after `case None:`
/// with a keyword argument, a `while` body through a `Callable` value, and a method's argument.
#[test]
fn every_narrowing_and_every_call_form_is_refused() {
    let program = r#"
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


class Keeper(Struct):
    count: i64

    def drop(self: InOut[Self], pet: InOut[Cat | Dog | None]):
        pet = None


def clear(pet: InOut[Cat | Dog | None]):
    pet = None


def early(pet: InOut[Cat | Dog | None]):
    if pet is None:
        return
    clear(pet)


def main():
    a: Cat | Dog | None = None
    a = Cat("a")
    clear(a)
    b: Cat | Dog | None = Dog("b")
    match b:
        case None:
            pass
        case _:
            clear(pet=b)
    c: Cat | Dog | None = Dog("c")
    while c is not None:
        f = clear
        f(c)
    d: Cat | Dog | None = Dog("d")
    k = Keeper(0)
    if d is not None:
        k.drop(d)
"#;
    let errors = check_one(program);
    let refused: Vec<&str> = errors
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect();
    let changed = "error: `pet` is changed by the call, so it must have type `Cat | Dog | None`, \
                   found `Cat | Dog`";
    let called = "error: `argument 1` is changed by the call, so it must have type \
                  `Cat | Dog | None`, found `Cat | Dog`";
    assert_eq!(refused, [changed, changed, changed, called, changed]);
}

/// The exact-type rule holds for a generic function too (roadmap 1.9.317, issue #1049, S25):
/// with `T` fixed to `Cat | Dog` by `value`, a `Cat` passed as `target` would take a `Dog`'s
/// layout into its smaller place. A variable of `T`'s own type passes, and so does one that
/// fixes `T` itself, as `other` does.
#[test]
fn a_generic_in_out_argument_has_the_instance_type() {
    let program = r#"
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str
    age: i64


def reset[T](value: Owned[T], target: InOut[T]):
    target = value


def main():
    cat = Cat("a")
    pet: Cat | Dog = Dog("b", 3)
    reset(pet, cat)
    x = 1.5
    y: f64 | None = None
    reset(y, x)
    other = Cat("c")
    reset(Cat("d"), other)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `target` is changed by the call, so it must have type `Cat | Dog`, found `Cat`
  --> main.byn:17:16
   |
17 |     reset(pet, cat)
   |                ^^^ type `Cat`
   = note: the function may give it any `Cat | Dog`; declare the variable with that type: `cat: Cat | Dog`

error: `target` is changed by the call, so it must have type `f64 | None`, found `f64`
  --> main.byn:20:14
   |
20 |     reset(y, x)
   |              ^ type `f64`
   = note: the function may give it any `f64 | None`; declare the variable with that type: `x: f64 | None`"
    );
}

/// The rule holds on every other generic path the re-scan tried (issue #1049): a type
/// parameter met only inside `InOut[T | None]`, a generic method, and a method of a generic
/// struct called on the value or through its class. Each call would have stored a `Cat | Dog`
/// or a `None` in a variable that holds a `Cat` or an `f64`.
#[test]
fn every_generic_call_path_applies_the_instance_type() {
    let program = r#"
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str
    age: i64


def clear[T](target: InOut[T | None]):
    target = None


class Kit(Struct):
    k: i64

    def reset[T](self, value: Owned[T], target: InOut[T]):
        target = value


class Slot[T](Struct):
    v: T

    def store(self, target: InOut[T], value: Owned[T]):
        target = value


def main():
    cat = Cat("a")
    clear(cat)
    pet: Cat | Dog = Dog("b", 3)
    Kit(1).reset(pet, cat)
    x = 1.5
    y: f64 | None = None
    slot = Slot(y)
    slot.store(x, None)
    other: Cat | Dog = Dog("c", 4)
    slots = Slot(other)
    Slot.store(slots, cat, Cat("d"))
"#;
    let errors = check_one(program);
    let refused: Vec<&str> = errors
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect();
    let changed = |found: &str, expected: &str| {
        format!(
            "error: `target` is changed by the call, so it must have type `{expected}`, \
             found `{found}`"
        )
    };
    assert_eq!(
        refused,
        [
            changed("Cat", "Cat | None"),
            changed("Cat", "Cat | Dog"),
            changed("f64", "f64 | None"),
            changed("Cat", "Cat | Dog"),
        ]
    );
}

/// A variable narrowed before a loop or a `try` stays narrowed through an `InOut` call that
/// takes the narrowed type, so a second call that could store `None` is refused there too
/// (roadmap 1.9.337, issue #1075, memory-unsafe before): the call used to forget the narrowing
/// in the loop body's copy of what was known, which the loop then dropped, so the second call
/// was allowed and the next pass read `None` as a member. A method on an `InOut` receiver keeps
/// the narrowing as well, as Python's `c.bump()` would.
#[test]
fn an_in_out_call_keeps_the_narrowing_in_loops_and_handlers() {
    let program = r#"
class Cat(Struct):
    name: str
    n: i64

    def bump(self: InOut[Self]):
        self.n += 1


class Failed(Exception):
    text: str


def grow(cat: InOut[Cat]):
    cat.n += 1


def clear(cat: InOut[Cat | None]):
    cat = None


def fail() -> Raises[None, Failed]:
    raise Failed("no")


def looped(cat: InOut[Cat | None]):
    if cat is not None:
        for step in range(2):
            grow(cat)
            clear(cat)


def handled(cat: InOut[Cat | None]):
    if cat is not None:
        try:
            cat.bump()
            clear(cat)
            fail()
        except Failed:
            print(cat.n)


def kept(cat: InOut[Cat | None]):
    if cat is not None:
        cat.bump()
        grow(cat)
        print(cat.n)
"#;
    let errors = check_one(program);
    let refused: Vec<&str> = errors
        .lines()
        .filter(|line| line.starts_with("error:") || line.starts_with("  -->"))
        .collect();
    let changed = "error: `cat` is changed by the call, so it must have type `Cat | None`, \
                   found `Cat`";
    assert_eq!(
        refused,
        [
            changed,
            "  --> main.byn:29:19",
            changed,
            "  --> main.byn:36:19"
        ]
    );
}

/// A variable of type `None` has no storage to change, so it is refused as an `InOut`
/// argument, to a plain and to a generic parameter (roadmap 1.9.351): both calls stopped in
/// clang with an undefined value.
#[test]
fn a_none_variable_is_not_an_in_out_argument() {
    let program = r"
def clear(target: InOut[None]) -> None:
    target = None


def make[T](target: InOut[T | None]) -> None:
    target = None


def main() -> None:
    x: None = None
    clear(x)
    make(x)
";
    assert_eq!(
        check_one(program),
        "\
error: an `InOut` argument of type `None` is not built yet
  --> main.byn:11:11
   |
11 |     clear(x)
   |           ^ type `None`
   = note: declare the variable optional, `x: T | None = None`, to change it

error: an `InOut` argument of type `None` is not built yet
  --> main.byn:12:10
   |
12 |     make(x)
   |          ^ type `None`
   = note: declare the variable optional, `x: T | None = None`, to change it"
    );
}

/// A variable of type `None`, or `None` itself, given to a parameter that takes more,
/// `InOut[Cat | None]`, is the one type mismatch, not that and the error above at the same
/// place (roadmap 1.9.359, found by the pre-tag re-scan as R29).
#[test]
fn none_given_to_a_wider_in_out_parameter_is_reported_once() {
    let program = r"
class Cat(Struct):
    name: str


def fill(v: InOut[Cat | None]) -> None:
    v = None


def main() -> None:
    x = None
    fill(x)
    fill(None)
";
    let errors = check_one(program);
    let reported: Vec<&str> = errors
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect();
    assert_eq!(
        reported,
        [
            "error: `v` is changed by the call, so it must have type `Cat | None`, found `None`",
            "error: `v` is changed by the call, so it must have type `Cat | None`, found `None`",
        ]
    );
}

/// A frame passed where an optional frame, or a struct holding one, is changed (roadmap
/// 1.9.1093, issue #1503, found by Neon). The checker let any argument holding a frame through,
/// so `clear(df)` stored `None` in a frame variable and the program read freed memory. Only a
/// frame of the same layout passes: the same columns, whatever struct names its rows.
#[test]
fn a_frame_is_changed_only_as_a_frame_of_its_own_layout() {
    let program = r#"
class Row(Struct):
    val: int


class Other(Struct):
    val: int


class Box[T](Struct):
    item: T


def clear(df: InOut[DataFrame[Row] | None]):
    df = None


def clear_box(b: InOut[Box[DataFrame[Row]] | None]):
    b = None


def grow(df: InOut[DataFrame[Row]]):
    df = DataFrame({"val": Array([1, 2, 3])})


def main():
    df: DataFrame[Row] = DataFrame({"val": Array([1, 2])})
    clear(df)
    inner: DataFrame[Row] = DataFrame({"val": Array([1])})
    boxed = Box(inner)
    clear_box(boxed)
    maybe: DataFrame[Row] | None = DataFrame({"val": Array([4])})
    if maybe is not None:
        clear(maybe)
    other: DataFrame[Other] = DataFrame({"val": Array([5])})
    grow(other)
    print(df, maybe, other)
"#;
    let expected = [
        "error: `df` is changed by the call, so it must have type `DataFrame[Row] | None`, found `DataFrame[Row]`\n",
        "  --> main.byn:27:11\n",
        "   |\n",
        "27 |     clear(df)\n",
        "   |           ^^ type `DataFrame[Row]`\n",
        "   = note: the function may give it any `DataFrame[Row] | None`; declare the variable with that type: `df: DataFrame[Row] | None`\n",
        "\n",
        "error: `b` is changed by the call, so it must have type `Box[DataFrame[Row]] | None`, found `Box[DataFrame[Row]]`\n",
        "  --> main.byn:30:15\n",
        "   |\n",
        "30 |     clear_box(boxed)\n",
        "   |               ^^^^^ type `Box[DataFrame[Row]]`\n",
        "   = note: the function may give it any `Box[DataFrame[Row]] | None`; declare the variable with that type: `boxed: Box[DataFrame[Row]] | None`\n",
        "\n",
        "error: `df` is changed by the call, so it must have type `DataFrame[Row] | None`, found `DataFrame[Row]`\n",
        "  --> main.byn:33:15\n",
        "   |\n",
        "33 |         clear(maybe)\n",
        "   |               ^^^^^ type `DataFrame[Row]`\n",
        "   = note: a check narrowed `maybe` to `DataFrame[Row]`, and the function may give it any `DataFrame[Row] | None`; pass it where it is not narrowed, and check it after the call",
    ];
    assert_eq!(check_one(program), expected.concat());
}
