# 14. Bigger programs and tools

A program of thirty lines fits in one file and in one head. This chapter shows how to split a larger
one into files, how to use what other people wrote, and how to make a proper tool that others can
run from the terminal.

## Several files

Every file that ends in `.byn` is a *module*. Its name without the ending is how other files call
it. Here is a program with two. The first holds the arithmetic:

File `garden/plots.byn`:

```python
"""Areas and amounts for garden plots."""


class Plot(Struct):
    """A rectangular piece of garden, in meters."""

    name: str
    width: f64
    length: f64

    def area(self) -> f64:
        return self.width * self.length


def seeds_needed(plot: Plot, per_square_meter: int) -> int:
    """How many seeds to sow, rounded up."""
    return _round_up(plot.area() * per_square_meter)


def _round_up(value: f64) -> int:
    whole = int(value)
    return whole if whole == value else whole + 1
```

The second uses it:

File `garden/main.byn`:

```python
from plots import Plot, seeds_needed


def main():
    beds = [Plot("beans", 1.2, 3.0), Plot("carrots", 0.8, 2.5)]
    for bed in beds:
        print(f"{bed.name}: {bed.area():.2f} m2, {seeds_needed(bed, 45)} seeds")
```

```text
$ baryon run garden
beans: 3.60 m2, 162 seeds
carrots: 2.00 m2, 90 seeds
```

`from plots import Plot, seeds_needed` looks for `plots.byn` in the program's folder and brings in
two names. It is the same line you have used for `math`. `baryon run garden` finds every file that
is needed, starting from `main.byn`.

A name that begins with an underscore, such as `_round_up`, is *private*. Other files cannot import
it. Private functions are the insides of a module, and you may change them at any time without
asking who else relies on them.

You can also import a module as a whole and write its name in front:

File `whole/main.byn`:

```python
import math


def main():
    print(math.sqrt(2.0), math.pi)
```

```text
$ baryon run whole
1.4142135623730951 3.141592653589793
```

This is longer to write and easier to read, because you see at every use where a name comes from.

> **In Python**
>
> `import` works the same way, with two differences. In Python, importing a file *runs* it, so files
> contain the well-known line `if __name__ == "__main__":` to keep their main part from running. A
> Baryon module holds only definitions, and nothing runs until `main`. And in Python the underscore
> is a polite request, while in Baryon it is a rule.

## How to split a program

Put things together that change together. If you change how a file is read, how many files do you
have to touch? One is the right answer. A common shape for a program that works with data is:

| File | What is in it |
| --- | --- |
| `main.byn` | Reads the options, calls the others, prints the result. Short. |
| `readings.byn` | The types for the data, and reading and writing them |
| `analysis.byn` | The calculations. No files and no printing here, so it is easy to test |

When there are many files, put them in folders. The file `physics/heat.byn` is imported as
`from physics.heat import conductivity`.

## What comes with Baryon

You do not have to write everything. These modules are part of Baryon, ready to import:

| Module | For |
| --- | --- |
| `math` | square roots, sines, logarithms, rounding |
| `random`, `stats` | random numbers, averages, spreads |
| `os`, `pathlib`, `sys` | files, folders, the program's surroundings |
| `time` | clocks, to measure how long something takes |
| `linalg`, `fft`, `optimize`, `integrate`, `interpolate`, `special` | the mathematics of science |
| `byplot` | drawing plots |
| `argparse` | options for command-line tools, below |
| `astrobaryon`, `photutils` | astronomy |

The [language reference](../../reference/README.md) lists what is in each. In the names, `by` often
stands where the Python library has `py`: `byplot` draws like Python's `pyplot`.

## Words on the command line

When you type `baryon run garden`, the words `run` and `garden` are *arguments* of the program
`baryon`. Your programs can have arguments too. `sys.argv` is the list of them, and its first item
is the program itself:

File `add/main.byn`:

```python
import sys


def main() -> Raises[None, ValueError]:
    if len(sys.argv) < 2:
        print("usage: add NUMBER ...")
        sys.exit(2)
    total = 0.0
    for text in sys.argv[1:]:
        total += float(text)
    print(total)
```

Build the program first, and then start it with some words after its name:

```text
$ baryon build add adder
built adder from 1 file(s)
```

```text
$ ./adder 1.5 2 10
13.5
```

```text
$ ./adder
usage: add NUMBER ...
```

`sys.exit(2)` ends the program at once and tells the terminal that something was wrong. The number
is the program's *exit status*. 0 means that all went well, and anything else means trouble. You do
not see it, but other programs that start yours do.

## A proper tool

Once a program has options, picking `sys.argv` apart by hand becomes a chore. The module `argparse`
does it for you. Describe the options as a struct, and add the word `Fields`:

File `convert/main.byn`:

```python
import argparse


class Options(Struct, Fields):
    """Converts temperatures from Celsius to Fahrenheit or kelvin."""

    values: list[f64]
    """The temperatures, in degrees Celsius."""
    kelvin: bool = False
    """Convert to kelvin instead of Fahrenheit."""
    digits: int = 1
    """How many digits to show after the point."""


def main():
    options = argparse.parse_args(Options)
    for value in options.values:
        result = value + 273.15 if options.kelvin else value * 9.0 / 5.0 + 32.0
        print(round(result, options.digits))
```

```text
$ baryon build convert celsius
built celsius from 1 file(s)
```

```text
$ ./celsius 0 36.6 100
32.0
97.9
212.0
```

```text
$ ./celsius 36.6 --kelvin --digits 2
309.75
```

Each field became a part of the command line. `values` has no default, so it must be given. `kelvin`
is a `bool` that starts as `False`, so writing `--kelvin` turns it on. `digits` has a default and
takes a number after `--digits`. The notes under the fields become the help text, which you get for
free:

```text
$ ./celsius --help
usage: celsius [-h] [--kelvin] [--digits DIGITS] values [values ...]

Converts temperatures from Celsius to Fahrenheit or kelvin.

positional arguments:
  values           The temperatures, in degrees Celsius.

options:
  -h, --help       show this help message and exit
  --kelvin         Convert to kelvin instead of Fahrenheit.
  --digits DIGITS  How many digits to show after the point.
```

Mistakes on the command line are explained as well:

```text
$ ./celsius 36.6 --digits many
usage: celsius [-h] [--kelvin] [--digits DIGITS] values [values ...]
celsius: error: argument --digits: invalid int value: 'many'
```

> **In Python**
>
> The help screens and the error messages look the same because Baryon's `argparse` follows Python's
> word for word. In Python you build the options with calls:
>
> ```python
> import argparse
>
> parser = argparse.ArgumentParser(prog="celsius", description="Converts temperatures.")
> parser.add_argument("values", nargs="+", type=float)
> parser.add_argument("--kelvin", action="store_true")
> options = parser.parse_args(["36.6", "--kelvin"])
> print(options)
> print(getattr(options, "kelvln", "a misspelled option is found only when it is used"))
> ```
>
> ```text
> Namespace(values=[36.6], kelvin=True)
> a misspelled option is found only when it is used
> ```
>
> The options come back as a bag of names. In Baryon they are a struct, so a misspelled
> `options.kelvln` does not compile.

## Reading from another program

In the terminal, `|` sends what one program prints into another. Such text arrives at `sys.stdin`,
which you read like a file:

File `average/main.byn`:

```python
import sys


def main() -> Raises[None, OSError | ValueError]:
    total = 0.0
    count = 0
    for line in sys.stdin:
        total += float(line)
        count += 1
    if count == 0:
        print("average: no numbers came in", file=sys.stderr)
        sys.exit(1)
    print(total / count)
```

Type `3`, then `4`, then `8`, each on a line of its own, and end with `Ctrl-D`. The program prints
`5.0`. Or let another program supply the lines, as in `./celsius 10 20 30 | ./average`.

The message about missing numbers goes to `sys.stderr`, a second stream that is meant for messages.
If the output is sent to a file, the message still appears on the screen and does not end up among
the results.

## How do I make my tool available everywhere?

**Problem.** You want to type `celsius 20` in any folder, without `./`.

**Solution.** Build it for speed, and put it into a folder where the terminal looks for programs:

```sh
baryon build --release convert celsius
mkdir -p ~/.local/bin
mv celsius ~/.local/bin/
```

**Discussion.** `--release` lets the compiler take more time to make the program faster. If the
terminal does not find the tool afterward, the folder is not on its list yet. The list is called the
`PATH`; add the line `export PATH="$HOME/.local/bin:$PATH"` to the file `~/.zshrc` on a Mac or
`~/.bashrc` on Linux, and open a new terminal.

## How do I run another program from mine?

**Problem.** Your program should start another one and read what it prints.

**Solution.** `subprocess.run` takes the command as a list of words:

File `calling/main.byn`:

```python
import subprocess


def main() -> Raises[None, OSError]:
    result = subprocess.run(["echo", "hello from another program"], capture_output=True)
    print("status:", result.returncode)
    print("it said:", result.stdout.strip())
```

```text
$ baryon run calling
status: 0
it said: hello from another program
```

**Discussion.** The words are given separately, so a file name with a space in it stays one word.
Always look at `returncode`. A program that failed may have printed half of its answer.

## What you learned

- A file is a module, and `from name import thing` brings in what it defines. A leading underscore
  keeps a name private.
- Keep `main.byn` short, and keep calculation apart from files and printing.
- `sys.argv` holds the words after the program's name. `argparse` turns them into a struct and
  writes the help.
- `baryon build --release` makes the fast version that you give to others.

## Exercises

1. Move the function `is_prime` from chapter 7 into a module `primes.byn` and use it from
   `main.byn`.
2. Write a tool `count` that takes the name of a file and prints how many lines and words are in it.
3. Give that tool an option `--longest` that also prints the longest line.

The answers are in [Answers to the exercises](answers-3.md).
