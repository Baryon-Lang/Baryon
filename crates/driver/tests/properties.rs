//! `@property` on a struct (roadmap 3.34.2, decision 0083): what the checker says where a
//! property is defined in a form the record does not allow, and where one is called,
//! assigned, changed in place or given a setter. The rendered diagnostics are compared in full.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `text` as a one-file package and returns every diagnostic, rendered and joined by blank
/// lines. An empty string means the package is clean.
fn check(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A property read without parentheses checks, on a struct and through a field that holds one.
#[test]
fn a_property_reads_as_an_attribute() {
    let program = r"
class Time(Struct, Copy):
    jd1: f64
    jd2: f64

    @property
    def jd(self) -> f64:
        return self.jd1 + self.jd2


class Stamp(Struct):
    when: Time


def main():
    t = Time(1.0, 2.0)
    total: f64 = t.jd + Stamp(t).when.jd
    print(total)
";
    assert_eq!(check(program.strip_prefix('\n').unwrap_or(program)), "");
}

/// Parentheses after a property, an assignment to one and `+=` on one are each an error.
#[test]
fn a_property_is_not_called_or_assigned() {
    let program = r"
class Time(Struct, Copy):
    jd1: f64
    jd2: f64

    @property
    def jd(self) -> f64:
        return self.jd1 + self.jd2


def main():
    t = Time(1.0, 2.0)
    print(t.jd())
    t.jd = 3.0
    t.jd += 1.0
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `jd` is a property, read without parentheses
  --> main.byn:12:11
   |
12 |     print(t.jd())
   |           ^^^^^^ called as a method
   = note: write `.jd`, not `.jd()`

error: a property cannot be assigned
  --> main.byn:13:5
   |
13 |     t.jd = 3.0
   |     ^^^^ computed on every read
   = note: assign the fields it is computed from; a property has no setter

error: a property cannot be assigned
  --> main.byn:14:5
   |
14 |     t.jd += 1.0
   |     ^^^^ computed on every read
   = note: assign the fields it is computed from; a property has no setter"
    );
}

/// The start of a program with a property that gives a list, one that gives an array and one that
/// gives a struct, for the tests of changes to what a property gives. `main` starts at line 32.
const HOLDER: &str = r"class Point(Struct):
    x: f64


class Holder(Struct):
    kept: list[f64]

    @property
    def values(self) -> list[f64]:
        return self.kept.copy()

    @property
    def grid(self) -> Array[f64, 2]:
        return Array([[1.0, 2.0], [3.0, 4.0]])

    @property
    def point(self) -> Point:
        return Point(1.0)


class Outer(Struct):
    holder: Holder


def grow(values: InOut[list[f64]]):
    values.append(1.0)


def main():
    a = Holder([1.0])
    b = Outer(Holder([1.0]))
    several = [Holder([1.0])]
";

/// Checks `line` as the last line of `HOLDER`'s `main`.
fn change(line: &str) -> String {
    check(&format!("{HOLDER}    {line}\n"))
}

/// A property gives a new value on every read, so a change to part of it would be lost without a
/// word: it is an error that says to change the field a property copies, `return
/// self.kept.copy()`, and to name the value first for a property that computes it.
#[test]
fn a_change_to_part_of_a_property_is_an_error() {
    assert_eq!(
        change("a.grid[0, 1] = 5.0"),
        r"error: `a.grid` is a property, so a change to what it gives would be lost
  --> main.byn:33:5
   |
33 |     a.grid[0, 1] = 5.0
   |     ^^^^^^^^^^^^ a new value on every read
   = note: name the value first, `value = a.grid`, then change `value`"
    );
    assert_eq!(
        change("b.holder.values = [5.0]"),
        r"error: a property cannot be assigned
  --> main.byn:33:5
   |
33 |     b.holder.values = [5.0]
   |     ^^^^^^^^^^^^^^^ computed on every read
   = note: assign `b.holder.kept`, which it copies"
    );
    assert_eq!(
        change("a.values[0] = 5.0"),
        r"error: `a.values` is a property, so a change to what it gives would be lost
  --> main.byn:33:5
   |
33 |     a.values[0] = 5.0
   |     ^^^^^^^^^^^ a new value on every read
   = note: change `a.kept`, which it copies"
    );
}

/// Every other way to change what a property gives is the same error, reported once: an augmented
/// assignment, a slice, a field, a view, a method that changes its receiver, an `InOut`
/// argument, one target of several, and a property reached through a field or an element.
#[test]
fn every_way_to_change_what_a_property_gives_is_an_error() {
    for (line, read) in [
        ("a.values[0] += 5.0", "a.values"),
        ("a.grid[0, :] = 5.0", "a.grid"),
        ("a.grid[0, 1] *= 5.0", "a.grid"),
        ("a.grid.T[0, 1] = 5.0", "a.grid"),
        ("a.point.x = 5.0", "a.point"),
        ("a.point.x += 5.0", "a.point"),
        ("a.values.append(5.0)", "a.values"),
        ("a.values.sort()", "a.values"),
        ("grow(a.values)", "a.values"),
        ("x, a.values[0] = 1.0, 2.0", "a.values"),
        ("b.holder.values[0] = 5.0", "b.holder.values"),
        ("several[0].values[0] = 5.0", "several[0].values"),
    ] {
        let report = change(line);
        let message =
            format!("error: `{read}` is a property, so a change to what it gives would be lost");
        assert!(report.starts_with(&message), "{line}:\n{report}");
        assert_eq!(report.matches("error:").count(), 1, "{line}:\n{report}");
    }
}

/// Reading part of a property, calling a method that changes nothing and changing a named value
/// or a field stay as they were.
#[test]
fn a_named_value_of_a_property_can_be_changed() {
    assert_eq!(
        change(
            r"value = a.values
    value[0] = 5.0
    value.append(a.values[0] + a.grid.sum())
    grow(value)
    a.kept[0] = 2.0
    print(value, a.values.count(2.0), a.point.x, b.holder.kept, len(several))"
        ),
        ""
    );
}

/// A property is read-only: `@jd.setter` is reported at the decorator, and the setter as a
/// second definition of the property's name.
#[test]
fn a_setter_is_an_error() {
    let program = r"
class Time(Struct, Copy):
    jd1: f64
    jd2: f64

    @property
    def jd(self) -> f64:
        return self.jd1 + self.jd2

    @jd.setter
    def jd(self, value: f64):
        self.jd1 = value


def main():
    pass
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: a property is read-only
 --> main.byn:9:5
  |
9 |     @jd.setter
  |     ^^^^^^^^^^ no setters in this version
  = note: a property is computed from the struct's fields; assign those instead (decision 0083)

error: `jd` is defined twice in `Time`
  --> main.byn:10:9
   |
10 |     def jd(self, value: f64):
   |         ^^ defined again
  ::: main.byn:6:9
   |
 6 |     def jd(self) -> f64:
   |         -- first here
   = note: a property is read without parentheses, so its name has one definition for each receiver type (decisions 0083, 0086 and 0087)"
    );
}

/// A property with another parameter, and one without a return type.
#[test]
fn a_property_takes_self_and_says_what_it_gives() {
    let program = r"
class Time(Struct, Copy):
    jd1: f64

    @property
    def shifted(self, by: f64) -> f64:
        return self.jd1 + by

    @property
    def untyped(self):
        pass


def main():
    pass
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: the property `shifted` takes `self` and nothing else
 --> main.byn:5:9
  |
5 |     def shifted(self, by: f64) -> f64:
  |         ^^^^^^^ wrong parameters
  = note: it is read as `value.shifted`, with nothing to pass; a method that takes arguments is written without `@property`

error: the property `untyped` does not say what it gives
 --> main.byn:9:9
  |
9 |     def untyped(self):
  |         ^^^^^^^ no return type
  = note: declare it: `def untyped(self) -> f64:`"
    );
}

/// A property that changes `self` and one with a type parameter of its own; one of an embedded
/// struct read through the outer struct is built (roadmap 1.7.37).
#[test]
fn forms_not_built_yet_say_so() {
    let program = r"
class Time(Struct):
    jd1: f64

    @property
    def bump(self: InOut[Self]) -> f64:
        self.jd1 += 1.0
        return self.jd1

    @property
    def scaled[T: Number](self) -> f64:
        return self.jd1

    @property
    def double(self) -> f64:
        return 2.0 * self.jd1


class Stamp(Struct):
    when: Embed[Time]


def main():
    s = Stamp(Time(1.0))
    print(s.double, s.when.double)
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: a property that takes `self` as `InOut` or `Owned` is not built yet
 --> main.byn:5:9
  |
5 |     def bump(self: InOut[Self]) -> f64:
  |         ^^^^ not built yet
  = note: write it as a method, without `@property`, and call it

error: a property with type parameters of its own is not built yet
  --> main.byn:10:9
   |
10 |     def scaled[T: Number](self) -> f64:
   |         ^^^^^^ not built yet
   = note: write it as a method, without `@property`, and call it"
    );
}

/// Reading a property that raises (decision 0098) follows a call's rules: a function that neither
/// catches nor declares the error, one that declares another, and a `prange` body that lets it out
/// each get the error a call gets there.
#[test]
fn a_raising_property_must_be_handled_where_it_is_read() {
    let program = r#"
class Time(Struct):
    jd1: f64

    @property
    def checked(self) -> Raises[f64, ValueError]:
        if self.jd1 < 0.0:
            raise ValueError("negative")
        return self.jd1

    @property
    def twice(self) -> f64:
        return 2.0 * self.checked


def declared(t: Time) -> Raises[f64, ValueError]:
    return t.checked


def other(t: Time) -> Raises[f64, OSError]:
    return t.checked


def parallel(t: Time) -> Raises[f64, ValueError]:
    out = Array.zeros((4,), f64)
    for i in prange(4):
        out[i] = t.checked
    return out.sum()


def main():
    t = Time(1.0)
    print(t.checked)
    try:
        print(t.checked, declared(t))
    except ValueError:
        print("caught")
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: reading `checked` can fail with `ValueError`, which is not handled here
  --> main.byn:12:22
   |
12 |         return 2.0 * self.checked
   |                      ^^^^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[f64, ValueError]`

error: reading `checked` can fail with `ValueError`, which is not handled here
  --> main.byn:20:12
   |
20 |     return t.checked
   |            ^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[f64, OSError | ValueError]`

error: reading `checked` can fail with `ValueError`, which is not handled inside this parallel loop
  --> main.byn:26:18
   |
26 |         out[i] = t.checked
   |                  ^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:` inside the loop body: an error cannot leave a parallel loop

error: reading `checked` can fail with `ValueError`, which is not handled here
  --> main.byn:32:11
   |
32 |     print(t.checked)
   |           ^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, ValueError]`"
    );
}

/// On a trait's method and on a function outside a class, `@property` is an error.
#[test]
fn a_property_is_for_a_struct() {
    let program = r"
class Shape(Protocol):
    @property
    def area(self) -> f64: ...


@property
def loose() -> f64:
    return 1.0


def main():
    pass
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `@property` is for a method of a struct
 --> main.byn:6:1
  |
6 | @property
  | ^^^^^^^^^ not in a class
  = note: a function outside a class is called with parentheses

error: `@property` is for a method of a struct
 --> main.byn:3:9
  |
3 |     def area(self) -> f64: ...
  |         ^^^^ not a struct's method
  = note: a trait lists methods, and an enum has members only"
    );
}

/// A property runs a getter that reads its whole receiver, so it is no field of its own (roadmap
/// 1.9.1099, 1.9.1101 and 1.9.1102, Neon's issues #1514, #1516 and #1517). It overlaps a field
/// another call moves, in a dict key or a conditional argument, as a method call does, and a
/// parallel loop that writes a field's elements cannot read the property. Before, each was
/// taken for a field disjoint from the others, and the getter read freed memory or raced.
#[test]
fn a_property_reads_its_whole_receiver() {
    let program = r#"class Box(Struct):
    s: str
    items: list[list[int]]

    @property
    def key(self) -> str:
        return self.s.copy()

    @property
    def scan(self) -> int:
        return len(self.items[0])


def take_str(s: Owned[str]) -> int:
    return len(s)


def take_two(a: Owned[str], b: int):
    print(a, b)


def keyed(b: Box):
    d: dict[str, int] = {}
    d[b.key] = take_str(b.s.copy())
    print(len(d))


def stored(b: Owned[Box]):
    d: dict[str, int] = {}
    d[b.key] = take_str(b.s)


def chosen(b: Owned[Box], flag: bool):
    take_two(b.key if flag else "fallback", take_str(b.s))


def parallel(b: InOut[Box]):
    out = Array.zeros((4,), i64)
    for i in prange(4):
        if i < 2:
            out[i] = b.scan
        else:
            b.items[i] = [i]
    print(out.sum())


def main():
    b = Box("k_" + "0123456789", [[1], [2], [3], [4]])
    keyed(b)
"#;
    assert_eq!(
        check(program),
        "\
error: `b.s` is moved by a call in this statement and is also used in it
  --> main.byn:30:7
   |
30 |     d[b.key] = take_str(b.s)
   |       ^ `b` is used here
  ::: main.byn:30:16
   |
30 |     d[b.key] = take_str(b.s)
   |                ------------- this call moves `b.s`
   = note: the rest of the statement may see `b.s` before or after the call; compute one of them in a statement of its own: `value = take_str(b.s)`

error: `b.s` is moved by a call in this statement and is also used in it
  --> main.byn:34:14
   |
34 |     take_two(b.key if flag else \"fallback\", take_str(b.s))
   |              ^ `b` is used here
  ::: main.byn:34:45
   |
34 |     take_two(b.key if flag else \"fallback\", take_str(b.s))
   |                                             ------------- this call moves `b.s`
   = note: the rest of the statement may see `b.s` before or after the call; compute one of them in a statement of its own: `value = take_str(b.s)`

error: `b.items` is written element by element in this parallel loop, so the body cannot use it whole
  --> main.byn:41:22
   |
41 |             out[i] = b.scan
   |                      ^^^^^^ used whole here
  ::: main.byn:39:14
   |
39 |     for i in prange(4):
   |              --------- iterations run in parallel
   = note: use single elements at the loop variable's index, or use `range` for this loop"
    );
}

/// The value a `@cached_property` keeps belongs to its struct (decision 0125): it is lent,
/// never moved out or changed, and counts as the whole struct where a call or a loop changes a
/// field.
#[test]
fn a_kept_value_is_lent_and_never_changed() {
    let program = r#"
from functools import cached_property


class Box(Struct):
    data: list[str]

    @cached_property
    def loud(self) -> list[str]:
        return [x + "!" for x in self.data]


def change(xs: InOut[list[str]]) -> None:
    xs.append("")


def both(xs: InOut[list[str]], ys: list[str]) -> None:
    xs.append(ys[0].copy())


def main() -> None:
    box = Box(["a"])
    kept = box.loud
    change(box.loud)
    box.loud = ["x"]
    box.loud[0] = "x"
    both(box.data, box.loud)
    for x in box.loud:
        box.data.append(x.copy())
"#;
    assert_eq!(check(program.strip_prefix('\n').unwrap_or(program)), KEPT);
}

/// A `Copy` struct cannot keep a value, and a kept property that can raise is not built yet.
#[test]
fn a_kept_property_that_does_not_fit_is_an_error() {
    let program = r"
from functools import cached_property


class Bad(Struct, Copy):
    x: f64

    @cached_property
    def twice(self) -> f64:
        return self.x * 2.0


class Late(Struct):
    names: list[str]

    @cached_property
    def words(self) -> Raises[Array[str, 1], ValueError]:
        return Array(self.names)


@cached_property
def alone() -> int:
    return 1
";
    assert_eq!(check(program.strip_prefix('\n').unwrap_or(program)), UNFIT);
}

/// What [`a_kept_value_is_lent_and_never_changed`] reports.
const KEPT: &str = r#"error: the value a `@cached_property` keeps cannot be moved out of its struct
  --> main.byn:22:12
   |
22 |     kept = box.loud
   |            ^^^^^^^^ moved out here
   = note: take a copy instead: `kept = box.loud.copy()`

error: `box.loud` is a `@cached_property`, so it cannot be changed
  --> main.byn:23:12
   |
23 |     change(box.loud)
   |            ^^^^^^^^ changed here
   = note: change a copy, `box.loud.copy()`, or the fields it is computed from; it is then computed again

error: a property cannot be assigned
  --> main.byn:24:5
   |
24 |     box.loud = ["x"]
   |     ^^^^^^^^ computed at the first read
   = note: assign the fields it is computed from; a property has no setter

error: `box.loud` is a `@cached_property`, so it cannot be changed
  --> main.byn:25:5
   |
25 |     box.loud[0] = "x"
   |     ^^^^^^^^^^^ changed here
   = note: change a copy, `box.loud.copy()`, or the fields it is computed from; it is then computed again

error: `box.data` is changed by this call and also passed to it
  --> main.byn:26:20
   |
26 |     both(box.data, box.loud)
   |                    ^^^^^^^^ `box.loud` contains `box.data`
  ::: main.byn:26:10
   |
26 |     both(box.data, box.loud)
   |          -------- `box.data` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `box.loud.copy()`

error: `box.loud` cannot be changed while a loop goes over it
  --> main.byn:28:9
   |
28 |         box.data.append(x.copy())
   |         ^^^^^^^^ changed here
  ::: main.byn:27:14
   |
27 |     for x in box.loud:
   |              -------- the loop goes over `box.loud` here
   = note: loop over a copy instead: `for x in box.loud.copy():`"#;

/// What [`a_kept_property_that_does_not_fit_is_an_error`] reports.
const UNFIT: &str = r"error: `@cached_property` is for a method of a struct
  --> main.byn:20:1
   |
20 | @cached_property
   | ^^^^^^^^^^^^^^^^ not in a class
   = note: a function outside a class is called with parentheses

error: a `Copy` struct cannot have a `@cached_property`
 --> main.byn:8:9
  |
8 |     def twice(self) -> f64:
  |         ^^^^^ keeps a value
  = note: a `Copy` struct is copied by its bits, so two copies would own one kept value; use `@property`, or remove `Copy`

error: a `@cached_property` of this type is not built yet
  --> main.byn:16:9
   |
16 |     def words(self) -> Raises[Array[str, 1], ValueError]:
   |         ^^^^^ not built yet
   = note: write `@property`, which computes the value on every read";
