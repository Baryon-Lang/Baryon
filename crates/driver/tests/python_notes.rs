//! The errors for lines that Python takes and Baryon does not, each tested by its full text: the
//! note shows what to write instead (roadmap 1.7.121.9).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline, which only lets a test start
/// it on its own line, is dropped.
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

/// A value used as a `bool` gets the test that Python's truth of it means.
#[test]
fn a_value_used_as_a_condition_shows_its_test() {
    let program = r#"
def show(names: list[str], count: int, mass: float, best: float | None):
    if names:
        print(1)
    while not names[0]:
        print(2)
    print(names[0] or "none", count and mass)
    if best:
        print(3)
    if not count:
        print(4)


def main():
    show(["a"], 1, 2.0, None)
"#;
    let expected = r#"
error: a condition must be a `bool`, found `list[str]`
 --> main.byn:2:8
  |
2 |     if names:
  |        ^^^^^ not a `bool`
  = note: write the test: `len(names) > 0`

error: `not` does not apply to `str`
 --> main.byn:4:11
  |
4 |     while not names[0]:
  |           ^^^^^^^^^^^^ no such operation
  = note: write the test: `len(names[0]) == 0`

error: `or` needs `bool` operands, found `str`
 --> main.byn:6:11
  |
6 |     print(names[0] or "none", count and mass)
  |           ^^^^^^^^ not a `bool`
  = note: write the test, `len(names[0]) > 0`, or choose a value: `names[0] if len(names[0]) > 0 else other`

error: `or` needs `bool` operands, found `str`
 --> main.byn:6:23
  |
6 |     print(names[0] or "none", count and mass)
  |                       ^^^^^^ not a `bool`
  = note: `and` and `or` take `bool`s and give a `bool`, never one of the values

error: `and` needs `bool` operands, found `i64`
 --> main.byn:6:31
  |
6 |     print(names[0] or "none", count and mass)
  |                               ^^^^^ not a `bool`
  = note: write the test: `count != 0`

error: `and` needs `bool` operands, found `f64`
 --> main.byn:6:41
  |
6 |     print(names[0] or "none", count and mass)
  |                                         ^^^^ not a `bool`
  = note: write the test: `mass != 0.0`

error: a condition must be a `bool`, found `f64 | None`
 --> main.byn:7:8
  |
7 |     if best:
  |        ^^^^ not a `bool`
  = note: write the test: `best is not None`

error: `not` does not apply to `i64`
 --> main.byn:9:8
  |
9 |     if not count:
  |        ^^^^^^^^^ no such operation
  = note: write the test: `count == 0`"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// A star in a call of a built-in, a list of several types, a keyword of `dict`, an attribute
/// that no class declares, and an argument for an error type with no fields.
#[test]
fn values_put_together_in_pythons_ways_show_another() {
    let program = r#"
class Dog(Struct):
    name: str


class Lost(Exception):
    pass


def main() -> Raises[None, Lost]:
    ends = [3, 6]
    print(list(range(*ends)))
    print(*ends)
    for column in zip(*[[1, 2], [3, 4]]):
        print(column)
    print([1, "a"], [1, 2.5], dict(sape=4139))
    rex = Dog("Rex")
    rex.age = 3
    print(type(rex), max(*ends))
    raise Lost("Rex")
"#;
    let expected = r#"
error: `range` cannot take the items of a value as its arguments
  --> main.byn:11:22
   |
11 |     print(list(range(*ends)))
   |                      ^^^^^ `*` is not supported here
   = note: pass each value: `range(ends[0], ends[1])`

error: `print` cannot take the items of a value as its arguments
  --> main.byn:12:11
   |
12 |     print(*ends)
   |           ^^^^^ `*` is not supported here
   = note: print the list itself, `print(xs)`, or its items on one line, `print(" ".join(str(x) for x in xs))`

error: `zip` cannot take the items of a value as its arguments
  --> main.byn:13:23
   |
13 |     for column in zip(*[[1, 2], [3, 4]]):
   |                       ^^^^^^^^^^^^^^^^^ `*` is not supported here
   = note: to turn rows into columns, write `[[row[i] for row in rows] for i in range(len(rows[0]))]`

error: list items must share one type, found `i64` and `str`
  --> main.byn:15:15
   |
15 |     print([1, "a"], [1, 2.5], dict(sape=4139))
   |               ^^^ a different type
   = note: a list holds values of one type; a tuple, `(1, "a")`, or a `Struct` holds different ones

error: list items must share one type, found `i64` and `f64`
  --> main.byn:15:25
   |
15 |     print([1, "a"], [1, 2.5], dict(sape=4139))
   |                         ^^^ a different type
   = note: write each number as the same type: `1.0` for `1`, and `f64(n)` for an integer `n`

error: `dict(...)` has no parameter `sape`
  --> main.byn:15:36
   |
15 |     print([1, "a"], [1, 2.5], dict(sape=4139))
   |                                    ^^^^ not a parameter
   = note: write the entries in a display: `{"sape": value}`

error: `Dog` has no field or method `age`
  --> main.byn:17:5
   |
17 |     rex.age = 3
   |     ^^^^^^^ not defined on this struct
   = note: a struct has the fields its class declares, and an assignment adds none: declare it in the class with its type, such as `count: i64 = 0`

error: `type` takes 0 arguments, found 1
  --> main.byn:18:11
   |
18 |     print(type(rex), max(*ends))
   |           ^^^^^^^^^ too many arguments
   = note: a variable's type is known when compiling, and never changes; `match` tells the members of a union apart

error: `max` cannot take the items of a value as its arguments
  --> main.byn:18:26
   |
18 |     print(type(rex), max(*ends))
   |                          ^^^^^ `*` is not supported here
   = note: give it the list or tuple itself, with no star: `max(xs)`

error: `Lost` takes 0 arguments, found 1
  --> main.byn:19:11
   |
19 |     raise Lost("Rex")
   |           ^^^^^^^^^^^ too many arguments
   = note: give the class a field for what it carries: write `message: str` in its body"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// Python's class variables, and `iter`.
#[test]
fn class_variables_and_iterators_show_another_way() {
    let program = r#"
class Dog(Struct):
    kind = "canine"
    name: str


class Cat(Struct):
    name: str
    kind: ClassVar[str] = "feline"


class Cow(Struct):
    name: str
    kind: Final = "bovine"


def main():
    print(iter("abc"))
"#;
    let expected = r#"
error: undefined name `ClassVar`
 --> main.byn:8:11
  |
8 |     kind: ClassVar[str] = "feline"
  |           ^^^^^^^^ not defined in this scope
  = note: a class has no variables of its own: a value every instance shares is a constant above the class, `KIND: Final = "star"`

error: undefined name `iter`
  --> main.byn:17:11
   |
17 |     print(iter("abc"))
   |           ^^^^ not defined in this scope
   = note: a `for` loop goes over a value, and a class with `__next__` gives its own values (reference, "Iterators")

error: a struct field needs a type, and no value
 --> main.byn:2:5
  |
2 |     kind = "canine"
  |     ^^^^^^^^^^^^^^^ not a field
  = note: declare a field with its type, `mass: f64`; a value every instance shares is a constant above the class, `KIND: Final = "star"`

error: `Final` is not a type
  --> main.byn:13:11
   |
13 |     kind: Final = "bovine"
   |           ^^^^^ expected a type
   = note: `Final` marks a constant at the top level of a module, outside every class and function: `N: Final = 64`"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// `@dataclass` names the base that does its job.
#[test]
fn a_dataclass_is_a_struct() {
    let program = r"
@dataclass
class Dog(Struct):
    name: str
";
    let expected = r"
error: `@dataclass` is not needed
 --> main.byn:1:1
  |
1 | @dataclass
  | ^^^^^^^^^^
  = note: a class with the base `Struct` is one already: `class Star(Struct):`

error: undefined name `dataclass`
 --> main.byn:1:2
  |
1 | @dataclass
  |  ^^^^^^^^^ not defined in this scope
  = note: a class with the base `Struct` is a dataclass, with no decorator";
    assert_eq!(check_one(program), expected.trim_start());
}

/// `Final` was the advice for any value, and then refused the value of a call.
#[test]
fn a_call_at_the_top_of_a_file_becomes_a_function() {
    let program = r#"
import re

WORD = re.compile("[a-z]+")
DAY = 24 * 60


def main():
    print(WORD.findall("ab"))
"#;
    let expected = r#"
error: module-level variables are not supported
 --> main.byn:3:1
  |
3 | WORD = re.compile("[a-z]+")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^ a variable at the top level of a module
  = note: a module-level variable is shared mutable state, which a parallel loop could race on
  = note: a `Final` constant cannot hold what this call gives: write a function `make_word()` that returns `re.compile("[a-z]+")`, and call it where `WORD` is used; in a loop, call it once before

error: module-level variables are not supported
 --> main.byn:4:1
  |
4 | DAY = 24 * 60
  | ^^^^^^^^^^^^^ a variable at the top level of a module
  = note: a module-level variable is shared mutable state, which a parallel loop could race on
  = note: mark a constant with `Final`: `DAY: Final = ...`
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// Names of `abc` and `dataclasses` that a program copied without its first lines uses.
#[test]
fn names_of_python_s_classes_show_what_stands_for_them() {
    let program = "
class Shape(ABC):
    def area(self) -> f64:
        raise NotImplementedError


class Cow(Struct):
    names: list[str] = field(default_factory=list)


def main():
    print(asdict(Cow()))
";
    let expected = r#"
error: undefined name `ABC`
 --> main.byn:1:13
  |
1 | class Shape(ABC):
  |             ^^^ not defined in this scope
  = note: a class with the base `Protocol` lists the methods other classes must have

error: undefined name `NotImplementedError`
 --> main.byn:3:15
  |
3 |         raise NotImplementedError
  |               ^^^^^^^^^^^^^^^^^^^ not defined in this scope
  = note: a method that other classes must write is a line of a `Protocol`, `def area(self) -> float: ...`, and needs no error (reference, "Generics and traits")

error: undefined name `field`
 --> main.byn:7:24
  |
7 |     names: list[str] = field(default_factory=list)
  |                        ^^^^^ not defined in this scope
  = note: a field's default is made anew for each value, so it needs no `default_factory`: `items: list[int] = []`

error: undefined name `asdict`
  --> main.byn:11:11
   |
11 |     print(asdict(Cow()))
   |           ^^^^^^ not defined in this scope
   = note: a class prints its fields, `print(star)`, and with the base `json.Record`, `json.dumps(star)` writes them as JSON
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// `or` chooses no value, and a test for `None` tells of a name, not of a field.
#[test]
fn a_field_that_may_be_none_gets_a_name_first() {
    let program = r#"
class Loan(Struct):
    back: i64 | None
    reader: str | None

    def show(self):
        print(self.back or 3)
        print(self.reader or "nobody")


def main():
    Loan(None, None).show()
"#;
    let expected = r#"
error: `or` needs `bool` operands, found `i64 | None`
 --> main.byn:6:15
  |
6 |         print(self.back or 3)
  |               ^^^^^^^^^ not a `bool`
  = note: write the test, `self.back is not None`, or choose a value: give it a name first, `found = self.back`, and choose: `found if found is not None else other`

error: `or` needs `bool` operands, found `i64`
 --> main.byn:6:28
  |
6 |         print(self.back or 3)
  |                            ^ not a `bool`
  = note: `and` and `or` take `bool`s and give a `bool`, never one of the values

error: `or` needs `bool` operands, found `str | None`
 --> main.byn:7:15
  |
7 |         print(self.reader or "nobody")
  |               ^^^^^^^^^^^ not a `bool`
  = note: write the test, `self.reader is not None`, or choose a value: read it where it is, with `match self.reader:`, `case None:` and `case value:`

error: `or` needs `bool` operands, found `str`
 --> main.byn:7:30
  |
7 |         print(self.reader or "nobody")
  |                              ^^^^^^^^ not a `bool`
  = note: `and` and `or` take `bool`s and give a `bool`, never one of the values
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}
