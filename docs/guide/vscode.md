# Coding Baryon in VS Code

This page sets up Visual Studio Code for Baryon and walks through a first program in it: install
the extension, open a program's folder, write code with errors underlined as you type, read types
and documentation on hover, then run, test and debug it from the editor's own terminal. It takes
about fifteen minutes.

Like the [beginner's guide](README.md), every program here is built and run in CI exactly as
written, and every output shown is what the command printed. If a step does not work for you,
that is a bug: please [open an issue](https://github.com/Baryon-Lang/Baryon/issues).

`baryon check` and the editor's diagnostics cover the whole language, but `baryon run` builds only
part of it; [What works and what is coming](../reference/status.md)
lists which part. It is tested on macOS (Apple silicon) and Linux; Windows is not supported yet.

## 1. What you need

| Tool | How to get it |
| --- | --- |
| `baryon` and `clang` | Follow [Install Baryon](install.md) until `baryon --version` prints a version |
| [VS Code](https://code.visualstudio.com) 1.82 or later | Download it from its home page |

## 2. Find the full path of `baryon`

The extension needs to know where `baryon` is. In a terminal, run:

```sh
command -v baryon
```

It prints the full path. Copy it; step 4 uses it.

| How you installed | What it prints |
| --- | --- |
| From a download, on a Mac | `/Users/<you>/.local/baryon/baryon` |
| From a download, on Linux | `/home/<you>/.local/baryon/baryon` |
| Built from source | The clone's folder, then `/target/debug/baryon` |

## 3. Install the extension

The extension is not on the Visual Studio Marketplace. Each release carries it as a file,
`baryon-<version>.vsix`.

1. Open the [releases page](https://github.com/Baryon-Lang/Baryon/releases) and download
   `baryon-1.0.0.vsix` from the release's **Assets** list.
2. In VS Code, open the Extensions view: the icon of four squares in the bar on the left.
3. Click the `...` at the top right of that view and choose **Install from VSIX...**.
4. Pick the file you downloaded. A notification says the extension is installed.

To package the extension from source instead, see the
[extension's README](../../editors/vscode/README.md#install).

## 4. Point the extension at `baryon`

1. Open the settings: **Code > Settings... > Settings** on macOS, **File > Preferences >
   Settings** elsewhere.
2. Type `baryon path` in the search box at the top.
3. In the box under **Baryon: Path**, replace `baryon` with the full path from step 2, such as
   `/Users/<you>/.local/baryon/baryon`. Write the path out in full: `~` is not understood here.
4. Open the Command Palette (`Cmd+Shift+P`, or `Ctrl+Shift+P` elsewhere), type `reload window`
   and press Enter. The extension starts `baryon` once per window, so a new path takes effect
   only after this.

Why a full path: the default, `baryon`, works only if VS Code itself can find `baryon` on its
`PATH`, and an editor started from the Dock or a launcher often does not see the `PATH` your
shell sets.

## 5. Open a program's folder

A Baryon program is a package: a folder of `.byn` files, one of them `main.byn` with a function
`main`. The extension checks the folder you open as one package, so always open the program's
own folder, not a folder above it.

1. Make an empty folder named `pendulum`, anywhere you keep your work.
2. In VS Code, choose **File > Open Folder...** and pick `pendulum`.
3. If VS Code asks whether you trust the authors of the folder, answer yes. The extension does
   not run in restricted mode.
4. Open a terminal inside the editor with **Terminal > New Terminal**. It starts in the folder
   you opened; `pwd` prints that folder's path. Every command on this page is typed here.

## 6. Write a program

A pendulum swings back and forth with a period that, for small swings, is close to
2&pi;&radic;(L/g). This program checks that formula against a simulation. Create
`period.byn` in the folder with **File > New File...**:

File `pendulum/period.byn`:

```python
"""The period of a pendulum, from a simulation and from the small-angle formula."""

from math import sin, sqrt

G: Final = 9.81
PI: Final = 3.141592653589793


def simulated(length: f64, angle: f64, dt: f64) -> f64:
    """The period, in seconds, of a pendulum `length` metres long released at `angle` radians.

    Steps the equation of motion until the pendulum first reaches the bottom, which takes a
    quarter of a period.
    """
    theta = angle
    omega = 0.0
    time = 0.0
    while theta > 0.0:
        omega -= G / length * sin(theta) * dt
        theta += omega * dt
        time += dt
    return 4.0 * time


def small_angle(length: f64) -> f64:
    """The small-angle period, 2 pi sqrt(L / g), in seconds."""
    return 2.0 * PI * sqrt(length / G)
```

The bottom right of the window shows **Baryon** as the file's language. Keywords, strings and
numbers are colored as in Python, and Baryon's own names, such as `f64`, `Final`, `Array` and
`prange`, are colored as types and built-in functions. Typing `:` at the end of a `def` or `while`
line and pressing Enter indents the next line, and **Toggle Line Comment** (`Cmd+/` or `Ctrl+/`)
comments with `#`.

Now the program's entry point. Type this into a new file `main.byn`, and on purpose misspell
`length` in the second-to-last line:

File `pendulum/main.byn`:

```python
import period


def main():
    for i in range(1, 4):
        length = 0.5 * i
        swing = period.simulated(length, 0.1, 0.0001)
        formula = period.small_angle(lenght)
        print(f"{length:.1f} m: simulated {swing:.3f} s, formula {formula:.3f} s")
```

As soon as you stop typing, `lenght` is underlined in red. Hover over it to read the error, or open
the Problems view (**View > Problems**) to see every error in the package. Save the file and
type `baryon check .` in the terminal: it prints the same error. Run from the folder above, as
this page's checks do, that is:

```text
$ baryon check pendulum
error: undefined name `lenght`
 --> main.byn:8:38
  |
8 |         formula = period.small_angle(lenght)
  |                                      ^^^^^^ not defined in this scope

checked 2 file(s): 1 error(s)
```

Fix the spelling and the underline and the Problems entry disappear at once. The terminal is
different: `baryon` reads the saved file, so save the fix before running a command again.

File `pendulum/main.byn`:

```python
import period


def main():
    for i in range(1, 4):
        length = 0.5 * i
        swing = period.simulated(length, 0.1, 0.0001)
        formula = period.small_angle(length)
        print(f"{length:.1f} m: simulated {swing:.3f} s, formula {formula:.3f} s")
```

The editor knows what every name is, too. Hover over `simulated` in `period.simulated(...)`: a
box shows its signature and its documentation string, as `baryon doc` writes it.

```text
def simulated(length: f64, angle: f64, dt: f64) -> f64

The period, in seconds, of a pendulum `length` metres long released at `angle` radians.
...
```

The editor answers seven more questions about the code:

- **What type is this?** Hover over `swing`: the box shows `swing: f64`, the type the compiler
  worked out, although the program never wrote one. The same type is shown, greyed, right after
  the name where `swing` is first assigned. That is an inlay hint; the `editor.inlayHints.enabled`
  setting turns them off.
- **Where is this defined?** Put the cursor on `simulated` and press `F12`, or `Cmd`-click it
  (`Ctrl`-click outside macOS): `period.byn` opens at the `def` line. It works on variables,
  constants, fields, methods and enum members too, in whichever file of the package defines them.
- **What can I write here?** Type `period.` on a new line inside the loop: the editor offers
  what `period` defines, `G`, `PI`, `simulated` and `small_angle`, each with its type or
  signature. After a struct value and a dot it offers the struct's fields and methods, after an
  enum's name its members, and anywhere else every name in scope. Delete the line again before
  going on.
- **What does this function take?** Type `period.simulated(` on a new line inside the loop: the
  editor shows the signature with `length: f64` marked, and after each comma the next parameter.
  Delete the line again before going on.
- **Where is this used?** Put the cursor on `small_angle` and press `Shift+F12`: the editor lists
  every place the program names it, in every file. It works on a field, a method, a parameter and
  `sqrt` too.
- **Can I rename this?** Put the cursor on a variable, a function, a parameter, a field or a method
  and press `F2`: every place the program names it changes, in every file, and nothing else does.
  A new name already in use there is refused with a message.
- **Can you correct this for me?** Put the cursor on an underlined mistake and press `Cmd+.`
  (`Ctrl+.` outside macOS): where the message says exactly what to write, the editor offers to write
  it. Try it with `print(sqrt(2.0))` on a new line of `main`: it offers
  **Add `from math import sqrt`**. Undo the change before going on.

## 7. Run it

1. Save both files: `Cmd+S` on macOS, `Ctrl+S` elsewhere, in each. A dot on a file's tab, where
   the close button usually is, means it has changes that are not saved. `baryon` reads the
   files on disk, so it does not see an edit until you save it.
2. Click in the terminal you opened in step 5, or open one with **Terminal > New Terminal**.
3. Type `baryon run .` and press Enter. The `.` means "the folder I am in", which is the
   program's folder.

It prints three lines. The checks of this page run the same command from the folder above, by
the folder's name:

```text
$ baryon run pendulum
0.5 m: simulated 1.419 s, formula 1.419 s
1.0 m: simulated 2.007 s, formula 2.006 s
1.5 m: simulated 2.458 s, formula 2.457 s
```

`baryon run` compiled the package to machine code with `clang` and ran it. For a 0.1 radian swing,
the simulation and the formula agree to a millisecond.

After each edit, save and run `baryon run .` again; the up arrow in the terminal brings the
command back. To skip even that, leave `baryon watch --run . ./program` running in the
terminal: each time you save a file it builds the program again, as the file `program`, and runs
it, until you stop it with `Ctrl+C` ([`baryon watch`](../reference/commands.md#baryon-watch)).

## 8. Test it

A test is a function marked `@test` that takes no arguments; it passes if it returns and fails if
an `assert` in it fails. Put the tests in their own file `tests.byn`:

File `pendulum/tests.byn`:

```python
import period


@test
def test_small_swings_match_the_formula():
    difference = period.simulated(1.0, 0.01, 0.0001) - period.small_angle(1.0)
    assert -0.001 < difference < 0.001, "the simulation disagrees with the formula"


@test
def test_wide_swings_are_slower():
    assert period.simulated(1.0, 1.0, 0.0001) > period.small_angle(1.0)
```

In the terminal, `baryon test .` runs them:

```text
$ baryon test pendulum
running 2 tests
test tests.test_small_swings_match_the_formula ... ok
test tests.test_wide_swings_are_slower ... ok

test result: ok. 2 passed; 0 failed
```

The second test is the physics the formula leaves out: a pendulum released at 1 radian swings more
slowly than the small-angle formula says. [Tests](../reference/tests.md) has the details of the
test runner.

## 9. Run and test from the editor

To run and test without typing commands, add a file `.vscode/tasks.json` to the package folder:

```json
{
  "version": "2.0.0",
  "tasks": [
    {
      "label": "baryon run",
      "type": "process",
      "command": "${config:baryon.path}",
      "args": ["run", "${workspaceFolder}"],
      "group": { "kind": "build", "isDefault": true },
      "problemMatcher": []
    },
    {
      "label": "baryon test",
      "type": "process",
      "command": "${config:baryon.path}",
      "args": ["test", "${workspaceFolder}"],
      "group": { "kind": "test", "isDefault": true },
      "problemMatcher": []
    }
  ]
}
```

**Terminal > Run Build Task** (`Cmd+Shift+B` or `Ctrl+Shift+B`) now runs the program, and
**Terminal > Run Task... > baryon test** runs the tests. Both use the program you set in
**Baryon: Path**.

One test needs no task: a **Run test** link sits above each function decorated `@test`. Click
it and the extension runs `baryon test -k <module>.<name>` in the terminal panel, so you see
that test's result alone (and any test whose name contains it, as `-k` matches part of a name).

## 10. Debug it

A debug build keeps a line table, which tells a debugger which `.byn` line each machine
instruction came from. So `lldb` or `gdb` can stop at a line, step line by line, and show the
chain of calls that led there, with your files open in the editor.

Install a debugger extension: **CodeLLDB** (`vadimcn.vscode-lldb`) on Linux or macOS, which
brings its own `lldb`. Add a task that builds the program, beside the two of step 9 in
`.vscode/tasks.json`:

```json
    {
      "label": "baryon build",
      "type": "process",
      "command": "${config:baryon.path}",
      "args": ["build", "${workspaceFolder}", "${workspaceFolder}/program"],
      "problemMatcher": []
    }
```

Then add `.vscode/launch.json`, which builds and starts the program under the debugger:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "name": "Debug Baryon program",
      "type": "lldb",
      "request": "launch",
      "program": "${workspaceFolder}/program",
      "cwd": "${workspaceFolder}",
      "preLaunchTask": "baryon build"
    }
  ]
}
```

VS Code lets you set breakpoints only in languages a debugger has declared, and none declares
Baryon yet, so turn on **Debug: Allow Breakpoints Everywhere** (`"debug.allowBreakpointsEverywhere":
true` in your settings). Now click left of a line number in `period.byn` to set a breakpoint and
press `F5`: the program stops there, **Step Over** (`F10`) and **Step Into** (`F11`) move a line
or a call at a time, and the **Call Stack** view shows each `.byn` function and line on the way.

If you prefer `gdb`, use Microsoft's **C/C++** extension instead, with `"type": "cppdbg"`,
`"MIMode": "gdb"` and the same `program` and `preLaunchTask`.

What it does not show yet: the **Variables** view is empty, because the compiler writes where each
line is but not where each variable lives. Print a value with `print` while that is missing.

## Troubleshooting

| What you see | Why, and the fix |
| --- | --- |
| The terminal still shows an error you have fixed | `baryon` reads files from disk, in the folder you name. Check three things. A dot on the file's tab means the fix is not saved: press `Cmd+S` or `Ctrl+S`. `pwd` in the terminal must print the folder VS Code has open; if not, open a new terminal with **Terminal > New Terminal**. Right-click the file's tab and choose **Copy Path**: if that path is not inside the folder `pwd` printed, you are editing another copy of the file |
| The terminal says `command not found` for `baryon` | VS Code was started before `baryon` was put on the `PATH`. Quit VS Code completely and start it again. If a terminal outside VS Code says the same, do the "Tell the shell" step of [Install Baryon](install.md) again |
| ``error: the package has no `main` function to run`` | The folder you named has no `main.byn` with a `main` function. With `baryon run .`, the terminal is in the wrong folder: `pwd` shows which |
| The language in the bottom right says **Python** or **Plain Text** for a `.byn` file | The extension is not installed or not enabled; check the Extensions view. If your settings map `*.byn` to `python` in `files.associations`, remove that line |
| A notification says **Could not start `baryon lsp`** | **Baryon: Path** does not name the program. Set it to the full path from step 2 and reload the window, as step 4 says |
| Highlighting works but no error is ever underlined | The folder you opened is not the package. Open the folder that holds `main.byn`, or make the package the first folder of a multi-root workspace |
| Underlines stay after you fix the code, or the server stopped | Open **View > Output** and pick **Baryon** in the list to read the server's log, then run **Developer: Reload Window** from the Command Palette. If the server crashed, please open an issue with that log |
| You changed **Baryon: Path** and nothing happened | The server starts once per window; run **Developer: Reload Window** from the Command Palette |
| `baryon run` says `` `clang` was not found `` or `` `clang` is version 14 `` | Install `clang` 15 or newer: step 2 of [Install Baryon](install.md) |
| `baryon run` says the runtime library `libruntime.a` is missing | `baryon` was moved or copied away from `libruntime.a`. [Install Baryon](install.md#troubleshooting) says how to put them together again |
| `baryon run` reports an error that says `the compiler cannot handle ... yet` | The program is valid Baryon that the compiler cannot build yet. [What works and what is coming](../reference/status.md) lists what does |
| `.byn` files show a blank page or another icon, not the Baryon logo | A file icon theme draws its own icons and does not know `.byn`. Pick **Seti** or **None** with **File > Preferences > Theme > File Icon Theme**; the [extension's README](../../editors/vscode/README.md#icons) explains |

## Where to go next

- The [beginner's guide](README.md) goes further: types, errors, structs, `InOut` parameters and
  arrays, with a mass-on-a-spring simulation.
- [What works and what is coming](../reference/status.md) says what the compiler builds in this
  release.
- The [extension's README](../../editors/vscode/README.md) explains how it highlights and which
  names it colors.
- Found a bug or something unclear? Please
  [open an issue](https://github.com/Baryon-Lang/Baryon/issues).
