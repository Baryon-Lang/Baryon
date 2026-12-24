//! The notes under errors about names a Python programmer expects: modules, built-ins and
//! module functions that Baryon has under another name or does another way (roadmap 1.7.89).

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

/// The first lines of a data program say where each module's work is done here. A `from` line
/// that asks a missing module for two names is one error, not two.
#[test]
fn a_python_module_says_what_to_use_instead() {
    let program = r"
import pandas as pd
from numpy import array, linspace
from astropy.table import Table
";
    let expected = r#"
error: no module named `pandas`
 --> main.byn:1:18
  |
1 | import pandas as pd
  |                  ^^ no such module
  = note: `DataFrame` is built in, with no import: `DataFrame.read_csv(path)` for `pd.read_csv(path)` (guide, "A worked analysis with DataFrame")

error: no module named `numpy`
 --> main.byn:2:6
  |
2 | from numpy import array, linspace
  |      ^^^^^ no such module
  = note: arrays are built in, with no import: `Array([1.0, 2.0])` for `np.array([1.0, 2.0])`, and `sin` and the like come from `math` (guide, "Coming from NumPy")

error: no module named `astropy.table`
 --> main.byn:3:6
  |
3 | from astropy.table import Table
  |      ^^^^^^^^^^^^^ no such module
  = note: the module is `astrobaryon.table` here"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// A Python built-in Baryon does without says what does its job.
#[test]
fn a_python_built_in_says_what_to_write() {
    let program = r"
def main():
    try:
        print(1)
    except FileNotFoundError:
        print(format(2))
";
    let expected = r#"
error: undefined name `FileNotFoundError`
 --> main.byn:4:12
  |
4 |     except FileNotFoundError:
  |            ^^^^^^^^^^^^^^^^^ not defined in this scope
  = note: catch `OSError` and look at its kind: `except OSError as error:`, then `if error.kind == ErrorKind.FILE_NOT_FOUND:`, after `from os import ErrorKind`

error: undefined name `format`
 --> main.byn:5:15
  |
5 |         print(format(2))
  |               ^^^^^^ not defined in this scope
  = note: write it in an f-string: `f"{value:.2f}"`"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// `random.random()` and pyplot's functions on the current axes say how the same is written.
#[test]
fn a_module_function_done_another_way_says_which() {
    let program = r#"
import byplot as plt
import random


def main():
    print(random.random())
    plt.xlabel("time")
"#;
    let expected = r#"
error: `random.random` is not in Baryon yet
 --> main.byn:6:11
  |
6 |     print(random.random())
  |           ^^^^^^^^^^^^^^^ not built
  = note: every random number comes from a generator you make with its seed: `from random import Philox`, `rng = Philox(42)`, then `rng.uniform()` is the next number from 0 up to 1

error: `byplot.xlabel` is not in Baryon yet
 --> main.byn:7:5
  |
7 |     plt.xlabel("time")
  |     ^^^^^^^^^^^^^^^^^^ not built
  = note: write it on the axes: `ax = plt.axes()`, then `ax.set_xlabel(...)`"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// The programs the notes describe pass the check, so the advice can be followed.
#[test]
fn the_advice_passes_the_check() {
    let program = r#"
import byplot as plt
from os import ErrorKind
from random import Philox


def main() -> Raises[None, OSError | ValueError]:
    rng = Philox(42)
    ax = plt.axes()
    ax.plot(Array([1.0, 2.0]), Array([rng.uniform(), rng.uniform()]))
    ax.set_xlabel("time")
    try:
        with open("notes.txt") as file:
            print(file.read())
    except OSError as error:
        if error.kind == ErrorKind.FILE_NOT_FOUND:
            print("missing")
    ax.savefig("plot.png")
"#;
    assert_eq!(check_one(program), "");
}

/// Python's last lines are accepted in the one shape that does what a program does anyway, and
/// only at the end of the file (roadmap 1.7.121.5).
#[test]
fn a_file_may_end_by_calling_main() {
    let main = "def main():\n    print(1)\n\n\n";
    for last in [
        "if __name__ == \"__main__\":\n    main()\n",
        "if __name__ == '__main__': main()  # start\n",
    ] {
        assert_eq!(check_one(&format!("{main}{last}")), "", "{last}");
    }
    for other in [
        "if __name__ == \"__main__\":\n    print(2)\n",
        "if __name__ == \"__main__\":\n    main()\n    main()\n",
        "if __name__ == \"__main__\":\n    main()\nelse:\n    main()\n",
        "if __name__ == \"__main__\":\n    main(1)\n",
        "if __name__ != \"__main__\":\n    main()\n",
        "if __name__ == \"main\":\n    main()\n",
        "if __name__ == \"__main__\":\n    main()\n\n\nLIMIT: Final = 1\n",
    ] {
        let report = check_one(&format!("{main}{other}"));
        assert!(
            report.contains("only definitions may be at the top level of a module"),
            "{other}: {report}"
        );
    }
    let program = r#"
import sys


def main() -> int:
    return 1


if __name__ == "__main__":
    sys.exit(main())
"#;
    let expected = r#"
error: only definitions may be at the top level of a module
 --> main.byn:8:1
  |
8 | if __name__ == "__main__":
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^ this is code that would run when the module loads
  = note: a module holds only imports, `Final` constants, type aliases, functions and classes; the program starts at its `main` function
  = note: move this into `main` or another function

error: undefined name `__name__`
 --> main.byn:8:4
  |
8 | if __name__ == "__main__":
  |    ^^^^^^^^ not defined in this scope
  = note: a program always starts at `main`, so nothing needs to ask: `if __name__ == "__main__": main()` is accepted as a file's last lines, in only that shape. Put other code in `main`, which ends with `sys.exit(status)` to give a status"#;
    assert_eq!(check_one(program), expected.trim_start());
}
