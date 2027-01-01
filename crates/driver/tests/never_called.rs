//! The warning for a special method that Python calls by itself and this language never does
//! (roadmap 1.9.2274, issue #3909), end to end: each program goes through the parser, the syntax
//! check, the resolver and the checker, and the rendered diagnostics are compared in full.

use driver::Session;

/// Checks a package of `files`, each a name and a text, and returns every diagnostic, rendered
/// and joined by blank lines. A text's first newline, which only lets a test start it on its own
/// line, is dropped.
fn check(files: &[(&str, &str)]) -> String {
    let mut session = Session::new();
    for (name, text) in files {
        if let Err(error) = session.add_file(*name, text.strip_prefix('\n').unwrap_or(text)) {
            return error.to_string();
        }
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The special methods that Python calls by itself and nothing here does.
const NEVER_CALLED: [&str; 41] = [
    "__post_init__",
    "__new__",
    "__getattr__",
    "__getattribute__",
    "__setattr__",
    "__delattr__",
    "__get__",
    "__set__",
    "__delete__",
    "__set_name__",
    "__hash__",
    "__copy__",
    "__deepcopy__",
    "__missing__",
    "__reversed__",
    "__init_subclass__",
    "__class_getitem__",
    "__round__",
    "__trunc__",
    "__floor__",
    "__ceil__",
    "__index__",
    "__complex__",
    "__bytes__",
    "__divmod__",
    "__rdivmod__",
    "__length_hint__",
    "__fspath__",
    "__dir__",
    "__sizeof__",
    "__reduce__",
    "__reduce_ex__",
    "__getstate__",
    "__setstate__",
    "__getnewargs__",
    "__getnewargs_ex__",
    "__await__",
    "__aiter__",
    "__anext__",
    "__aenter__",
    "__aexit__",
];

/// A class as a Python programmer writes it: `__post_init__` checks a value, `__setattr__` and
/// `__hash__` follow. Each is named with what to write instead, and `__eq__`, which works, is
/// not. An error type is a class like any other.
#[test]
fn a_method_that_only_python_calls_is_reported() {
    let program = r"
class Sample(Struct):
    mass: float

    def __post_init__(self) -> None:
        assert self.mass > 0.0

    def __setattr__(self: InOut[Self], name: str, value: float) -> None:
        print(name, value)

    def __eq__(self, other: Sample) -> bool:
        return self.mass == other.mass


class Lost(Exception):
    message: str

    def __hash__(self) -> int:
        return 1
";
    assert_eq!(
        check(&[("main.byn", program)]),
        r"warning: `__post_init__` is never called
 --> main.byn:4:9
  |
4 |     def __post_init__(self) -> None:
  |         ^^^^^^^^^^^^^ Python calls it by itself, Baryon does not
  = note: write `__init__`, which can check and compute: see `__init__` in the reference's page on structs

warning: `__setattr__` is never called
 --> main.byn:7:9
  |
7 |     def __setattr__(self: InOut[Self], name: str, value: float) -> None:
  |         ^^^^^^^^^^^ Python calls it by itself, Baryon does not
  = note: a field is set directly; write a method that checks the value and sets the field, and call it

warning: `__hash__` is never called
  --> main.byn:17:9
   |
17 |     def __hash__(self) -> int:
   |         ^^^^^^^^ Python calls it by itself, Baryon does not
   = note: a class cannot be the key of a dict or an element of a set yet; use a tuple of its fields, or a text, as the key"
    );
}

/// Every method of the list is reported in a struct, by its name.
#[test]
fn every_such_method_is_reported() {
    let methods: String = NEVER_CALLED
        .map(|name| format!("\n    def {name}(self) -> int:\n        return 1\n"))
        .concat();
    let program = format!("class Cell(Struct):\n    size: int\n{methods}");
    let report = check(&[("main.byn", &program)]);
    let reported: Vec<&str> = report
        .lines()
        .filter(|line| line.starts_with("warning: ") || line.starts_with("error: "))
        .collect();
    let expected = NEVER_CALLED.map(|name| format!("warning: `{name}` is never called"));
    assert_eq!(reported, expected);
}

/// An enum's methods are never called, so `__str__`, which works in a struct, is reported too. A
/// method with an ordinary name is not: a call of it is an error.
#[test]
fn a_special_method_of_an_enum_is_reported() {
    let program = r#"
class Phase(Enum):
    SOLID = 1
    LIQUID = 2

    def __str__(self) -> str:
        return "phase"

    def label(self) -> str:
        return "phase"
"#;
    assert_eq!(
        check(&[("main.byn", program)]),
        r"warning: `__str__` is never called
 --> main.byn:5:9
  |
5 |     def __str__(self) -> str:
  |         ^^^^^^^ the methods of an enum are never called
  = note: write a function that takes a member, `def label(phase: Phase) -> str`, and call it"
    );
}

/// A method that the program calls itself, here from another file, is not reported, and neither is
/// one that is called when its syntax stands, nor a name Python gives no meaning to.
#[test]
fn a_method_that_runs_is_not_reported() {
    let cells = r"
class Cell(Struct):
    size: int

    def __post_init__(self) -> None:
        print(self.size)

    def __len__(self) -> int:
        return self.size

    def __bool__(self) -> bool:
        return self.size > 0

    def __mine__(self) -> int:
        return self.size
";
    let main = r"
from cells import Cell


def main() -> None:
    cell = Cell(3)
    cell.__post_init__()
    print(len(cell), bool(cell))
";
    assert_eq!(check(&[("cells.byn", cells), ("main.byn", main)]), "");
}

/// A name that only ends like the method, or stands in a text, is no call of it.
#[test]
fn a_name_that_only_looks_like_a_call_is_none() {
    let program = r#"
class Cell(Struct):
    size: int
    my__hash__: int

    def __hash__(self) -> int:
        return self.my__hash__


def main() -> None:
    print(Cell(3, 4), "cell.__hash__")
"#;
    assert_eq!(
        check(&[("main.byn", program)]),
        r"warning: `__hash__` is never called
 --> main.byn:5:9
  |
5 |     def __hash__(self) -> int:
  |         ^^^^^^^^ Python calls it by itself, Baryon does not
  = note: a class cannot be the key of a dict or an element of a set yet; use a tuple of its fields, or a text, as the key"
    );
}
