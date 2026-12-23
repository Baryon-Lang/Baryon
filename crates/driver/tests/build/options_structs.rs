//! Options structs built and run (decision 0096, roadmap 1.7.41 and 1.13.27): a struct that
//! names `Fields` lists its fields, documents itself and is built from texts by the class
//! functions the compiler writes for it, and `argparse.parse_args` fills one from a tool's
//! command line with the help and errors Python 3.13.18's `argparse` gives the same tool.
//!
//! The Python tool the help screen was printed by declares each argument as Typer's rule makes
//! it from the struct below:
//!
//! ```text
//! p = argparse.ArgumentParser(prog="tool", description="Aperture photometry of one image.")
//! p.add_argument("image", help="The FITS file to measure.")
//! p.add_argument("masks", nargs="+", help="Mask files.")
//! p.add_argument("--radius", type=float, default=3.0, help="The aperture radius, in pixels.")
//! p.add_argument("--max-iter", type=int, default=10)
//! p.add_argument("--limit", type=int)
//! p.add_argument("--verbose", action="store_true", help="Print each source as it is measured.")
//! p.add_argument("--no-clip", dest="clip", action="store_false")
//! p.add_argument("--level", type=int, default=1)
//! p.add_argument("--names", nargs="*", default=["a"])
//! ```

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// What the program of the test below prints.
const TEXTS: &str = r"Aperture photometry of one image.
image str The FITS file to measure. None
masks list[str]  None
radius f64 The aperture radius, in pixels. 3.0
limit int | None  None
verbose bool  False
level u8  1
m31.fits [] 3.0 None
False 1
m31.fits ['a', 'b'] 2.5 7
True 255
ValueError: image: no value given
ValueError: image: 2 values given for one
ValueError: radius: invalid f64 value: 'abc'
ValueError: verbose: invalid bool value: 'yes'
ValueError: level: invalid u8 value: '256'
ValueError: level: invalid u8 value: '-1'
";

/// A struct naming `Fields`, its fields listed with their types, docstrings and defaults, and
/// built from texts: with its defaults, with every field given, and each way a text is refused.
#[test]
fn an_options_struct_lists_its_fields_and_is_built_from_texts() {
    prints(
        "fields-from-texts",
        r#"class Options(Struct, Fields):
    """Aperture photometry of one image."""

    image: str
    """The FITS file to measure."""
    masks: list[str]
    radius: f64 = 3.0
    """The aperture radius, in pixels."""
    limit: int | None = None
    verbose: bool = False
    level: u8 = 1


def show(values: dict[str, list[str]]):
    try:
        options = Options.from_texts(values)
        print(options.image, options.masks, options.radius, options.limit)
        print(options.verbose, options.level)
    except ValueError as error:
        print("ValueError:", error.message)


def main():
    print(Options.docstring())
    for field in Options.fields():
        print(field.name, field.type, field.doc, field.default)
    show({"image": ["m31.fits"], "masks": []})
    show({
        "image": ["m31.fits"], "masks": ["a", "b"], "radius": ["2.5"], "limit": ["7"],
        "verbose": ["True"], "level": ["255"],
    })
    show({"masks": ["a"]})
    show({"image": ["a", "b"], "masks": ["a"]})
    show({"image": ["a"], "masks": ["a"], "radius": ["abc"]})
    show({"image": ["a"], "masks": ["a"], "verbose": ["yes"]})
    show({"image": ["a"], "masks": ["a"], "level": ["256"]})
    show({"image": ["a"], "masks": ["a"], "level": ["-1"]})
"#,
        TEXTS,
    )
    .unwrap();
}

/// The tool whose command line `parse_args` reads.
const TOOL: &str = r#"import argparse


class Options(Struct, Fields):
    """Aperture photometry of one image."""

    image: str
    """The FITS file to measure."""
    masks: list[str]
    """Mask files."""
    radius: f64 = 3.0
    """The aperture radius, in pixels."""
    max_iter: int = 10
    limit: int | None = None
    verbose: bool = False
    """Print each source as it is measured."""
    clip: bool = True
    level: u8 = 1
    names: list[str] = ["a"]


def main():
    options = argparse.parse_args(Options)
    print(options.image, options.masks, options.radius, options.max_iter, options.limit)
    print(options.verbose, options.clip, options.level, options.names)
"#;

/// The tool's help screen, as Python prints it for the same arguments at 80 columns.
const HELP: &str = r"usage: tool [-h] [--radius RADIUS] [--max-iter MAX_ITER] [--limit LIMIT]
            [--verbose] [--no-clip] [--level LEVEL] [--names [NAMES ...]]
            image masks [masks ...]

Aperture photometry of one image.

positional arguments:
  image                The FITS file to measure.
  masks                Mask files.

options:
  -h, --help           show this help message and exit
  --radius RADIUS      The aperture radius, in pixels.
  --max-iter MAX_ITER
  --limit LIMIT
  --verbose            Print each source as it is measured.
  --no-clip
  --level LEVEL
  --names [NAMES ...]
";

/// The tool's usage line, which every error starts with.
const USAGE: &str = r"usage: tool [-h] [--radius RADIUS] [--max-iter MAX_ITER] [--limit LIMIT]
            [--verbose] [--no-clip] [--level LEVEL] [--names [NAMES ...]]
            image masks [masks ...]
";

/// `parse_args` fills the struct from the command line, prints Python's help with status 0,
/// and reports a mistake, the parser's or `from_texts`'s, as Python does, with status 2.
#[test]
fn parse_args_reads_a_tool_s_command_line_as_python_does() {
    let directory = package("parse-args", &[("main.byn", TOOL)]).unwrap();
    let (output, program) = baryon_build(&directory.0).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let tool = directory.0.join("tool");
    std::fs::rename(&program, &tool).unwrap();
    let run = |arguments: &[&str]| {
        Command::new(&tool)
            .args(arguments)
            .env("COLUMNS", "80")
            .output()
            .unwrap()
    };

    for (arguments, expected) in [
        (
            &["m31.fits", "m1"][..],
            "m31.fits ['m1'] 3.0 10 None\nFalse True 1 ['a']\n",
        ),
        (
            &[
                "m31.fits",
                "m1",
                "m2",
                "--radius",
                "2.5",
                "--max-iter",
                "3",
                "--limit",
                "7",
                "--verbose",
                "--no-clip",
                "--level",
                "9",
                "--names",
                "x",
                "y",
            ][..],
            "m31.fits ['m1', 'm2'] 2.5 3 7\nTrue False 9 ['x', 'y']\n",
        ),
    ] {
        let ran = run(arguments);
        assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
        assert_eq!((stderr(&ran).as_str(), ran.status.code()), ("", Some(0)));
    }

    let helped = run(&["--help"]);
    assert_eq!(String::from_utf8_lossy(&helped.stdout), HELP);
    assert_eq!(
        (stderr(&helped).as_str(), helped.status.code()),
        ("", Some(0))
    );

    for (arguments, message) in [
        (
            &["m31.fits"][..],
            "the following arguments are required: masks",
        ),
        (
            &["m31.fits", "m1", "--radius", "abc"][..],
            "argument --radius: invalid f64 value: 'abc'",
        ),
        (
            &["m31.fits", "m1", "--level", "300"][..],
            "argument --level: invalid u8 value: '300'",
        ),
    ] {
        let failed = run(arguments);
        assert_eq!(String::from_utf8_lossy(&failed.stdout), "");
        assert_eq!(stderr(&failed), format!("{USAGE}tool: error: {message}\n"));
        assert_eq!(failed.status.code(), Some(2));
    }
}

/// Runs `program` as the tool `name` with `arguments`, and gives its output, error text and
/// status.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the tool fails.
///
/// # Panics
///
/// When the program does not build.
fn ran(name: &str, program: &str, arguments: &[&str]) -> io::Result<(String, String, Option<i32>)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, tool) = baryon_build(&directory.0)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&tool).args(arguments).output()?;
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    Ok((printed, stderr(&ran), ran.status.code()))
}

/// A struct may be named `Field`, as the library's own struct is, and a `list[bool]` option
/// takes values, where a `bool` one is a flag.
#[test]
fn a_struct_named_field_and_a_list_of_bools() {
    let program = r"import argparse


class Field(Struct, Fields):
    name: str
    marks: list[bool] = []
    quiet: bool = False


def main():
    field = argparse.parse_args(Field)
    print(field.name, field.marks, field.quiet)
";
    let given = ["m31", "--quiet", "--marks", "True", "False"];
    assert_eq!(
        ran("options-named-field", program, &given).unwrap(),
        (
            "m31 [True, False] True\n".to_owned(),
            String::new(),
            Some(0)
        )
    );
}

/// A `bool | None` option has three values, so it is given `True` or `False` rather than being a
/// flag, and `None` tells that it was left out (roadmap 1.9.2128).
#[test]
fn an_optional_bool_takes_a_value() {
    let program = r"import argparse


class Options(Struct, Fields):
    clean: bool | None = None
    keep: bool | None = True


def main():
    print(argparse.parse_args(Options))
";
    for (name, arguments, expected) in [
        ("left-out", &[][..], "Options(clean=None, keep=True)\n"),
        (
            "given",
            &["--clean", "True", "--keep=False"][..],
            "Options(clean=True, keep=False)\n",
        ),
    ] {
        assert_eq!(
            ran(&format!("options-bool-{name}"), program, arguments).unwrap(),
            (expected.to_owned(), String::new(), Some(0))
        );
    }
    let (_, error, status) = ran("options-bool-bad", program, &["--clean", "yes"]).unwrap();
    assert!(
        error.ends_with("error: argument --clean: invalid bool value: 'yes'\n"),
        "{error}"
    );
    assert_eq!(status, Some(2));
}

/// A `bool` option whose default is an expression, which cannot name its flag, stops the tool
/// with a message.
#[test]
fn an_option_no_flag_can_name_stops_the_tool() {
    let program = "import argparse\n\n\nclass Options(Struct, Fields):\n    \
                   loud: bool = 2 > 1\n\n\ndef main():\n    argparse.parse_args(Options)\n";
    let (_, error, status) = ran("options-constant-flag", program, &[]).unwrap();
    let message = "write the default of a `bool` option as `True` or `False`";
    assert!(error.contains(message), "{error}");
    assert_ne!(status, Some(0));
}

/// Two structs of the same name keep their own functions where one module's path, `pack.a`, and
/// the other's name, `pack__a`, differ only by a dot and two underscores.
#[test]
fn structs_of_modules_with_like_names_keep_their_own_functions() {
    let one = "class C(Struct, Fields):\n    x: int\n";
    let other = "class C(Struct, Fields):\n    y: int\n";
    let main = "from pack.a import C\nfrom pack__a import C as D\n\n\n\
                def main() -> Raises[None, ValueError]:\n    \
                print(C.from_texts({\"x\": [\"1\"]}), D.from_texts({\"y\": [\"2\"]}))\n";
    let files = [
        ("pack/a.byn", one),
        ("pack__a.byn", other),
        ("main.byn", main),
    ];
    let directory = package("options-like-modules", &files).unwrap();
    let (output, program) = baryon_build(&directory.0).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "C(x=1) C(y=2)\n");
}
