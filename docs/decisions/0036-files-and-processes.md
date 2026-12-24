# 0036. Files and processes use Python's names, built natively in the runtime

Status: Accepted, amended 2026-12-02, 2026-12-09 and 2026-12-23
Date: 2026-11-10
Roadmap: 1.13.6

## Context

A Baryon program today can compute and `print`, and nothing else: it cannot read an input file,
write a result, take a command-line argument, read an environment variable, set its exit status or
run another program. Every real simulation and analysis does at least the first three. Roadmap
1.13.6 adds them, and it leads release 0.3.0. The interface is user-visible, so this record
proposes it before anything is built.

The forces:

1. **It should read like Python.** A Python programmer reaches for `open`, `with`, `sys.argv`,
   `os.environ`, `pathlib.Path` and `subprocess.run` without thinking. Every name Baryon shares
   with Python must mean what it means there, or be a compile error that says why.
2. **It must be native Baryon** (chief designer, 2026-11-10: "true Baryon functionality, not Baryon
   wrapped in Python"). No Python interpreter, no Python library underneath.
3. **It must fit the rules the language already has.** Errors are values declared with
   `Raises[T, E]` ([decision 0005](0005-error-handling.md)), and error types form no hierarchy
   ([decision 0015](0015-no-class-inheritance.md)), so Python's `except OSError` catching
   `FileNotFoundError` cannot work as it does there. A value has one owner and is dropped when
   that owner ends ([Values and references](../reference/values-and-references.md)). A module
   has no variables ([Syntax](../reference/syntax.md#source-files)). `with` exists only as
   `with unsafe:`. There is no `bytes` type.
4. **Data loss must never be silent.** A result file that failed to reach the disk, and a program
   that still exits with status 0, is a wrong answer that looks right.
5. **Large data is the point.** Writing a 10 GB array must cost one pass over its bytes, not a
   loop of formatted writes.
6. **Linux and macOS now, Windows in 0.4.0** (roadmap R.4). Nothing here may depend on a POSIX
   detail that Windows cannot provide, but nothing is built for Windows yet.

Text processing, such as `str.split`, `strip`, slicing and `float(text)`, is a separate 0.3.0
workstream (roadmap 1.13.12). This record relies on it and does not define parsing.

## Decision

Python's modules and names, a subset of each, with one error type. The chief designer chose parts 1
to 4 on 2026-11-10, each the recommended option: Python's names, one `OSError` with a `kind`,
`with open(...)`, and arrays as the only binary data in 0.3.0. The rest of the record follows
from those choices and the rules above, and the chief designer accepted the whole record, read-only
environment and no shell included, the same day.

### 1. Python's modules and names

| Python | Baryon | Notes |
| --- | --- | --- |
| `open(path, mode)` | the same, built in | Modes `"r"`, `"w"`, `"a"` and `"x"`: text only (part 4) |
| `sys.argv` | the same | A `list[str]`; `sys.argv[0]` is the program as it was started |
| `sys.exit(status)` | the same | Part 5 |
| `sys.stdin`, `sys.stdout`, `sys.stderr` | the same | Text streams with the file methods below |
| `input(prompt)` | the same | Part 6 |
| `print(..., file=, flush=)` | the same | `file=` takes `sys.stdout`, `sys.stderr` or an open file |
| `os.environ`, `os.getenv` | the same, read-only | Part 5 |
| `os.listdir`, `os.remove`, `os.rename`, `os.mkdir`, `os.makedirs`, `os.getcwd`, `os.path.getsize` | the same | Each raises `OSError`; `os.path.getsize` came with the amendment of 2026-12-02 |
| `pathlib.Path` | the same | Part 7 |
| `subprocess.run` | the same, with an argument list | Part 8 |

The modules are imported as in Python: `import sys`, `from pathlib import Path`. Until the standard
library can be written in Baryon, the compiler builds them in, as it builds in `math` and `random`
today. A program that uses a name Python has and this table does not, such as `os.system` or
`shutil.copy`, gets a compile error that names it as not yet in Baryon, never a different meaning.

**Alternative:** one Baryon module, `io`, with names of our own. It would be smaller and free of
Python's historical splits, but every Python programmer would have to learn it, and every ported
script would need its I/O rewritten. **Chosen: Python's names.**

### 2. One error type, `OSError`, with a `kind`

Every operation in this record that can fail raises one type:

```python
class OSError(Exception):
    kind: ErrorKind   # what went wrong, for a program to test
    errno: i32        # the operating system's error number, 0 when there is none
    strerror: str     # the operating system's message, such as "No such file or directory"
    filename: str     # the path involved, or "" when there is none
```

The field names are Python's `OSError` attributes. `ErrorKind` is an `Enum` whose members are
named after Python's `OSError` subclasses: `FILE_NOT_FOUND`, `FILE_EXISTS`, `PERMISSION`,
`IS_A_DIRECTORY`, `NOT_A_DIRECTORY`, `BROKEN_PIPE`, `INTERRUPTED`, `TIMEOUT`, `INVALID_DATA`
(text that is not UTF-8, an array file whose size is not a whole number of elements) and `OTHER`.

```python
import sys
from os import ErrorKind


def main() -> Raises[None, OSError]:
    try:
        config = open("heat.toml").read()
    except OSError as error:
        if error.kind == ErrorKind.FILE_NOT_FOUND:
            print(f"no {error.filename}; using the defaults", file=sys.stderr)
        else:
            raise
```

**Alternative:** Python's separate types, `FileNotFoundError`, `PermissionError` and the rest.
Without a hierarchy each would be its own type, so `open` would declare
`Raises[File, FileNotFoundError | PermissionError | IsADirectoryError | OSError]`, every caller
would repeat the union, and a function that adds one more failure would change every signature
above it. **Chosen: one `OSError` with a `kind`.** A ported `except FileNotFoundError` becomes
`except OSError` and a test of `kind`; the compile error says so.

### 3. Files close when their owner ends, and `with open(...)` is allowed

`open` returns a `File`. A `File` has one owner, moves and is not `Copy`, like a `list`. It closes
when its owner ends, so a file is never left open by a forgotten `close()`:

```python
def write_energies(path: str, energies: list[f64]) -> Raises[None, OSError]:
    with open(path, "w") as out:
        for energy in energies:
            out.write(f"{energy:.10e}\n")
```

`with open(...) as f:` becomes the second `with` form after `with unsafe:`. The file closes at the
end of the block, as in Python, and a failure to close (a full disk discovered at the last flush)
raises `OSError` from the `with` statement, so the enclosing function must allow it or handle it.
`f.close()` does the same explicitly. Any other `with`, such as a lock, stays a compile error.

A `File` written to and then dropped without `with` or `close()`, whose last flush fails, panics,
naming the path: a drop cannot raise, and force 4 rules out ignoring it. `with` and `close()` are
how to handle that failure as an error.

**Alternative:** no `with`; files close on drop and through `close()` only. One fewer construct,
but the most common Python I/O idiom would not compile. **Chosen: allow `with open(...)`.**

### 4. Text files are UTF-8; binary data is whole arrays

`open` reads and writes text. The encoding is UTF-8 and nothing else; `encoding="utf-8"` is
accepted and any other encoding is a compile error. Reading translates `\r\n` and `\r` to `\n`, as
Python's universal newlines do; writing writes `\n` unchanged, as Python does on Linux and macOS.
Text that is not valid UTF-8 raises `OSError` with kind `INVALID_DATA`, naming the file and the
byte offset.

| Method | Meaning |
| --- | --- |
| `f.read()` | The rest of the file as one `str` |
| `f.readline()` | The next line with its `\n`, or `""` at the end |
| `f.readlines()` | The remaining lines as a `list[str]` |
| `for line in f` | Each remaining line with its `\n`, as in Python; the loop borrows `f` |
| `f.write(text)` | Writes `text` and returns the number of characters, as Python does |
| `f.flush()`, `f.close()` | Flush the buffer; flush and close |

Writes go through a 64 KiB buffer, so a loop of small writes costs one system call per 64 KiB.

Binary data is arrays, with NumPy's spelling and NumPy's bytes:

```python
temperature.tofile("field.bin")                       # raw elements, row-major, native order
field = Array.fromfile("field.bin", f64)              # an Array[f64, 1]
block = Array.fromfile("field.bin", f64, count=1024, offset=8192)
```

`a.tofile(path)` writes the elements as they lie in memory, and `Array.fromfile(path, dtype)` reads
them back, as `numpy.ndarray.tofile` and `numpy.fromfile` do, so the files are shared with NumPy
byte for byte on every platform Baryon supports (all little-endian). Each is one system call per
large block, with no per-element work (force 5). `dtype` may be any number type, `bool`, or a
`Copy` struct of them; `offset` is in bytes, as in NumPy.

**Alternative:** add a `bytes` type now, with `open(path, "rb")`, so any binary format can be
read. That is a new core type with its own literals, methods and printing, and every binary format
scientists use (raw arrays now; `.npy`, HDF5 and the rest under roadmap 3.14) is better served by
reading arrays directly. **Chosen: arrays only in 0.3.0;** a `"b"` mode is a compile error
that points to `Array.fromfile` and `tofile`, and `bytes` waits for a format that needs it.

### 5. Arguments, environment and exit status

- `sys.argv` is a `list[str]`. Each read of `sys.argv` gives the program a new list of the
  arguments, which costs a copy of a few strings, so a program changing its list
  (`sys.argv.pop(0)`) changes only its own copy. This is how a module with no variables can still
  have `sys.argv`.
- `os.environ` reads the environment. `os.environ["HOME"]` panics when the name is not set, as a
  missing `dict` key does ([decision 0035](0035-dict.md)); `os.environ.get(name)` gives
  `str | None`, `os.getenv(name, default)` a `str`, `name in os.environ` a `bool`, and
  `os.environ.copy()` a `dict[str, str]`. Arguments and environment that are not UTF-8 raise
  nothing: they are read with each bad byte replaced by U+FFFD.
- **The environment is read-only.** `os.environ[name] = value` and `os.putenv` are compile errors.
  Changing the environment of a running process is a data race with any thread reading it in the
  C library, and `prange` makes every Baryon program threaded. A program that needs another
  environment passes one to the program it runs, `subprocess.run(..., env=...)`.
- `sys.exit(status)` flushes `print`'s output and every open file, then ends the program with
  `status`, an `int` from 0 to 255; any other value panics. Status 1 is what an error reaching
  the end of `main` uses, and 101 is a panic, as before. Unlike Python's, `sys.exit` cannot be
  caught: it is not an exception, and it does not run the rest of the program on the way out.

### 6. Standard streams

`sys.stdin` reads text as a file opened with `"r"` does; `sys.stdout` and `sys.stderr` write text
as files opened with `"w"` do, with `print` sharing `sys.stdout`'s buffer so their output never
interleaves out of order. `input(prompt)` writes the prompt, flushes, and returns the next line of
standard input without its `\n`; at the end of input it raises `EOFError`, as Python does, an
error type with no fields. A write to a closed pipe, as in `baryon run sim | head`, ends the
program quietly with the signal, as C programs do, rather than raising from `print`.

### 7. Paths

`pathlib.Path` is a struct holding one `str`, moved like a `str`, with Python's operations:
`Path("runs") / name / "out.csv"` joins, `.name`, `.stem`, `.suffix`, `.parent`, `.exists()`,
`.is_file()`, `.is_dir()`, `.read_text()`, `.write_text(text)`, `.iterdir()` (a `list[Path]`, in
the order the operating system gives) and `str(path)`. Every function in this record that takes a
path takes a `str` or a `Path`, as Python's do. A path on Linux may hold bytes that are not UTF-8;
listing a directory that holds such a name raises `OSError` with kind `INVALID_DATA` naming the
directory, rather than handing the program a name it cannot open again.

### 8. Running a program

```python
import subprocess


def git_revision() -> Raises[str, OSError]:
    result = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True)
    if result.returncode != 0:
        return "unknown"
    return result.stdout.strip()
```

`subprocess.run(args, capture_output=False, input=None, cwd=None, env=None, timeout=None)` runs
`args[0]`, found on `PATH`, with the rest as its arguments, waits for it, and returns a
`CompletedProcess` with Python's fields: `args`, `returncode`, `stdout` and `stderr`. Output is
text: `text=True` is accepted and the default, since there is no `bytes`. `returncode` is negative
when a signal ended the program, as in Python. A program that exits with a status other than 0 is
not an error, as in Python without `check=True`; a program that cannot be started raises `OSError`
(`FILE_NOT_FOUND`, `PERMISSION`), and a timeout raises `OSError` with kind `TIMEOUT` after ending
the program.

There is no shell. A `str` as `args`, or `shell=True`, is a compile error that shows the same
command as a list, because a shell parses its command line in ways that break on file names with
spaces and let a value become a command.

### 9. Building it

- The runtime crate does the work, through Rust's standard library: `std::fs`, `std::env` and
  `std::process`. Compiled code calls it through new `baryon_rt_*` functions, as it does for
  strings, lists and `dict` today. No Python and no new dependency; Rust's standard library already
  has a Windows implementation for 0.4.0.
- The open files with unflushed data are the one piece of process-wide state the runtime keeps,
  so that `sys.exit` can flush them, as C's `exit` flushes every open `FILE`.
- Writing to one `File` from every iteration of a `prange` loop changes a value the iterations
  share, so the exclusivity check rejects it, as it rejects any other shared write.
- The work is built in slices, each interface change in its own pull request: arguments, exit
  status and the environment; text files, `with` and the standard streams; array files; paths and
  directories; `subprocess.run`.

### Left for later

Each of these can be added without changing anything above, and idea I.39 tracks them: `bytes`
and binary file modes; NumPy's `.npy` format with shape and type (`save`, `load`); memory-mapped
arrays for files larger than memory; `check=True` and its `CalledProcessError`; `subprocess.Popen`
with pipes to a running program; `shutil`, `glob` and `tempfile`; `os.walk`; seeking and
`tell()`; and encodings other than UTF-8.

## Consequences

- Python programmers write file, argument and process code the way they already do, and a script
  ported from Python changes only where Baryon's rules differ, each with a compile error that says
  how: `except FileNotFoundError`, `"rb"`, `os.environ[...] = ...`, `shell=True`.
- Every operation that touches the system says so with `Raises[..., OSError]`, and a test of one
  `kind` field replaces a hierarchy of exception types.
- Results never vanish silently: a failed final flush raises from `with` or `close()`, and panics
  on a plain drop.
- Raw arrays move between Baryon and NumPy without conversion, at the speed of the disk.
- Programs cannot change their own environment, which Python can. The `env=` argument covers the
  common reason to.
- Without `bytes`, Baryon cannot read an arbitrary binary format until it gets one; formats
  scientists use come as array readers under roadmap 3.14.
- `sys.exit` ending at once, without unwinding, differs from Python's catchable `SystemExit`. No
  Baryon code can observe the difference except a `try` meant to catch it, which does not compile.
- The runtime grows by the parts of Rust's standard library these use; the size goal of roadmap
  1.12.4 already counts on `std`.

## Amendment, 2026-11-26: bytes held in memory as numbers, and back

Part 4 moves whole numbers between an array and a file. A library that already holds a file's
bytes in an `Array[u8, 1]`, as the Parquet, gzip and zstd readers do, had no such step: it built
each number by arithmetic, a byte at a time. In the Parquet read benchmark of 1,000,000 rows and
15 columns a sampling profile put about 28% of the time there. The chief designer chose on
2026-11-26, with card 72 ("Public, NumPy's names"), to give the step NumPy's spelling and make
it public (roadmap 1.14.6):

```python
values = Array.frombuffer(data, f64)                       # an Array[f64, 1]
block = Array.frombuffer(data, f64, count=1024, offset=8192)
raw = values.tobytes()                                     # an Array[u8, 1]
```

- `Array.frombuffer(data, dtype, count=, offset=)` takes an `Array[u8, 1]` and gives a new
  `Array[dtype, 1]` whose elements are the bytes of `data` as they would lie in memory, lowest
  byte first, as `numpy.frombuffer` reads them on the platforms Baryon supports. `offset` is in
  bytes and `count` in elements, as for `Array.fromfile`; with no `count` it reads every element
  to the end of `data`. `dtype` is what `Array.fromfile` takes.
- `a.tobytes()` gives a new `Array[u8, 1]` of the elements the array sees, in row-major order,
  the bytes `a.tofile` would write and `numpy.ndarray.tobytes` gives.
- **Both copy.** `numpy.frombuffer` gives a view of the buffer; a Baryon array owns its memory,
  so the result is a new array, and changing it leaves `data` as it was. This is the one
  departure from NumPy. Each costs one copy of the bytes, with no work per element.
- A `count` or an `offset` outside `data` panics, as a slice out of range does, so neither call
  has a `Raises`.
- For now, bytes after the offset that are not a whole number of elements, with no `count`,
  panic too, where NumPy raises `ValueError`. The card did not state this case: it is a
  current reading the chief designer may overrule.

Not part of this amendment: reading a number written as text from bytes, which is the question
of [decision 0037](0037-reading-numbers-from-text.md), and a view of the bytes that shares
their memory.

## Amendment, 2026-12-02: the size of a file

Nothing in this record let a program ask how large a file is: there is no `stat`, no `seek` or
`tell`, and no binary `open`. `Array.fromfile(path, dtype, count=, offset=)` reads part of a
file, but only when the program already knows where the part is. A Parquet file keeps its
metadata at its end, so `read_parquet` read the whole file to find it: about 45 ms for a file
of 64 MB, most of the time of reading one column of it. The chief designer chose on
2026-12-02, with card 78 ("Add it now"), to add Python's call for it and make it public
(roadmap 1.13.20):

```python
import os

size = os.path.getsize("run.parquet")   # an int, in bytes
```

- `os.path.getsize(path)` takes a `str` or a `Path`, as every function that takes a path does,
  and gives an `int`: the size in bytes of what the path names. A symbolic link is followed to
  what it names, and a directory has a size too, the one the system reports, as in Python.
- It raises `OSError` as `os.remove` does, with Python's `errno`, text and file name: a path
  that names nothing is `ErrorKind.FILE_NOT_FOUND`, errno 2.
- It costs one system call and reads nothing from the file.
- **The rest of `os.path` is not built.** A `Path` already answers what `os.path.exists`,
  `basename`, `dirname` and `join` do, and a call of another `os.path` function is a compile
  error that names it. Adding one is a new decision.

## Amendment, 2026-12-09: a stride and a byte order for `frombuffer`

`Array.frombuffer` read elements lying end to end in the machine's byte order. A FITS binary
table stores rows end to end and each number big-endian, so reading one column took three
copies of every value: the column's bytes out of the rows, turned around, then into numbers,
then into the column. NumPy reads it in one, with a strided view of the buffer under a
big-endian `dtype`. The chief designer chose on 2026-12-09, with card 149 ("Yes, stride and
byte order"), to add two keyword arguments to the existing call (roadmap 1.14.26):

```python
ra = Array.frombuffer(rows, f64, count=n, offset=8, stride=20, byteorder=">")
```

- `stride` is the number of bytes from one element's start to the next, an `int`; 0, or none,
  is the element's size, the elements end to end as before. A negative stride panics. With no
  `count`, the call reads every element that fits after the offset.
- `byteorder` is a string literal: `"<"` or `"little"`, `">"` or `"big"`, `"="` or
  `"native"`. Every platform Baryon supports is little-endian, so `">"` turns each element's
  bytes around as it copies it; the array holds numbers in the machine's order. Big-endian
  bytes need a whole number or a float type that is not complex, a compile error otherwise.
- **Still one copy.** The result is a new array, as this record's first amendment requires;
  the stride and the byte order change which bytes are copied and in what order, not whether
  they are. No element type holds a byte order: `">f8"` as a type of its own was the option
  not chosen, since every array operation would then have to know about it.
- Positional, they follow `count` and `offset`, as `stride` and `byteorder`.

## Amendment, 2026-12-23: the everyday functions of `os.path`, and `time.sleep`

The chief designer agreed on 2026-12-23 to add the everyday Python forms that first programs miss,
on the condition that none slows the language down (roadmap 1.7.92). Two of them touch this record.

- **`os.path`** gains `join`, `split`, `splitext`, `basename`, `dirname`, `normpath`, `abspath`,
  `isabs`, `expanduser`, `exists`, `isfile` and `isdir`, which the amendment of 2026-12-02 left to
  `Path`. A `Path` answers the same questions, but programs written for Python call these, and each
  was an error. They are written in Baryon, in the library's `os.path` file, on what `Path` and
  `os` already build, so the runtime gains nothing. Each takes a `str` or a `Path`.
- **`time.sleep(seconds)`** is one call of the runtime. A negative or NaN wait is a panic and not a
  `ValueError`, as `sys.exit(256)` is: it is a mistake in the program, and raising would ask for a
  `try` around every wait.

A program that uses neither compiles as before.

## Amendment, 2026-12-24: finding files and making directories through a `Path`

Whole programs written for AstroPy start by going over a folder:
`for path in sorted(Path("raw").glob("*.fits")):`, after `out.mkdir(parents=True, exist_ok=True)`.
None of the three built, so each such program stopped at its first lines (roadmap 1.7.107).

- `path.glob(pattern)` matches what Python 3.13's does, wildcards, `**`, hidden files and
  symbolic links included, and gives a `list[Path]`, as `iterdir()` does. It is a
  `Raises[list[Path], OSError]`, though only a path that is not UTF-8 raises: Python treats a
  directory it cannot read as empty, and so does this.
- **It gives the paths sorted**, and each once. Python gives the order the system lists files in,
  so the same program stacks images in another order on another machine. Sorting costs little
  beside reading the directories.
- `path.mkdir(parents=False, exist_ok=False)` is Python's without `mode`.
- `sorted` and `sort` order a list of paths part by part, as Python orders two paths. `<` between
  two paths is not built.
- `path.with_name(name)`, `path.with_stem(stem)` and `path.with_suffix(suffix)` give what Python's
  give, and their `ValueError`s are values a caller handles, as every error is (roadmap 1.7.128).

## Amendment, 2026-12-24: `newline=""`, and a library value that writes to a file

Rows of a CSV file are written through `csv.writer` (roadmap 1.7.110), and Python programs open the
file for it with `newline=""`.

- **`open(path, newline="")`** is taken, and `newline=None`, which is the same as leaving it out.
  Reading with `""` leaves every line end as it is, where a line still ends at `\n`, `\r` or `\r\n`,
  as in Python. Writing does not change, since `\n` is written as it is anyway. Any other value is
  a compile error.
- **A `csv.writer` holds a second handle on the program's file.** A struct cannot hold a borrowed
  file, and taking the file from the program would end its `with`. So the runtime gives the
  library, and nobody else, a handle that writes into the open file's buffer. It does not keep the
  file open: the program closes the file as before, and a write after that raises `OSError` with
  the words of Python's `ValueError`, "I/O operation on closed file". The runtime finds the file by
  a number given when it was opened, so a later file at the same address is never written to.
  Python shares the file object instead, which keeps it open for as long as the writer lives.

A program that uses neither compiles as before.

## Amendment, 2026-12-24: names everyday scripts use

Python's names, built from what this record already decides (roadmap 1.7.132):

- `Path.rename`, `replace`, `unlink`, `touch`, `rglob`, `joinpath`, `relative_to`, `is_absolute`,
  `read_bytes` and `write_bytes`. Bytes are an `Array[u8, 1]`, as everywhere there is no `bytes`.
- **`os.walk` gives a list**, sorted, and reads the whole tree first, for the reasons `glob` does. A
  folder it cannot read counts as empty, as in Python; a name that is not UTF-8 raises.
- **A program that must succeed** is run with `subprocess.check_output` or `check_call`, or its result
  asked with `check_returncode`. Each raises `CalledProcessError`, an error of its own beside
  `OSError`, so the type says which can happen. `check=True` stays an error that names them: it would
  change the type of `subprocess.run` by the value of an argument.

## Amendment, 2026-12-24: `sys.exit` ends its path, and takes a message

- A statement that is a call of `sys.exit` ends its path as `return` does, since the program is
  over there (part 5). A branch, a handler or a function that ends in it needs no value after it,
  and what the other paths know holds after it: `if value is None: sys.exit(1)` leaves a value that
  is not `None`. This only accepts more programs; type checkers for Python read `sys.exit`, which
  returns `NoReturn`, the same way.
- `sys.exit(message)` with a `str` writes the message to standard error as a line and ends with
  status 1, as Python's does. Everyday scripts end this way, and the status was the only type taken.
