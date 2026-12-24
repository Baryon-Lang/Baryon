//! `argparse`'s parser and help (roadmap 1.13.27, decision 0096), built and run: command lines
//! read against a parser with an option of each kind and two positional arguments, and help
//! screens, compared with Python 3.13.18's `argparse` given the same arguments. The engine was
//! also compared with Python on 20,000 random command lines from the strings below and others,
//! and on 3,000 random help screens at widths from 30 to 200 columns, and agreed on every one,
//! but for values Baryon's `int` and `float` read differently: digits outside ASCII, which
//! Python reads, and integers past `i64`. The expected parse lines were printed by this script:
//!
//! ```text
//! import argparse, sys
//! class Stop(Exception): pass
//! class P(argparse.ArgumentParser):
//!     def error(self, message): raise Stop("error: " + message)
//!     def print_help(self, file=None): raise Stop("HELP")
//! def check(name):
//!     conv = {"f64": float, "int": int}[name]
//!     def f(text):
//!         conv(text); return text
//!     f.__name__ = name
//!     return f
//! p = P(prog="tool", argument_default=argparse.SUPPRESS)
//! p.add_argument("--radius", type=check("f64"))
//! p.add_argument("--verbose", action="store_const", const="True")
//! p.add_argument("--rate", type=check("int"))
//! p.add_argument("--names", nargs="*")
//! p.add_argument("image")
//! p.add_argument("masks", nargs="+")
//! for texts in CASES:
//!     try:
//!         ns = vars(p.parse_args(texts))
//!         out = ""
//!         for k in ["radius", "verbose", "rate", "names", "image", "masks"]:
//!             if k in ns:
//!                 v = ns[k]
//!                 out += k + "=" + ("|".join(v) if isinstance(v, list) else v) + ";"
//!         print(out)
//!     except Stop as e:
//!         print(e)
//! ```
//!
//! The help screen is Python's for the same arguments with `COLUMNS=40`, one each of a
//! positional list, a long option, a `--no-` flag and a list option. Then a tool built on
//! `command_line` is run as a shell runs it, for its help, its errors and their exit statuses.

use super::{Scratch, baryon_build, package, program_command, stderr};
use std::io;
use std::path::PathBuf;
use std::process::Command;

/// The engine's files, which the standard library holds and each test package carries as its
/// own modules, as the internal files of a module not yet public are tested.
const ENGINE: [(&str, &str); 5] = [
    (
        "argparse_arguments.byn",
        include_str!("../../library/argparse_arguments.byn"),
    ),
    (
        "argparse_command.byn",
        include_str!("../../library/argparse_command.byn"),
    ),
    (
        "argparse_help.byn",
        include_str!("../../library/argparse_help.byn"),
    ),
    (
        "argparse_parse.byn",
        include_str!("../../library/argparse_parse.byn"),
    ),
    (
        "argparse_text.byn",
        include_str!("../../library/argparse_text.byn"),
    ),
];

/// Builds `program` as the package `name`, beside the engine's files; the package's directory,
/// removed when it is dropped, and the executable's path.
///
/// # Errors
///
/// Fails when the package cannot be written or built.
fn build(name: &str, program: &str) -> io::Result<(Scratch, PathBuf)> {
    let mut files = vec![("main.byn", program)];
    files.extend(ENGINE);
    let directory = package(name, &files)?;
    let (output, executable) = baryon_build(&directory.0)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Ok((directory, executable))
}

/// Builds and runs `program`, and checks that it prints `expected` and nothing else.
///
/// # Errors
///
/// Fails when the package cannot be written, built or run.
fn prints(name: &str, program: &str, expected: &str) -> io::Result<()> {
    let (_directory, executable) = build(name, program)?;
    let ran = program_command(&executable).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    assert_eq!(ran.status.code(), Some(0));
    Ok(())
}

/// The parser of the script above, and its command lines.
const CASES: &str = r#"from argparse_arguments import Argument, Count, help_argument
from argparse_parse import parse


def arguments() -> list[Argument]:
    return [
        help_argument(),
        Argument("radius", "--radius", "", "RADIUS", "", Count.ONE, False, "", "f64"),
        Argument("verbose", "--verbose", "", "", "", Count.FLAG, False, "True", "bool"),
        Argument("rate", "--rate", "", "RATE", "", Count.ONE, False, "", "int"),
        Argument("names", "--names", "", "NAMES", "", Count.ANY, False, "", "str"),
        Argument("image", "", "", "image", "", Count.ONE, True, "", "str"),
        Argument("masks", "", "", "masks", "", Count.ONE_OR_MORE, True, "", "str"),
    ]


def run(texts: list[str]):
    try:
        parsed = parse(arguments(), texts)
        if parsed.help:
            print("HELP")
            return
        text = ""
        for argument in arguments():
            if argument.dest in parsed.values:
                text += argument.dest + "=" + "|".join(parsed.values[argument.dest]) + ";"
        print(text)
    except ValueError as error:
        print("error: " + error.message)


def main():
    none: list[str] = []
    cases = [
        none,
        ["img", "m1"],
        ["img", "m1", "m2", "--radius", "2.5"],
        ["--radius", "2.5", "img", "m1"],
        ["img", "--verbose", "m1", "m2"],
        ["--rad", "1", "img", "m"],
        ["--ra", "1", "img", "m"],
        ["--r=1", "img", "m"],
        ["--radius=-3", "img", "m"],
        ["--radius", "-3", "img", "m"],
        ["--radius", "-.5", "img", "m"],
        ["--radius", "-3.", "img", "m"],
        ["--radius", "-x", "img", "m"],
        ["img", "m", "--radius"],
        ["img", "m", "--radius", "abc"],
        ["img", "m", "--rate", "2.5"],
        ["img", "m", "--rate", " 7 "],
        ["img", "m", "--rate", "1_000"],
        ["img", "m", "--radius", "1e3"],
        ["img", "m", "--radius", "inf"],
        ["--verbose=1", "img", "m"],
        ["--verbose=", "img", "m"],
        ["img", "m", "--names"],
        ["img", "m", "--names", "a", "b"],
        ["--names", "a", "b", "img", "m"],
        ["--names", "a", "--", "img", "m"],
        ["--", "-img", "-m"],
        ["img", "--", "--verbose"],
        ["img", "m", "-x"],
        ["img", "m", "--unknown", "z"],
        ["img", "m", "-", "a b"],
        ["img", "m", "--radius", "abc", "-h"],
        ["-h", "--radius", "abc"],
        ["img", "-hv"],
        ["-h=1"],
        ["-hx"],
        ["--he"],
        ["--=x"],
        ["img", "m", "--rate=x", "--rad"],
        ["img"],
        ["--verbose"],
    ]
    for texts in cases:
        run(texts)
"#;

/// Each command line reads as Python reads it: options before, between and after positional
/// arguments, prefixes and their ambiguity, `--name=value`, negative numbers, `--`, and each
/// of Python's errors in the order Python finds them.
#[test]
fn command_lines_read_as_python_reads_them() {
    prints(
        "argparse-command-lines",
        CASES,
        "error: the following arguments are required: image, masks\n\
image=img;masks=m1;\n\
radius=2.5;image=img;masks=m1|m2;\n\
radius=2.5;image=img;masks=m1;\n\
verbose=True;image=img;masks=m1|m2;\n\
radius=1;image=img;masks=m;\n\
error: ambiguous option: --ra could match --radius, --rate\n\
error: ambiguous option: --r=1 could match --radius, --rate\n\
radius=-3;image=img;masks=m;\n\
radius=-3;image=img;masks=m;\n\
radius=-.5;image=img;masks=m;\n\
error: argument --radius: expected one argument\n\
error: argument --radius: expected one argument\n\
error: argument --radius: expected one argument\n\
error: argument --radius: invalid f64 value: 'abc'\n\
error: argument --rate: invalid int value: '2.5'\n\
rate= 7 ;image=img;masks=m;\n\
rate=1_000;image=img;masks=m;\n\
radius=1e3;image=img;masks=m;\n\
radius=inf;image=img;masks=m;\n\
error: argument --verbose: ignored explicit argument '1'\n\
error: argument --verbose: ignored explicit argument ''\n\
names=;image=img;masks=m;\n\
names=a|b;image=img;masks=m;\n\
error: the following arguments are required: image, masks\n\
names=a;image=img;masks=m;\n\
image=-img;masks=-m;\n\
image=img;masks=--verbose;\n\
error: unrecognized arguments: -x\n\
error: unrecognized arguments: --unknown z\n\
image=img;masks=m|-|a b;\n\
error: argument --radius: invalid f64 value: 'abc'\n\
HELP\n\
HELP\n\
error: argument -h/--help: ignored explicit argument '1'\n\
HELP\n\
HELP\n\
error: ambiguous option: --=x could match --help, --radius, --verbose, --rate, --names\n\
error: argument --rate: invalid int value: 'x'\n\
error: the following arguments are required: masks\n\
error: the following arguments are required: image, masks\n\
",
    )
    .unwrap();
}

/// A help screen at 40 columns: the usage wrapped below a long program name, the description
/// folded and refilled, and an invocation too wide for its column, with its help below it.
const HELP: &str = r#"from argparse_arguments import Argument, Count, help_argument
from argparse_help import format_help


def main():
    arguments = [
        help_argument(),
        Argument("images", "", "", "images", "The FITS files to measure.", Count.ONE_OR_MORE,
                 True, "", "str"),
        Argument("background_box_size", "--background-box-size", "", "BACKGROUND_BOX_SIZE",
                 "Side of each background box, in pixels.", Count.ONE, False, "", "str"),
        Argument("verbose", "--no-verbose", "", "", "Print nothing.", Count.FLAG, False,
                 "False", "bool"),
        Argument("masks", "--masks", "", "MASKS", "", Count.ANY, False, "", "str"),
    ]
    description = "Measure every source in a well-known  FITS image\n  and write a catalog."
    print(format_help("photometry-catalog-builder", description, arguments, 38), end="")
"#;

/// Python's help screen for the arguments of [`HELP`].
const HELP_SCREEN: &str = r"usage: photometry-catalog-builder
       [-h]
       [--background-box-size BACKGROUND_BOX_SIZE]
       [--no-verbose]
       [--masks [MASKS ...]]
       images [images ...]

Measure every source in a well-known
FITS image and write a catalog.

positional arguments:
  images          The FITS files to
                  measure.

options:
  -h, --help      show this help
                  message and exit
  --background-box-size BACKGROUND_BOX_SIZE
                  Side of each
                  background box, in
                  pixels.
  --no-verbose    Print nothing.
  --masks [MASKS ...]
";

/// The help screen is Python's, line for line.
#[test]
fn help_is_laid_out_as_python_lays_it_out() {
    prints("argparse-help", HELP, HELP_SCREEN).unwrap();
}

/// A tool that reads its command line with `command_line`.
const TOOL: &str = r#"from argparse_arguments import Argument, Count, help_argument
from argparse_command import command_line


def main():
    arguments = [
        help_argument(),
        Argument("image", "", "", "image", "The FITS file to measure.", Count.ONE, True, "",
                 "str"),
        Argument("radius", "--radius", "", "RADIUS", "Aperture radius in pixels.", Count.ONE,
                 False, "", "f64"),
        Argument("verbose", "--verbose", "", "", "Print each source as it is measured.",
                 Count.FLAG, False, "True", "bool"),
    ]
    print(command_line("Aperture photometry on a FITS image.", arguments))
"#;

/// A list given to `parse_args` is read in place of the command line, one options struct for each
/// command, and the list can be used after; without one, `sys.argv` is read, here empty.
#[test]
fn a_given_list_is_read_in_place_of_the_command_line() {
    const COMMANDS: &str = r#"
import argparse


class Add(Struct, Fields):
    title: str
    priority: str = "normal"


class Done(Struct, Fields):
    ids: list[int]


class All(Struct, Fields):
    radius: f64 = 3.0


def main():
    words = "Water --priority high".split()
    task = argparse.parse_args(Add, words)
    print(task.title, task.priority, words)
    print(argparse.parse_args(Done, ["1", "3"]).ids)
    print(argparse.parse_args(options=All, args=["--radius", "2"]).radius)
    print(argparse.parse_args(All, []).radius, argparse.parse_args(All, None).radius)
    print(argparse.parse_args(All).radius)
"#;
    let (_directory, program) = build("argparse-given", COMMANDS).unwrap();
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "Water high ['Water', '--priority', 'high']\n[1, 3]\n2.0\n3.0 3.0\n3.0\n"
    );
}

/// The tool's usage line, as its help and its errors start.
const USAGE: &str = "usage: tool [-h] [--radius RADIUS] [--verbose] image\n";

/// The tool runs with what its command line gives, prints its help to standard output with
/// status 0, and reports an error to standard error with its usage and status 2, as a Python
/// tool does. `COLUMNS` is set, so the layout does not depend on the terminal the tests run in.
#[test]
fn a_tool_prints_help_and_errors_as_a_python_tool_does() {
    let (directory, program) = build("argparse-tool", TOOL).unwrap();
    let tool = directory.0.join("tool");
    std::fs::rename(&program, &tool).unwrap();
    let run = |arguments: &[&str]| {
        Command::new(&tool)
            .args(arguments)
            .env("COLUMNS", "80")
            .output()
            .unwrap()
    };

    let ran = run(&["m31.fits", "--radius", "2.5", "--verbose"]);
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "{'image': ['m31.fits'], 'radius': ['2.5'], 'verbose': ['True']}\n"
    );
    assert_eq!((stderr(&ran).as_str(), ran.status.code()), ("", Some(0)));

    let helped = run(&["--help"]);
    let help = [
        USAGE,
        "\nAperture photometry on a FITS image.\n",
        "\npositional arguments:\n",
        "  image            The FITS file to measure.\n",
        "\noptions:\n",
        "  -h, --help       show this help message and exit\n",
        "  --radius RADIUS  Aperture radius in pixels.\n",
        "  --verbose        Print each source as it is measured.\n",
    ]
    .concat();
    assert_eq!(String::from_utf8_lossy(&helped.stdout), help);
    assert_eq!(
        (stderr(&helped).as_str(), helped.status.code()),
        ("", Some(0))
    );

    for (arguments, message) in [
        (
            &["--radius", "abc"][..],
            "argument --radius: invalid f64 value: 'abc'",
        ),
        (&[][..], "the following arguments are required: image"),
        (&["a", "b"][..], "unrecognized arguments: b"),
    ] {
        let failed = run(arguments);
        assert_eq!(String::from_utf8_lossy(&failed.stdout), "");
        assert_eq!(stderr(&failed), format!("{USAGE}tool: error: {message}\n"));
        assert_eq!(failed.status.code(), Some(2));
    }
}
