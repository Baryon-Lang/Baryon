# Command-line tools: `argparse` and options structs

A command-line tool reads its flags into an *options struct*: a struct that names the
standard trait `Fields`, whose fields say what the tool takes. `argparse.parse_args` fills one
from the program's command line, with the help screen and error messages Python's `argparse`
prints for the same tool, word for word
([decision 0096](../decisions/0096-fields-trait-and-options-structs.md), roadmap 1.13.27).

```python
import argparse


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


def main():
    options = argparse.parse_args(Options)
    print(options.image, options.masks, options.radius)
```

```text
$ tool m31.fits m1.fits m2.fits --radius 2.5 --verbose
m31.fits ['m1.fits', 'm2.fits'] 2.5

$ tool --help
usage: tool [-h] [--radius RADIUS] [--max-iter MAX_ITER] [--limit LIMIT]
            [--verbose] [--no-clip]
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

$ tool m31.fits m1.fits --radius wide
usage: tool [-h] [--radius RADIUS] [--max-iter MAX_ITER] [--limit LIMIT]
            [--verbose] [--no-clip]
            image masks [masks ...]
tool: error: argument --radius: invalid f64 value: 'wide'
```

The result is a plain struct: its fields have their declared types, so `options.radius` is an
`f64` the checker knows, with no lookup by name and no conversion at the place it is used.

`parse_args(Options, args)` reads the list `args` instead of `sys.argv[1:]`, as Python's
`parse_args(args)` does (roadmap 1.7.142): in a test, or in a tool with several commands, where
the rest of the line depends on the first word:

```python
import argparse
import sys


class Add(Struct, Fields):
    """Add a task."""

    title: str
    priority: str = "normal"


class Done(Struct, Fields):
    """Finish tasks."""

    ids: list[int]


def run(command: str, rest: list[str]):
    match command:
        case "add":
            task = argparse.parse_args(Add, rest)
            print("added", task.title, task.priority)
        case "done":
            print("finished", argparse.parse_args(Done, rest).ids)
        case _:
            print(f"unknown command {command!r}: write add or done", file=sys.stderr)
            sys.exit(2)


def main():
    run("add", ["Water the plants", "--priority", "high"])  # added Water the plants high
    run("done", ["1", "3"])                                 # finished [1, 3]
```

A tool passes `sys.argv[1]` and `sys.argv[2:]`, once `len(sys.argv)` says there is a command.

## From fields to arguments

`parse_args` makes one argument of each field, in the order the fields are declared, by the
rule [Typer](https://typer.tiangolo.com/) uses for a function's parameters:

| Field | Argument | Python's `add_argument` for it |
| --- | --- | --- |
| `image: str`, no default | positional argument `image`, required | `"image"` |
| `masks: list[str]`, no default | positional argument taking one value or more | `"masks", nargs="+"` |
| `radius: f64 = 3.0` | option `--radius RADIUS` | `"--radius", type=float, default=3.0` |
| `max_iter: int = 10` | option `--max-iter MAX_ITER`: `_` is written `-` | `"--max-iter", type=int, default=10` |
| `limit: int \| None = None` | option `--limit LIMIT`, `None` when left out | `"--limit", type=int` |
| `clean: bool \| None = None` | option `--clean CLEAN`, given `True` or `False` | `"--clean", type=...`, a function that reads the two words |
| `names: list[str] = []` | option taking any number of values | `"--names", nargs="*"` |
| `verbose: bool = False` | flag `--verbose`, which sets it to `True` | `"--verbose", action="store_true"` |
| `clip: bool = True` | flag `--no-clip`, which sets it to `False` | `"--no-clip", dest="clip", action="store_false"` |

- The struct's docstring is the description under the usage line, and a field's docstring is
  its line of help. A field with no docstring gets no help text, as Python prints an argument
  added without `help=`.
- `-h` and `--help` print the help screen to standard output and exit with status 0.
- A mistake on the command line prints the usage line and `tool: error: ...` to standard error
  and exits with status 2, as Python does, so a shell script sees a Baryon tool fail exactly as
  it sees a Python tool fail. The program's name is the last part of the path it was started
  by.
- Options may be given in any order and between positional arguments, may be shortened to any
  unambiguous prefix, `--rad 2.5`, and may take their value after `=`, `--radius=2.5`; `--` ends
  the options. These follow Python 3.13's parser, which the engine was compared against on
  20,000 random command lines.
- The help screen is as wide as the `COLUMNS` environment variable says, less two, or 78
  columns when it is not set, as Python lays it out.

## The `Fields` trait

A struct that names `Fields` gets three class functions the compiler writes for it. A program
calls them on the class itself; it writes none of them.

| Class function | What it gives |
| --- | --- |
| `Options.fields() -> list[Field]` | The fields in declaration order, each a `Field` with its `name`, its `type` as written (`"list[str]"`), its `doc` (`""` when it has no docstring) and its `default` as written (`"3.0"`), or `None` when it has none |
| `Options.from_texts(values: dict[str, list[str]]) -> Raises[Options, ValueError]` | The struct built from texts by field name. A field whose name is missing takes its default |
| `Options.docstring() -> str` | The struct's docstring, or `""`: the text Python reads as `Options.__doc__` |

`from_texts` reads each value as Python reads it: an integer as `int(text)` does, then checked
to fit its type, so `"300"` for a `u8` is an error; a float as `float(text)` does; a `bool`
from exactly `True` or `False`. A `list[T]` field takes every text given, and any other field
exactly one. Each error names the field first, so a reader can say where it came from:

```text
radius: invalid f64 value: 'abc'
image: no value given
image: 2 values given for one
level: invalid u8 value: '300'
```

`argparse` turns such an error into Python's words for the argument,
`argument --level: invalid u8 value: '300'`.

### Which structs can name `Fields`

Each field's type must be one a text converts to: `str`, `bool`, an integer type (`int`,
`i64` to `i8`, `u64` to `u8`), a float type (`float`, `f64`, `f32`), or `T | None` or
`list[T]` of one. The rule reads the type as written, so an alias of one of these does not
count. Each of these is an error where it is written:

```text
error: the field `center` has type `Point`, which `from_texts` cannot convert
error: a `bool` field read from the command line needs a default
error: only one list field may be a positional argument
error: two fields are both the option `--no-clip`
error: an option field cannot be named `help`
error: a generic struct cannot name `Fields` yet
```

A `bool` with no default would be a positional argument that takes `True` or `False`, which no
command line spells; `= False` makes it a flag that turns it on, `= True` a `--no-` flag that
turns it off. Two list fields with no default would split the leftover values between them
by guesswork, so the second needs a default, which makes it an option. Two options cannot share
a flag, as `clip: bool = True` and `no_clip: bool = False` would, nor take the `--help` of every
tool; Python's `add_argument` raises `conflicting option string` for both when the tool starts.

### Through a type parameter

A generic function whose type parameter is bounded by `Fields` calls the class functions on
the parameter, `S.fields()`, `S.from_texts(values)` and `S.docstring()`. The class reaches it as
a value of type `type[S]`, which holds nothing and costs nothing at run time: passing
`Options` where a `type[S]` is expected makes `S` the struct `Options`. That is how
`argparse.parse_args` is written:

```python
def parse_args[S: Fields](options: type[S]) -> S:
    ...
```

A library function may take a number type the same way, `type[u16]`, with an overload for each
type it can give; the name in the call picks the overload.

In version 0 only a standard-library function may declare a `type[S]` parameter; any program
may pass its class to one. A program's own `def load[S: Fields](kind: type[S])` is an error:

```text
error: only a standard-library function may take a class yet
```

## Differences from Python's `argparse`

- **The parser is declared as a struct**, not built by `add_argument` calls, and the result is
  that struct, not a `Namespace`. There are no subparsers
  (subcommands), whose help would list the commands, argument groups,
  mutually exclusive groups, `choices`, `action="count"` or `"append"`, short options other
  than `-h`, or `fromfile_prefix_chars` yet.
- **A bad value names the field's type as written,** `invalid f64 value`, where Python names
  the `type=` callable, `invalid float value`.
- **Integers past `i64`** and digits outside ASCII, which Python's `int` reads, are refused.
- **A value that does not fit its integer type**, `--level 300` for a `u8`, is an error;
  Python has no fixed-size integers.
- **The default of a `bool` option is written `True` or `False`**, so that the flag's name can say
  which way it turns the option; another expression there stops the tool with a message.

## Cost

Reading the command line is linear in the number of texts and arguments, and runs once at the
start of a tool: 16,000 file names take about 15 milliseconds. The struct it returns is read like
any other.
