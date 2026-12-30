//! An import of a name its module does not have, reported where the import is written, whether or
//! not the program uses the name (roadmap 1.7.147). A name that builds unused today would stop the
//! program the day the import is checked, so each kind is pinned here: a standard module's, a
//! module of `AstroBaryon`'s and one of the program's own.

use driver::Session;

/// Checks a package of `(path, text)` files and returns every diagnostic, rendered and joined by
/// blank lines. A file that cannot be added returns the reason instead.
fn check(files: &[(&str, &str)]) -> String {
    let mut session = Session::new();
    for (path, text) in files {
        if let Err(error) = session.add_file(*path, *text) {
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

/// The errors of the program `import`, one line, followed by a `main` that uses nothing.
fn unused(import: &str) -> String {
    check(&[(
        "main.byn",
        &format!("{import}\n\n\ndef main():\n    print(1)\n"),
    )])
}

#[test]
fn a_misspelled_name_is_an_error_that_shows_the_nearest_one() {
    assert_eq!(
        unused("from math import sin, sqtr"),
        "error: module `math` has no `sqtr`\n --> main.byn:1:23\n  |\n1 | from math import sin, sqtr\n  \
         |                       ^^^^ not defined there\n  = note: did you mean `sqrt`?"
    );
}

/// The nearest name may be one a library file defines or re-exports, one the compiler builds in,
/// or a submodule.
#[test]
fn the_nearest_name_comes_from_every_place_a_name_can() {
    for (import, near) in [
        ("from astrobaryon.coordinates import SkyCord", "SkyCoord"),
        ("from astrobaryon.units import parsecs", "parsec"),
        ("from random import default_rgn", "default_rng"),
        ("from special import gama", "gamma"),
        ("from signal import window", "windows"),
        ("from os import pth", "path"),
        ("from sys import stdot", "stdout"),
        ("from subprocess import runn", "run"),
    ] {
        let found = unused(import);
        let note = format!("did you mean `{near}`?");
        assert!(
            found.starts_with("error: module `") && found.ends_with(&note),
            "{import}: {found}"
        );
    }
}

/// A name Python's module has and Baryon's does not yet says what to write instead, at the import.
#[test]
fn a_name_not_built_yet_keeps_its_own_note() {
    assert_eq!(
        unused("from optimize import fmin"),
        "error: `optimize.fmin` is not in Baryon yet\n --> main.byn:1:22\n  |\n1 | from optimize \
         import fmin\n  |                      ^^^^ not defined there\n  = note: write \
         `minimize(f, x0, method=\"Nelder-Mead\").x`"
    );
}

#[test]
fn a_name_like_no_other_lists_a_small_module() {
    assert_eq!(
        unused("from subprocess import PIPE"),
        "error: `subprocess.PIPE` is not in Baryon yet\n --> main.byn:1:24\n  |\n1 | from \
         subprocess import PIPE\n  |                        ^^^^ not defined there\n  = note: \
         `subprocess` has `CalledProcessError`, `CompletedProcess`, `check_call`, `check_output` and \
         `run`"
    );
    assert_eq!(
        unused("from math import nosuch"),
        "error: `math.nosuch` is not in Baryon yet\n --> main.byn:1:18\n  |\n1 | from math import \
         nosuch\n  |                  ^^^^^^ not defined there\n  = note: the language reference \
         lists what `math` has; the roadmap's Ideas table is the place to ask for more"
    );
}

/// The name is reported once, however the program goes on to use it: called, read, in a constant
/// or as a type, under its own name or another.
#[test]
fn the_uses_of_a_missing_name_are_not_reported_again() {
    let program = "from math import tua, sqtr as root\nfrom random import Philx\n\nTURN: Final = tua \
                   * 2.0\n\n\ndef draw(g: InOut[Philx]) -> f64:\n    return root(tua)\n\n\ndef \
                   main():\n    f = root\n    print(TURN, f(2.0))\n";
    let found = check(&[("main.byn", program)]);
    let errors: Vec<&str> = found
        .lines()
        .filter(|line| line.starts_with("error"))
        .collect();
    assert_eq!(
        errors,
        [
            "error: module `math` has no `tua`",
            "error: module `math` has no `sqtr`",
            "error: module `random` has no `Philx`",
        ],
        "{found}"
    );
}

/// `math.sqtr` after `import math` is no import of the name, so its use has the error.
#[test]
fn a_missing_member_of_an_imported_module_is_reported_where_it_is_used() {
    let program = "import math\n\n\ndef main():\n    print(math.sqtr(2.0))\n";
    assert_eq!(
        check(&[("main.byn", program)]),
        "error: `math.sqtr` is not in Baryon yet\n --> main.byn:5:11\n  |\n5 |     print(math.sqtr(2.0))\n  \
         |           ^^^^^^^^^^^^^^ not built\n  = note: the language reference lists what `math` has; \
         the roadmap's Ideas table is the place to ask for more"
    );
}

#[test]
fn an_import_inside_a_function_is_checked_too() {
    let program = "def main():\n    if True:\n        from math import sqtr\n    print(1)\n";
    assert_eq!(
        check(&[("main.byn", program)]),
        "error: module `math` has no `sqtr`\n --> main.byn:3:26\n  |\n3 |         from math import \
         sqtr\n  |                          ^^^^ not defined there\n  = note: did you mean `sqrt`?"
    );
}

/// The members that only the standard library's own files use are no part of the module.
#[test]
fn a_private_member_of_a_standard_module_cannot_be_imported() {
    assert_eq!(
        unused("from time import _local_offset"),
        "error: `_local_offset` is private to module `time`\n --> main.byn:1:18\n  |\n1 | from time \
         import _local_offset\n  |                  ^^^^^^^^^^^^^ private name\n  = note: a name \
         starting with `_` can only be used in its own module"
    );
}

/// Nor can a program call one through the module: it gets the error for a name that `sys` lacks.
#[test]
fn a_private_member_of_a_standard_module_cannot_be_called() {
    let program = "\
import sys


def twice(x: f64) -> f64:
    return 2.0 * x


def main():
    print(sys._from_library(twice))
";
    let found = check(&[("main.byn", program)]);
    assert!(
        found.starts_with("error: `sys._from_library` is not in Baryon yet\n --> main.byn:9:11\n"),
        "{found}"
    );
}

/// The program's own module shows its nearest public name too, and a missing name that one file
/// passes on to another is reported only in the first.
#[test]
fn a_module_of_the_program_shows_its_nearest_name() {
    let forces = "def step(x: f64) -> f64:\n    return x\n\n\ndef _stop():\n    pass\n";
    let program = "from forces import stpe\n\n\ndef main():\n    print(stpe(1.0))\n";
    assert_eq!(
        check(&[("forces.byn", forces), ("main.byn", program)]),
        "error: module `forces` has no `stpe`\n --> main.byn:1:20\n  |\n1 | from forces import \
         stpe\n  |                    ^^^^ not defined there\n  = note: did you mean `step`?"
    );
    let program = "from forces import sqtr\n\n\ndef main():\n    print(sqtr(4.0))\n";
    assert_eq!(
        check(&[
            ("forces.byn", "from math import sqtr\n"),
            ("main.byn", program)
        ]),
        "error: module `math` has no `sqtr`\n --> forces.byn:1:18\n  |\n1 | from math import sqtr\n  \
         |                  ^^^^ not defined there\n  = note: did you mean `sqrt`?"
    );
}
