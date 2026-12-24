# The `subprocess` module

`subprocess` runs another program from a Baryon program, with Python's names
([decision 0036](../decisions/0036-files-and-processes.md)). This page continues
[Files and processes](files-and-processes.md), which covers the rest of what a program asks of
the system that runs it. [What works and what is coming](status.md#files-and-processes) says which
parts the compiler builds into programs yet.

## Running a program

`subprocess.run(args)` runs another program, waits for it to end, and returns a
`CompletedProcess`. `args` is a `list[str]`: the program, found on `PATH`, then each of its
arguments.

```python
import subprocess


def git_revision() -> Raises[str, OSError]:
    result = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True)
    if result.returncode != 0:
        return "unknown"
    return result.stdout.strip()
```

In a `git` checkout `git_revision()` gives the commit, such as
`"ed289d3c0a7b..."`, and anywhere else it gives `"unknown"`. On a machine without `git` the call
raises `OSError` with the kind `FILE_NOT_FOUND`.

A `CompletedProcess` is a struct in `subprocess` with Python's fields:

| Field | Type | Holds |
| --- | --- | --- |
| `args` | `list[str]` | a copy of the list the program was run with |
| `returncode` | `int` | the exit status, 0 to 255; minus the signal's number when a signal ended the program, such as `-9` |
| `stdout` | `str` | what the program wrote to standard output, when `capture_output=True`; `""` otherwise |
| `stderr` | `str` | what the program wrote to standard error, when `capture_output=True`; `""` otherwise |

Five keywords change how the program runs. Each is written with a value or left out:

| Keyword | Type | Without it | With it |
| --- | --- | --- | --- |
| `capture_output` | `bool` | the program writes to this program's standard output and standard error | `True` collects both into `stdout` and `stderr` |
| `input` | `str` | the program reads this program's standard input | the program reads the text as its standard input |
| `cwd` | `str` | the program runs in this program's directory | the program runs in that directory |
| `env` | `dict[str, str]` | the program gets a copy of this program's environment | the `dict` is the program's whole environment |
| `timeout` | `float` or `int` | the program runs as long as it takes | after that many seconds the program is ended and the call raises `OSError` with the kind `TIMEOUT`; zero or less times out at once, even for a program that would end at once, where Python may let it finish |

```python
import subprocess


def solve(mesh: str, threads: int) -> Raises[str, OSError]:
    environment = {"PATH": "/usr/bin:/bin", "OMP_NUM_THREADS": f"{threads}"}
    result = subprocess.run(
        ["sh", "-c", "wc -l; echo $OMP_NUM_THREADS threads"],
        capture_output=True,
        input=mesh,
        cwd="/tmp",
        env=environment,
        timeout=60,
    )
    return result.stdout
```

`solve("0 0\n1 0\n", 4)` runs `wc -l` on the two lines and gives `"2\n4 threads\n"`, with
spaces before the `2` on macOS.

- **There is no shell.** The arguments reach the program exactly as the list holds them, so a
  file name with a space is one argument and nothing in a value is ever run as a command. A `str`
  command and `shell=True` are errors that show the list to write. A pipeline or a redirection
  is written by running `["sh", "-c", line]`, which makes the shell visible.
- **A status other than 0 is not an error.** The call returns, and the program tests
  `returncode`. Where Python has `check=True`, call
  [`result.check_returncode()`](#a-program-that-must-succeed).
- **Failures raise `OSError`.** A program that is not found has the kind `FILE_NOT_FOUND`, one
  that may not be run `PERMISSION`, a `cwd` that is missing or not a directory `FILE_NOT_FOUND` or
  `NOT_A_DIRECTORY`, and a timeout `TIMEOUT`. `filename` is the program, or `cwd` when that is
  what was wrong. An empty list panics:
  `` `subprocess.run` needs a program to run: its argument list is empty ``. So do the two
  arguments Python refuses with `ValueError`, each with Python's message: a `timeout` that is
  NaN, `` cannot convert float NaN to integer: `subprocess.run` got `timeout=nan` ``, and an
  `env` name that holds `=`, which the program would read as another name,
  `` illegal environment variable name: `B=C` ``.
- **Output is text.** Captured output is read as a [text file](files-and-processes.md#text-files)
  is: it must be UTF-8, or the call raises `OSError` with the kind `INVALID_DATA`, and `"\r\n"` and
  `"\r"` read as `"\n"`. `text=True` may be written and changes nothing. Captured output is held in
  memory whole.
- **Output stays in order.** Anything `print` still holds is written out before the program
  starts, so this program's output so far comes before the other program's.
- **The call borrows its arguments.** The list, the `dict` and the text are read, not moved, and
  can be used after the call.
- **A keyword is written or left out.** `input=None` means what leaving `input` out means.
  Passing a value that may be `None`, such as a `str | None`, is not built yet: test it first and
  call with the keyword only where there is a value.
- **A timeout ends the program, not what it started.** Programs the ended program started
  itself keep running, and a `timeout` call does not wait for them or read what they write.
- **`env` replaces the environment.** With `env`, the program is looked up on the `PATH` the
  `dict` gives, and on the system's default when it gives none.

### A program that must succeed

`subprocess.check_output(args)` gives what a program wrote, and raises a
`subprocess.CalledProcessError` when it ended with a status other than 0:

```python
import subprocess


def main() -> Raises[None, OSError | subprocess.CalledProcessError]:
    version = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    print(version)
```

| Call | Gives |
| --- | --- |
| `subprocess.check_output(args)` | the program's output, a `str`; what it writes to standard error is passed on when it ends |
| `subprocess.check_call(args)` | 0; the program writes where this one does |
| `result.check_returncode()` | nothing, for the result of any `subprocess.run` |

The error has Python's fields `returncode`, `cmd`, `output` and `stderr`, and prints as Python's
does: `Command '['ls', 'none']' returned non-zero exit status 2.` For a program that a signal ended
it says `died with signal 9.`, where Python also names the signal. `check_output` takes no keyword but
`text=True`, which changes nothing; with others, call `run` and then `check_returncode`.

### Differences from Python

Three things differ from Python. `stdout` and `stderr` are `""` when output is not captured,
where Python gives `None`, so `result.stdout.strip()` needs no test first. A timeout raises
`OSError`, where Python raises `subprocess.TimeoutExpired`. And only the keywords above exist:
`stdin`, `stdout`, `stderr`, `encoding` and the rest of Python's are errors that say so.
