//! Errors for a Python script brought over as it is: statements outside any function, parameters
//! without types, and functions that read the script's variables (roadmap 1.14.78).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. The
/// program's first newline is dropped.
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

/// The notes of the errors in `text`, in order.
fn notes(text: &str) -> Vec<String> {
    check_one(text)
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("= note: "))
        .map(str::to_owned)
        .collect()
}

/// A script gets one error for all its statements, at the first, which says to write
/// `def main():`. Its imports, functions and documentation are not part of it.
#[test]
fn a_script_is_told_about_main_once() {
    let program = r#"
"""One-dimensional diffusion."""
import math

nx = 41
dx = 2 / (nx - 1)


def area(radius: f64) -> f64:
    return math.pi * radius**2


a, b = 1, 2
for step in range(3):
    print(step)
"#;
    assert_eq!(
        check_one(program),
        r"error: a program's statements stand in a function
 --> main.byn:4:1
  |
4 | nx = 41
  | ^^^^^^^ the first statement outside a function
  = note: the program starts at its `main` function: write `def main():` above this line, and indent this line and every other statement that is not an import, a function or a class
  = note: a function sees only what it is given: pass it what `main` works out, and keep a constant that several functions read above them, as `LIMIT: Final = 10`"
    );
}

/// A file with `main`, and a file with nothing but values written out, is no script: each
/// variable is told about `Final`, and each other statement to move into `main`.
#[test]
fn a_module_is_not_taken_for_a_script() {
    for (program, expected) in [
        ("LIMIT = 10\nNAME = \"star\"\n", 2),
        (
            "LIMIT = 10\n\n\ndef main():\n    print(1)\n\n\nprint(2)\n",
            2,
        ),
    ] {
        let report = check_one(program);
        assert!(!report.contains("def main():"), "{report}");
        assert_eq!(report.matches("error:").count(), expected, "{report}");
        assert!(report.contains("`LIMIT: Final = ...`"), "{report}");
    }
    for program in [
        "x = Array.zeros(3)\n",
        "print(1)\n",
        "total = 0\nwhile total < 3:\n    total += 1\n",
        "size: int = len(\"ab\")\n",
    ] {
        let report = check_one(program);
        assert_eq!(report.matches("error:").count(), 1, "{report}");
        assert!(report.contains("write `def main():`"), "{report}");
    }
}

/// Only the file a program starts from is told about `main`: a module that computes its constants
/// hears what each becomes instead.
#[test]
fn a_module_that_computes_is_told_of_final() {
    let mut session = Session::new();
    for (name, text) in [
        (
            "main.byn",
            "from helper import ROOT\n\n\ndef main():\n    print(ROOT)\n",
        ),
        ("helper.byn", "from math import sqrt\n\nROOT = sqrt(2.0)\n"),
    ] {
        if let Err(error) = session.add_file(name, text) {
            panic!("{error}");
        }
    }
    let report: Vec<String> = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect();
    let report = report.join("\n\n");
    assert!(report.contains("--> helper.byn:3:1"), "{report}");
    assert!(
        report.contains("write a function `make_root()`"),
        "{report}"
    );
    assert!(!report.contains("def main():"), "{report}");
}

/// A number that `main` changes, in a loop too, is no constant.
#[test]
fn a_name_changed_in_a_loop_is_not_proposed_as_a_constant() {
    let program = r"
def rate() -> f64:
    return speed


def main():
    speed = 2.5
    for _ in range(3):
        speed += 1.0
    print(rate())
";
    assert_eq!(
        notes(program),
        [
            "`main` sets `speed`, and no other function sees it: add a parameter `speed` here, and \
             pass it in the call"
        ]
    );
}

/// The type a note proposes for a parameter comes from how the function uses it: the number of
/// indices of an array, the arguments of a function. A default value or a telling name decides
/// where the use says nothing more.
#[test]
fn a_parameter_is_proposed_the_type_it_is_used_as() {
    let program = r"
def step(u, k, grid, cube, slope, points, line, flag=None, size=3):
    v = u.copy()
    v[1:-1] = k * u[1:-1] + grid[0, 1:-1] + slope(k, 1.0)
    print(points.shape, cube[:, None, 0, 1], line[1:], flag[0], size)
    return v


def rate(f, text):
    return f() + len(text)
";
    let types: Vec<String> = notes(program)
        .iter()
        .filter_map(|note| note.strip_prefix("every parameter's type is written: "))
        .map(str::to_owned)
        .collect();
    assert_eq!(
        types,
        [
            "`u: Array[f64, 1]`",
            "`k: int`",
            "`grid: Array[f64, 2]`",
            "`cube: Array[f64, 3]`",
            "`slope: Callable[[f64, f64], f64]`",
            "`points: Array[f64, 1]`",
            "`line: str`",
            "`flag: f64 | None`",
            "`size: int`",
            "`f: Callable[[], f64]`",
            "`text: str`",
        ]
    );
}

/// A name that only `main` sets is explained where another function reads it: a number may be a
/// constant above the functions, and anything else is passed.
#[test]
fn a_name_of_main_read_elsewhere_is_explained() {
    let program = r"
def advance() -> f64:
    return speed * steps + rows + total + width


def main():
    speed = 2.5
    steps = len([1, 2])
    rows, columns = 2, 3
    total = 0
    total += 1
    print(advance(), columns)
";
    let pass = |name: &str| {
        format!(
            "`main` sets `{name}`, and no other function sees it: add a parameter `{name}` here, \
             and pass it in the call"
        )
    };
    assert_eq!(
        notes(program),
        [
            format!(
                "{}; or, for a constant, write `speed: Final = 2.5` above the functions, and not \
                 in `main`",
                pass("speed")
            ),
            pass("steps"),
            pass("rows"),
            pass("total"),
        ]
    );
    assert!(check_one(program).contains("undefined name `width`"));
}

/// A variable that starts as a whole number and is given a float later, as a loop's remainder
/// often is, is told to start as one.
#[test]
fn a_whole_start_is_written_as_a_float() {
    let program = r"
def main():
    change = 1
    while change > 0.25:
        change = change / 2
    print(change)
    count = 1
    count = 'one'
";
    assert_eq!(
        notes(program),
        [
            "`change` started as a whole number; start it as a float: `change = 1.0`",
            "a variable keeps one type for its whole scope; give this value a new name",
        ]
    );
}

/// Methods of `NumPy`'s arrays that are functions here, and the conjugate, which is a method here.
#[test]
fn a_method_that_is_a_function_is_named() {
    let program = r"
def main():
    a = Array([1.0, 2.0])
    m = Array.zeros((2, 2))
    print(a.repeat(2), a.searchsorted(1.5), m.trace(), m.diagonal(), a.conj())
    print(Array.conj(a), Array.conjugate(a))
";
    assert_eq!(
        notes(program),
        [
            "it is a function here: `Array.repeat(a, 2)`",
            "it is a function here: `Array.searchsorted(a, 0.5)`",
            "it is a function here: `Array.trace(m)`",
            "it is a function here, `diag`: `Array.diag(m)`",
            "only complex numbers have a conjugate that differs: leave the call out",
            "it is a method of an array of complex numbers: `z.conj()`",
            "it is a method of an array of complex numbers: `z.conj()`",
        ]
    );
}
