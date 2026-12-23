//! Checking structs that name `Fields` and functions that take a class (decision 0096, roadmap
//! 1.7.41), end to end: programs that misuse them go through the parser, the resolver and the
//! checker, and the rendered diagnostics are compared in full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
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

/// A field of a type `from_texts` cannot convert, a `bool` with no default, a second list
/// positional, a generic struct naming `Fields`, a program's own `type[S]` parameter, and a
/// class function the bound does not list: each reported once, where it is written, with no
/// error about the class functions the compiler then does not write.
#[test]
fn misused_options_structs_are_explained() {
    let program = r"
class Point(Struct):
    x: f64
    y: f64


class Window(Struct, Fields):
    center: Point
    quiet: bool
    images: list[str]
    masks: list[str]


class Grid[T](Struct, Fields):
    size: T


def load[S: Fields](kind: type[S]) -> int:
    return len(S.fields())


def count[S: Fields](example: S) -> int:
    return S.nothing()


def main():
    print(load(Window))
";
    assert_eq!(
        check_one(program),
        r"error: the field `center` has type `Point`, which `from_texts` cannot convert
 --> main.byn:7:13
  |
7 |     center: Point
  |             ^^^^^ not a built-in type
  = note: a struct that names `Fields` holds `str`, `bool`, integers, floats, and `T | None` or `list[T]` of one; other types come later (decision 0096)

error: a `bool` field read from the command line needs a default
 --> main.byn:8:5
  |
8 |     quiet: bool
  |     ^^^^^^^^^^^ no default
  = note: give it `= False` for a `--quiet` flag that turns it on, or `= True` for `--no-quiet` that turns it off

error: only one list field may be a positional argument
  --> main.byn:10:5
   |
10 |     masks: list[str]
   |     ^^^^^^^^^^^^^^^^ second list without a default
   = note: `images` already takes every value left over; give `masks` a default, such as `= []`, to make it an option `--masks`

error: a generic struct cannot name `Fields` yet
  --> main.byn:13:11
   |
13 | class Grid[T](Struct, Fields):
   |           ^^^ type parameters
   = note: give each field a built-in type, such as `f64` or `list[str]`

error: only a standard-library function may take a class yet
  --> main.byn:17:27
   |
17 | def load[S: Fields](kind: type[S]) -> int:
   |                           ^^^^^^^ a `type[...]` parameter
   = note: pass the class to a library function that takes one, such as `argparse.parse_args(Options)`

error: `S` has no class function `nothing`
  --> main.byn:22:14
   |
22 |     return S.nothing()
   |              ^^^^^^^ not a class function of the bound
   = note: through a type parameter, a class can be asked only for the class functions its bound `Fields` lists; a method needs a value: `value.nothing()`"
    );
}

/// A struct with its own `__init__` cannot name the standard `Fields`, and says so once; a
/// program's own trait of that name is an ordinary trait, `__init__` or not.
#[test]
fn fields_and_a_constructor() {
    let program = r"
class Options(Struct, Fields):
    size: int

    def __init__(self):
        self.size = 3
";
    assert_eq!(
        check_one(program),
        r"error: a struct with `__init__` cannot name `Fields` yet
 --> main.byn:4:9
  |
4 |     def __init__(self):
  |         ^^^^^^^^ its own constructor
  = note: `from_texts` builds the struct from its fields; leave `__init__` out"
    );
    let own = r"
class Fields(Protocol):
    def size(self) -> int: ...


class Options(Struct, Fields):
    width: int

    def __init__(self):
        self.width = 3

    def size(self) -> int:
        return self.width


def main():
    print(Options().size())
";
    assert_eq!(check_one(own), "");
}

/// Two option fields that would share a flag, and one named `help`, are reported at the field,
/// where Python's `add_argument` raises "conflicting option string". A positional argument has
/// no flag, so it may be named `help`.
#[test]
fn fields_that_share_a_flag() {
    let program = r"
class Options(Struct, Fields):
    clip: bool = True
    no_clip: bool = False
    help: str = 'none'


class Fine(Struct, Fields):
    help: str
    no_clip: str
    marks: str = 'x'
    clip: bool = True
    no_marks: bool = False
";
    assert_eq!(
        check_one(program),
        r"error: two fields are both the option `--no-clip`
 --> main.byn:3:5
  |
3 |     no_clip: bool = False
  |     ^^^^^^^^^^^^^^^^^^^^^ the flag `clip` already has
  = note: rename the field

error: an option field cannot be named `help`
 --> main.byn:4:5
  |
4 |     help: str = 'none'
  |     ^^^^^^^^^^^^^^^^^^ `--help` prints the tool's help
  = note: rename the field"
    );
}
