# Files and processes

[What works and what is coming](status.md#files-and-processes) says which parts of this chapter the
compiler builds into programs yet.

A program talks to the system that runs it through Python's modules and names: `sys` for its
command-line arguments, exit status and standard streams, `os` for its environment and
directories, `pathlib` for paths, `open` for text files, `subprocess` for running another
program, and `Array.fromfile` and `a.tofile` for binary files of arrays
([decision 0036](../decisions/0036-files-and-processes.md)). They are this language's own
modules, built into the compiler and the runtime, not CPython's: no Python runs underneath.

## Command-line arguments

`sys.argv` is a `list[str]` of the arguments the program was started with. `sys.argv[0]` is the
program as it was started, and the rest are its arguments, as in Python:

```python
import sys


def main():
    if len(sys.argv) != 3:
        print("usage: heat <grid size> <steps>")
        sys.exit(2)
    for argument in sys.argv[1:]:
        print("argument:", argument)
```

`baryon build . heat` followed by `./heat 64 1000` prints `argument: 64` and `argument: 1000`.
`baryon run . -- 64 1000` does the same without a file of your own to keep
([Arguments for the program](commands.md#arguments-for-the-program)).
Turning the text into numbers is `int(text)` and `float(text)`, which raise `ValueError` on text
that is not a number ([Types](types.md#indexing-slicing-and-methods)). A tool with options and
a help screen declares them as a struct and reads them with `argparse.parse_args`
([Command-line tools](command-line-tools.md)).

Each read of `sys.argv` gives a new list, a copy of a few strings, so a program that changes its
list, such as `args = sys.argv` and then `args.pop()`, changes only its own copy. An argument
that is not valid UTF-8 reads with U+FFFD, the replacement character, in place of each bad
sequence, so reading the arguments never fails.

## Exit status

`sys.exit(status)` ends the program with `status`, an `int` from 0 to 255; `sys.exit()` is
`sys.exit(0)`. It first writes out anything `print` still holds, such as a line `end=""` left
open, and everything written to a [file](#text-files) still open, then ends the program at once. Other statuses already have a meaning: 1 is an error that
reached the end of `main`, and 101 is a [panic](errors.md#panics).

- `sys.exit(message)`, with a `str`, writes the message to standard error as a line and ends with
  status 1, as in Python: `sys.exit(f"no such file: {path}")`.
- It ends its path as `return` does. After `if value is None: sys.exit(1)` the value is not `None`,
  after `except OSError: sys.exit("cannot read it")` the names the `try` body gave are there, and a
  function whose last statement it is needs no `return` after it.
- A status outside 0 to 255 panics: `` `sys.exit` status 256 is outside 0 to 255 ``.
- `sys.exit` cannot run inside a `prange` loop, where other iterations may be writing the files
  it would write out. Written in the body it is a compile error; reached through a call it
  panics: `` `sys.exit` cannot end the program inside a parallel loop ``. See
  [Parallel loops](parallel-loops.md).
- Unlike Python's, `sys.exit` is not an exception. A `try` cannot catch it, and nothing after it
  runs.

## Environment variables

`os.getenv(name)` gives the value of the environment variable `name` as a `str | None`: `None`
when it is not set. `os.getenv(name, default)` gives a `str`, `default` when it is not set.
`os.environ.get(name)` and `os.environ.get(name, default)` mean the same. The default moves into
the call, as the default of a `dict`'s `get` does: to use a variable after passing it as the
default, pass a copy, `os.getenv(name, s.copy())`.

`os.environ[name]` gives the value as a `str` and panics when the variable is not set, as reading
a missing key of a `dict` does; Python raises `KeyError` there. `name in os.environ` and
`name not in os.environ` test whether it is set. `os.environ.copy()` gives every variable as a new
`dict[str, str]` of the program's own, in the order the operating system keeps them: changing the
copy changes nothing else, so it is the way to build the environment for another program.
`os.environ` on its own is not a value, since these are the only ways to read it.

```python
import os


def thread_count() -> str:
    return os.getenv("OMP_NUM_THREADS", "1")


def main():
    home = os.environ.get("HOME")
    if home is None:
        print("HOME is not set")
    else:
        print("home:", home)
    if "CI" in os.environ:
        print("running in CI as", os.environ["USER"])
    variables = os.environ.copy()
    print(len(variables), "variables")
```

A value that is not valid UTF-8 reads with U+FFFD in place of each bad sequence, as an argument
does.

The environment is read-only. Setting a variable, `os.environ["OMP_NUM_THREADS"] = "4"` in
Python, is a compile error, and so are `del os.environ[name]`, `os.putenv` and `os.unsetenv`: changing the environment while another thread reads it is a
data race in the C library, and every `prange` loop runs on several threads. A program that
needs another environment gives one to the program it runs, with
[`subprocess.run(..., env=...)`](subprocess.md#running-a-program).

## Errors: `OSError`

Every operation on the operating system that can fail raises one error type, `OSError`, which
every module can use without an import:

```python
class OSError(Exception):
    kind: ErrorKind   # what went wrong, for a program to test
    errno: i32        # the operating system's error number, 0 when there is none
    strerror: str     # the operating system's message, such as "No such file or directory"
    filename: str     # the path involved, or "" when there is none
```

`ErrorKind` is an `Enum` in `os`, with the members `FILE_NOT_FOUND`, `FILE_EXISTS`,
`PERMISSION`, `IS_A_DIRECTORY`, `NOT_A_DIRECTORY`, `BROKEN_PIPE`, `INTERRUPTED`, `TIMEOUT`,
`INVALID_DATA` and `OTHER`, named after Python's subclasses of `OSError`. Baryon has no class
inheritance, so where Python code catches `FileNotFoundError`, a Baryon program catches `OSError`
and tests `kind`:

```python
from os import ErrorKind


def settings(error: OSError) -> str:
    if error.kind == ErrorKind.FILE_NOT_FOUND:
        return "no " + error.filename + "; using the defaults"
    return error.strerror.copy()
```

Both classes are written in Baryon, in source files the compiler carries
([decision 0038](../decisions/0038-standard-library-in-baryon.md)), so they behave exactly like a
program's own classes: `OSError(...)` builds one, `raise` and `except` work as for any exception,
and one that leaves `main` is printed in Python's form,
`error: OSError: [Errno 2] No such file or directory: 'heat.toml'`.

## Text files

`open(path, mode)`, or `path.open(mode)` on a `Path`, opens a text file and returns a `File`. The mode is written out as a literal:

| Mode | Opens the file to | When the file exists | When it does not |
| --- | --- | --- | --- |
| `"r"`, the default | read | reads it from the start | `FILE_NOT_FOUND` |
| `"w"` | write | empties it first | creates it |
| `"a"` | write | writes after its end | creates it |
| `"x"` | write | `FILE_EXISTS` | creates it |

A `File` has six methods, and each can fail with `OSError`:

| Method | Gives | Does |
| --- | --- | --- |
| `f.read()` | `str` | the rest of the file |
| `f.readline()` | `str` | the next line with its line end, or `""` at the end of the file |
| `f.readlines()` | `list[str]` | the remaining lines, each with its line end |
| `f.write(text)` | `int` | writes `text` and gives the number of characters written |
| `f.flush()` | `None` | sends what the file holds to the operating system |
| `f.close()` | `None` | writes out what the file holds and closes it |

```python
def save(path: str, energies: list[float]) -> Raises[None, OSError]:
    with open(path, "w") as out:
        for energy in energies:
            out.write(f"{energy}\n")


def count(path: str) -> Raises[int, OSError]:
    with open(path) as source:
        return len(source.readlines())
```

`save("e.txt", [1.5, -0.25])` writes the two lines `1.5` and `-0.25`, and `count("e.txt")` then
gives `2`. `count` returns from inside `with`, which drops the file and so closes it.

A `for` loop over a file reads it one line at a time, so a file of any size costs the memory of
its longest line:

```python
def total(path: str) -> Raises[float, OSError | ValueError]:
    energy = 0.0
    with open(path) as source:
        for line in source:
            if line.startswith("#"):
                continue
            energy += float(line.split()[1])
    return energy
```

With `e.txt` holding the lines `# step energy`, `0 1.5` and `1 -0.25`, `total("e.txt")` gives
`1.25`.

- **Each pass is one `readline()`.** The loop variable gets the next line with its line end, and
  the loop ends at the end of the file. A `break` leaves the rest unread, so a `readline()` or
  another loop after it carries on from there. A comprehension loops the same way:
  `[line.strip() for line in source]`.
- **The loop variable owns its line.** Each line is a new `str`, so it can be kept without a
  copy: `kept.append(line)`.
- **The loop can fail.** A read that fails raises `OSError` from the `for` statement, as
  `readline()` would.
- **The loop borrows the file.** The body cannot read, write or close the file the loop goes
  over; to do that, read the lines first with `readlines()`.

- **Text is UTF-8.** `encoding="utf-8"` may be written and changes nothing; any other encoding is
  an error. Reading text that is not UTF-8 raises `OSError` with the kind `INVALID_DATA`.
- **Line ends are universal.** Reading turns `"\r\n"` and `"\r"` into `"\n"`, as Python does.
  Writing writes text as it is. `open(path, newline="")` reads line ends as they are, and changes
  nothing in writing: Python programs open a file so for the
  [`csv` module](csv-files.md#rows-as-text-the-csv-module). No other `newline=` is built.
- **Writes are buffered.** A file holds what is written, 64 KiB at a time, and writes it out when
  it fills, at `flush()`, at `close()`, and when the program calls `sys.exit`.
- **A file has one owner.** Reading or writing changes the file, as `append` changes a list, so a
  function that takes one declares the parameter `InOut[File]`. `close()` moves the file, so it
  cannot be used after.
- **`with` closes the file.** `with open(path, mode) as f:` gives the body the file and closes it
  where the body ends. A failure to write it out then is an `OSError` raised by the `with`
  statement. A body left by `return`, `break`, `continue` or an error closes it before leaving,
  as a context manager's `__exit__` runs, so the file reads back whole after a `break` or a
  caught error (roadmap 1.9.369). A file in `with` takes one `as` name, and
  one `with` opens several files, `with open(a) as old, open(b, "w") as new:`: they close in
  the opposite order, those already open also when a later one cannot be opened. A later one may be
  found from an earlier one, `with open(p) as a, open(a.readline().strip()) as b:`. The block holds
  the file: the body cannot close it, move it or assign the name, and the name cannot be used
  after the block, since the file is closed there. Python
  allows `f.close()` inside the block and reading `f` after it, such as `f.closed`; Baryon
  refuses both at compile time. A class of the program's own can work in `with` too: see
  [context managers](syntax.md#with-and-context-managers).
- **A dropped file is closed.** A file that reaches the end of its owner's scope without
  `close()` or `with` is closed then. A drop cannot raise, so a failure to write the file out
  there panics: `` could not write out `out.txt` when it was dropped: No space left on device ``.
  Use `with` or `close()` where that failure must be handled.

A `File` has methods and no attributes. For Python's `f.name`, keep the path in a variable; `f.closed`
has nothing to say, since using a closed file is a compile error. `f.read(n)` is not built: loop over
the lines to hold less than the whole file.

The modes Python has and Baryon does not are errors that say what to write instead. A `"b"` mode
points to `Array.fromfile` and `a.tofile`, since binary data is whole arrays
([decision 0036](../decisions/0036-files-and-processes.md)). A `"+"` mode says a file is opened to
read or to write, not both.

## Standard streams

Every program starts with three streams: standard input, which it reads, and standard output and
standard error, which it writes. They are `sys.stdin`, `sys.stdout` and `sys.stderr`, each a
`File` like one from `open`, with the same methods.

```python
import sys


def main() -> Raises[None, OSError | ValueError]:
    total = 0.0
    count = 0
    for line in sys.stdin:
        total += float(line)
        count += 1
    if count == 0:
        print("no numbers given", file=sys.stderr)
        sys.exit(1)
    print(total / count)
```

Run as `baryon run < energies.txt`, with `energies.txt` holding the lines `1.5` and `2.5`, this
prints `2.0`. With an empty file it writes `no numbers given` to standard error and exits with
status 1, so a shell that collects the program's output with `>` still shows the message.

- **`print(..., file=f)` writes to a file.** `f` is any `File` open to write. The values, `sep=`
  and `end=` are as without `file=`. Writing to a file can fail, so this `print` raises `OSError`
  as `f.write` does, and it changes the file, so a function that prints to a parameter declares
  it `InOut[File]`.
- **`print(..., file=sys.stderr)` never fails.** Where `file=` names `sys.stderr` or `sys.stdout`
  itself, `print` raises nothing, as `print` without `file=` raises nothing, so a function that
  reports a warning needs no `Raises`. A stream held in a variable is a file like any other:
  after `out = sys.stderr`, `print("x", file=out)` raises `OSError`.
- **`flush=True` writes the output out now.** Standard output holds what is printed and writes
  it when its buffer fills, when the program ends, at `sys.exit` and before a panic's message.
  `print(..., flush=True)` writes it at once, for a progress line that must appear while the
  program still runs. `flush=` takes any `bool`. Standard error holds nothing back, so it needs
  no flush.
- **`input()` reads one line.** `input(prompt)` writes the prompt to standard output with no
  line end, writes standard output out, and returns the next line of standard input without its
  line end. At the end of the input it raises `EOFError`, an error type with no fields that
  needs no import: `Raises[str, EOFError]`. A byte that is not UTF-8 is read as `�` (U+FFFD),
  where `sys.stdin.readline()` raises `OSError` with the kind `INVALID_DATA`.
- **Each read of `sys.stdout` gives a new handle on the one stream.** `out = sys.stdout` then
  `out.write("x")` and `print("y")` write `xy` in that order: there is one buffer, whichever
  handle writes. `close()` on a handle writes the stream out and leaves it open, and dropping a
  handle does nothing, so the stream outlives every handle.
- **The streams cannot be replaced.** `sys.stdout = log` is a compile error, since a module has
  no variables. To send output somewhere else, pass the file: `print(..., file=log)`.
- **Writing to `sys.stdin` or reading `sys.stdout` raises `OSError`**, as it does for a file
  opened the other way. `print(..., file=sys.stdin)` is a compile error.
- **A closed pipe ends the program.** When the reader of standard output goes away, as in
  `baryon run | head -1`, the next write ends the program quietly, as it ends a C program.
  Python instead raises `BrokenPipeError` and prints a traceback.

## Paths and directories

`pathlib.Path` holds a path, and `/` joins one to a name or another path. Its parts read the text
and never touch the file system: `name` is the last component, `stem` the name without its suffix,
`suffix` the name's last `.` and what follows, such as `.csv`, and `parent` the path without its
last component. A `Path` keeps its text in the form Python's `pathlib` keeps on Linux and macOS:
`Path("runs//out/")` is `runs/out`, `./a` is `a`, the empty text is `.`, and `..` stays, since
removing it would change what a path through a symbolic link names. Each part gives what
CPython 3.13 gives for the same text.

```python
from pathlib import Path


def save(root: Path, step: int, energy: float) -> Raises[None, OSError]:
    root.mkdir(parents=True, exist_ok=True)
    out = root / f"step_{step}.csv"
    out.write_text(f"{energy}\n")
    print(out, out.name, out.stem, out.suffix, out.parent)


def main() -> Raises[None, OSError]:
    save(Path("runs") / "2026", 3, -1.5)
    for entry in Path("runs/2026").iterdir():
        if entry.is_file():
            print(entry.read_text(), end="")
```

prints `runs/2026/step_3.csv step_3.csv step_3 .csv runs/2026`, then `-1.5`.

| Python | What it gives |
| --- | --- |
| `Path(text)`, `Path(text, more, ...)` | the path, from one `str` or `Path`, or from several joined as with `/`; `Path()` is `.` |
| `Path.cwd()`, `Path.home()` | the directory the program runs in; the user's home directory, from the environment variable `HOME` |
| `path / other` | the two joined; `other` is a `Path` or a `str`, and one that starts with `/` replaces `path` |
| `path.name`, `path.stem`, `path.suffix` | a `str` |
| `path.parent` | a `Path` |
| `path.parts`, `path.parents` | a `list[str]` of its names, `/` first for a path from the root; a `list[Path]` of the directories it is in, the nearest first |
| `path.suffixes` | a `list[str]` of every suffix, `[".fits", ".gz"]` for `m31.fits.gz` |
| `path.with_suffix(".png")` | a `Path` with another suffix, `raw/m31.png` for `raw/m31.fits`; `""` removes it |
| `path.with_name("m42.fits")`, `path.with_stem("m42")` | a `Path` with another name, or another name before the same suffix |
| `path.joinpath(other)`, `path.is_absolute()` | `path / other`, with up to three names to join; whether the path starts with `/` |
| `path.relative_to(folder)` | the `Path` from `folder` to this one, `night1/m31.fits` for `raw/night1/m31.fits` and `raw`; a `ValueError` when it does not start with `folder` |
| `path.is_relative_to(folder)` | whether `path.relative_to(folder)` gives a path |
| `path.absolute()`, `path.expanduser()` | the `Path` from `/`, after the directory the program runs in; the `Path` with `$HOME` for a `~` at its start |
| `path.match(pattern)` | whether the path ends as the pattern says, name by name: `"*.fits"`, `"night*/*.fits"`; one that starts with `/` takes the whole path. A `ValueError` for an empty pattern |
| `path.exists()`, `path.is_file()`, `path.is_dir()` | a `bool`, following symbolic links; `False` when the system cannot tell |
| `path.iterdir()` | a `list[Path]` of the directory's entries, in the order the system gives |
| `path.glob(pattern)` | a `list[Path]` of what is below the directory and [matches the pattern](#finding-files-by-a-pattern), sorted |
| `path.rglob(pattern)` | `path.glob("**/" + pattern)`: what matches in the directory and every one below it |
| `path.walk()`, `path.walk(top_down=False)` | every directory from this one down, as [`os.walk`](#walking-through-folders) gives them, each a `Path` with the names of its directories and of its files; a link to a directory is among the files, as in Python, where `os.walk` has it among the directories |
| `path.rename(target)`, `path.replace(target)` | gives the file or directory another name, replacing a file of that name, and gives the new `Path` |
| `path.unlink()`, `path.unlink(missing_ok=True)` | removes the file; `missing_ok` accepts one that is not there |
| `path.touch()`, `path.touch(exist_ok=False)` | makes an empty file; `exist_ok=False` refuses one that is there |
| `path.mkdir()`, `path.mkdir(parents=True, exist_ok=True)` | makes the directory; `parents` also makes every missing one above it, and `exist_ok` accepts a directory that is there |
| `path.rmdir()` | removes the directory, which must be empty |
| `path.open()`, `path.open(mode)` | the [`File`](#text-files) that `open(path, mode)` gives, with the same modes, `encoding=` and `newline=`: `with path.open("w") as out:` |
| `path.read_text()` | the file's text, a `str` |
| `path.write_text(text)` | the number of characters written; the file is made or emptied first |
| `path.read_bytes()`, `path.write_bytes(data)` | the whole file as an `Array[u8, 1]`, which stands where Python has `bytes`; the number of bytes written |
| `str(path)`, `path.as_posix()`, `print(path)`, `f"{path}"` | the text |
| `path == other`, `path != other` | whether the two texts are equal |
| `path.copy()` | a new `Path` with the same text |

`with_name`, `with_stem` and `with_suffix` make a new path from text alone: the file keeps its name
until `path.rename` moves it. They raise a `ValueError`, with Python's message, when the result
would not be a name: a suffix without its `.` (`with_suffix("png")`), a name that is empty or
holds a `/`, or a path without a name, such as `/`. The function that calls them catches it or
declares it:

```python
from pathlib import Path


def main() -> Raises[None, ValueError]:
    source = Path("raw/m31.fits")
    print(source.with_suffix(".png"))
    print(source.with_stem("m31_flat"))
```

prints `raw/m31.png` and `raw/m31_flat.fits`.

`sorted(paths)` and `paths.sort()` order a list of paths part by part, as Python does, so `a/b`
comes before `a-b`. A slice of such a list, `paths[:10]`, copies the paths it takes, as a slice of
a list of `str`s does.

The directory functions of `os` take a path as a `str` or a `Path`, as everything that takes a
path does, `open` included:

| Python | What it does |
| --- | --- |
| `os.listdir(path)`, `os.listdir()` | the names in the directory, `.` when left out, as a `list[str]` in the order the system gives |
| `os.mkdir(path)` | makes one directory |
| `os.makedirs(path)`, `os.makedirs(path, exist_ok=True)` | makes the directory and every missing one above it |
| `os.remove(path)`, `os.unlink(path)` | removes a file |
| `os.rmdir(path)` | removes an empty directory; [`shutil.rmtree`](python-modules.md#shutil) one with files in it |
| `os.rename(source, destination)`, `os.replace(source, destination)` | moves `source`, replacing a file at `destination`, on the same disk; [`shutil.move`](python-modules.md#shutil) goes to any |
| `os.walk(top)`, `os.walk(top, topdown=False)` | [every folder below `top`](#walking-through-folders) |
| `os.getcwd()` | the directory the program runs in, a `str` |

### Facts of the system

| Python | What it gives |
| --- | --- |
| `sys.platform` | `"linux"`, or `"darwin"` on a Mac |
| `sys.maxsize`, `sys.byteorder` | 9223372036854775807, the largest `int`, and `"little"` |
| `os.cpu_count()` | how many threads the machine runs at once, an `int`; fewer where the system lets the program use fewer, as in a container, where Python counts them all. It is never `None` |
| `os.getpid()` | the number the operating system knows the running program by |
| `os.name`, `os.sep`, `os.linesep`, `os.pathsep` | `"posix"`, `"/"`, `"\n"` and `":"` |
| `os.curdir`, `os.pardir`, `os.extsep`, `os.devnull` | `"."`, `".."`, `"."` and `"/dev/null"` |

### `os.path`

`import os` brings `os.path`, whose functions answer what a `Path` does, for programs written with
them. Each takes a `str` or a `Path`, and a part of a path is a new `str`:

```python
import os

folder = "runs"
file = os.path.join(folder, "night-3.csv")      # runs/night-3.csv
if os.path.exists(file):
    print(os.path.getsize(file))
name, extension = os.path.splitext(os.path.basename(file))
print(name, extension)                          # night-3 .csv
```

| Python | What it gives |
| --- | --- |
| `os.path.join(path, name)`, up to four parts | the parts with `/` between them; a part that starts with `/` replaces what came before |
| `os.path.split(path)` | `(dirname, basename)` |
| `os.path.basename(path)`, `os.path.dirname(path)` | what comes after the last `/`, and before it |
| `os.path.splitext(path)` | the path without its extension, and the extension with its dot |
| `os.path.normpath(path)` | the path with `.`, a doubled `/` and `name/..` taken out |
| `os.path.abspath(path)` | the path from the root, starting at the directory the program runs in; it can fail with `OSError` |
| `os.path.isabs(path)` | whether the path starts with `/` |
| `os.path.expanduser(path)` | the path with a `~` at its start replaced by `HOME` |
| `os.path.exists(path)`, `os.path.isfile(path)`, `os.path.isdir(path)` | a `bool`, following symbolic links |
| `os.path.getsize(path)` | the size in bytes of the file the path names, an `int`; a link is followed to what it names; it can fail with `OSError` |
| `os.path.getmtime(path)`, `os.path.getatime(path)`, `os.path.getctime(path)` | when the file was last written to, last read, and last had its contents or permissions changed, an `f64` of seconds since 1970 that [`time.localtime`](time.md#dates-and-their-text) takes; each can fail with `OSError` |
| `os.path.islink(path)` | whether the path is itself a symbolic link |
| `os.path.relpath(path)`, `os.path.relpath(path, start)` | the path as seen from the directory `start`, or from the one the program runs in: `relpath("/a/b/c", "/a/d")` is `"../b/c"`; it can fail with `OSError`, and with `ValueError` for an empty path |
| `os.path.commonpath(paths)` | the longest folder or file that holds every path of a list; `ValueError` for an empty list, or one that mixes paths from the root with others |
| `os.path.commonprefix(texts)` | the characters every text of a list starts with, which may end inside a name |

`~ada`, another user's home directory, is left as it is, and so is `~` when `HOME` is not set.
Another function of `os.path`, such as `realpath` or `samefile`, is a compile error that names it.

Everything that reads or changes the file system but `exists`, `is_file` and `is_dir` can fail,
with an `OSError` that carries Python's `errno`, text and file name:
`os.mkdir("runs")` on a directory that exists raises `ErrorKind.FILE_EXISTS`, errno 17,
`File exists`, `runs`. A directory entry whose name is not UTF-8 is an `OSError` of the kind
`INVALID_DATA` naming the directory, since a program could not open that name again.

Four things differ from Python. `touch()` leaves a file that is there as it is, where Python sets its
time to now. `iterdir()` gives a list rather than an iterator, so `len` works
on it. A `Path` inside a list, a tuple, a `dict` or a struct cannot be printed yet, where Python
shows `PosixPath('runs')`: print each path on its own, or keep `str(path)`. Paths compare with
`==` and `!=` only; `<` between two, which Python has, is not built, though a list of them sorts. A
part cannot be assigned, `path.name = "x"`, as in Python: make a new path, `path.parent / "x"`.

### Walking through folders

`os.walk(top)` gives every folder from `top` down, each as its path, the names of the folders in it
and the names of its files:

```python
import os


def main() -> Raises[None, OSError]:
    total = 0
    for folder, folders, files in os.walk("raw"):
        print(folder, len(files))
        for name in files:
            total += os.path.getsize(os.path.join(folder, name))
    print(total)
```

A folder comes before those in it, or after them with `topdown=False`. A link to a folder is listed
and not followed. A folder that cannot be read counts as empty, as in Python, and a name that is not
UTF-8 is an `OSError`. Names and folders come in alphabetical order, where Python gives them as the
file system does. The whole tree is read before the loop starts, so taking a name out of `folders`,
which in Python keeps the walk out of that folder, is a compile error: skip the folder in the loop.

### Finding files by a pattern

`path.glob(pattern)` gives every file and directory below `path` whose path from there matches.
Most programs that work through a folder of images start with it:

```python
from pathlib import Path


def main() -> Raises[None, OSError]:
    out = Path("calibrated")
    out.mkdir(parents=True, exist_ok=True)
    for path in Path("raw").glob("*.fits"):
        print(path, "goes to", out / path.name)
```

| In a pattern | What it matches |
| --- | --- |
| `*` | any characters of one name, none included, and a `.` at its start too |
| `?` | any one character |
| `[abc]`, `[a-z]`, `[!0-9]` | one character of those, of that range, or of any other |
| `**` as a whole part, `**/*.fits` | any number of directories, none included; symbolic links to directories are not followed |
| `/` at the end, `*/` | only directories |

What matches is what Python 3.13 matches, with two differences:

- **The paths are sorted**, part by part as `sorted(paths)` sorts them, and each is given once.
  Python gives them in the order the system lists files in, which differs from one machine to the
  next, and gives a path twice when a pattern such as `**/a/**/b` reaches it two ways. Sorted, a
  program that stacks images gives the same result on every machine. A program that writes
  `sorted(path.glob("*.fits"))`, as it should in Python, does the same in both.
- **It is a list** rather than an iterator, as from `iterdir()`, so `len(path.glob("*.fits"))` works
  where the error is caught or passed on.

A directory that is missing or cannot be read holds nothing, as in Python, so a misspelt folder
gives an empty list, not an error. `glob` raises an `OSError` only when a path that matches is not
UTF-8. An empty pattern, or one that starts with `/`, stops the program. The search reads each
directory it reaches, and `**` reaches every one below.

## Running a program

[The `subprocess` module](subprocess.md) covers `subprocess.run`: running another program,
passing it input, capturing what it prints, and its exit status.

## Array files

Binary data is whole arrays, with NumPy's names and NumPy's bytes. `a.tofile(path)` writes an
array's elements to a file, and `Array.fromfile(path, dtype)` reads a file's elements into a new
array. An array file holds the elements and nothing else: each element's bytes as they lie in
memory, in row-major order, with no header, shape or type. It is the file `numpy.ndarray.tofile`
writes and `numpy.fromfile` reads, so Baryon and NumPy share array files byte for byte. Every
platform Baryon supports is little-endian, so a file written on one reads on any other.

| Call | Gives | Does |
| --- | --- | --- |
| `a.tofile(path)` | `None` | makes the file, or empties the one there, and writes every element of `a` |
| `Array.fromfile(path, dtype)` | `Array[dtype, 1]` | reads every element in the file |
| `Array.fromfile(path, dtype, count=n, offset=k)` | `Array[dtype, 1]` | skips `k` bytes, then reads `n` elements |

A file of more than 4 MiB is read in pieces on every core: 424 MB that the system already holds in
memory take 0.05 s on 4 cores, where one core took 0.15 s.

Each can fail with [`OSError`](#errors-oserror). A simulation saves its state and picks it up
again in a later run:

```python
from os import ErrorKind


def save(path: str, temperature: Array[f64, 2]) -> Raises[None, OSError]:
    temperature.tofile(path)


def restore(path: str, temperature: InOut[Array[f64, 2]]) -> Raises[bool, OSError]:
    rows, columns = temperature.shape
    try:
        saved = Array.fromfile(path, f64, count=rows * columns)
    except OSError as error:
        if error.kind == ErrorKind.FILE_NOT_FOUND:
            return False
        raise
    for i in range(rows):
        for j in range(columns):
            temperature[i, j] = saved[i * columns + j]
    return True
```

`save("heat.bin", grid)` of a 64 by 64 grid writes a file of 32768 bytes, 4096 elements of 8
bytes. `restore` gives `False` when there is no file yet, fills the grid when there is one, and
raises `OSError` with the kind `INVALID_DATA` when the file holds fewer than `rows * columns`
elements, so a file cut short is never taken for a whole grid. In Python,
`numpy.fromfile("heat.bin").reshape(64, 64)` reads the same file.

- **Reading gives rank 1.** The file does not record a shape, so `fromfile` gives an
  `Array[dtype, 1]` in the file's order, which is row-major for an array `tofile` wrote: element
  `[i, j]` of a grid with `columns` columns is element `i * columns + j`.
- **The element type** is the `dtype` argument, given second or as `dtype=`; without it, the type
  the context needs, as in `masses: Array[f32, 1] = Array.fromfile(path)`; otherwise `f64`, as
  NumPy's default is `float64`.
- **What can be read.** The file's bytes become the elements as they are, so `dtype` is a type
  every pattern of bytes is a value of: a number, a `bool`, a `Fixed` array of them, or a struct
  declared `Copy` whose fields are all such types. A struct is read with the padding C gives it,
  which NumPy calls `align=True`. A byte read as a `bool` is `True` unless it is 0, as in NumPy.
  An enum cannot be read, since a byte might name no member; read the integers and convert them.
  A type parameter cannot be read either: write the element type out.
- **What can be written.** `tofile` writes an array of any element type. A view writes the
  elements it sees, in row-major order, so `grid[:, 0].tofile(path)` writes one column.
- **`count` and `offset`.** `offset` is in bytes, as in NumPy, and skips a header or the blocks
  before the one wanted. `count` is in elements; left out, or negative, it reads to the end of
  the file. An offset at or past the end of the file reads an empty array.
- **A file that does not fit is an error.** With no `count`, the bytes after the offset must be
  a whole number of elements. With a `count`, the file must hold at least that many elements.
  Otherwise the call raises `OSError` with the kind `INVALID_DATA`, such as
  `the file holds 4 elements of 8 bytes after the offset, fewer than the 100 asked for`. NumPy
  returns a shorter array and no error in both cases; Baryon never loses data silently.
- **Cost.** One pass over the bytes, a system call for each large block and no work per
  element: a read goes straight into the new array's memory, and a write comes straight from
  the array's. A view that skips elements is written a run at a time through a 64 KiB buffer.
  Reading into `bool`s visits each one once more.
- **Other files.** A path that is not a regular file, such as a pipe, is read to its end before
  the array is made, since it has no length to ask for.

NumPy's text mode, `sep=`, is not in Baryon: an array file is binary, and text is read with
[`open`](#text-files) and the `str` methods. `tofile` does not write to an open `File`. The
`.npy` format, which records the shape and the type, is [`Array.save` and
`Array.load`](data-files.md#npy-files).

## Coming

Every part of decision 0036 now builds. A name the decision leaves for later is reported by
name: `` `sys.path` is not in Baryon yet ``. Idea I.39 lists what comes later,
`subprocess.run(check=True)` and a keyword of `subprocess.run` given a value that may be `None`
among them. The rest of `os` and `pathlib`, such as `os.chdir` and `Path.stat`,
is not part of decision 0036 and is reported the same way.
