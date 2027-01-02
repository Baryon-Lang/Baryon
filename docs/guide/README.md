# Beginner's guide

This guide takes you from nothing to a tested physics program in Baryon: install the tool, run a
first program, let the compiler catch a mistake, write tests, and simulate a mass on a spring. It
assumes you can read Python; it does not assume you know Rust, C or Fortran. If you have never
programmed, start with the book [Baryon Basics](basics/README.md) instead.

Everything here runs today. Every program in this guide is built and run in CI exactly as written,
and every output shown is what the command printed, so if a step does not work for you, that is a
bug: please open an issue. The compiler does not build the whole language yet;
[What works and what is coming](../reference/status.md) lists what it does.

Before you start, [Install Baryon](install.md) puts `baryon` on your machine in about five
minutes. This guide is then the first of the pages below, which together teach how to code in
Baryon. Read the first seven in order; after them, take the ones for the work you do:

| Page | What it teaches |
| --- | --- |
| Beginner's guide, this page | A first program, compiler errors, a physics program in modules, and tests |
| [Coming from Python](coming-from-python.md) | Python's official tutorial, chapters 3 to 10, with each program written in Python and in Baryon and what had to change |
| [A tour of the language](language-tour.md) | Values, strings and collections; structs, enums and unions; generics and traits; who owns a value; errors; modules |
| [How strict the compiler is](compiler-checks.md) | Every error a Python habit meets first, with its message and the fix: types, `None`, every path, errors, classes and modules, features not built yet |
| [Ownership errors and how to fix them](ownership-rules.md) | Moves, read-only parameters, one change at a time, loop variables, functions as arguments and parallel loops, each error with its message and the fix |
| [What is checked when a program runs](runtime-checks.md) | Index bounds, integer overflow and the other checks that wait for values, and what a panic prints |
| [Arrays and numbers](arrays-and-numbers.md) | `Array`, parallel and vector loops, `math`, exact sums, random numbers, `linalg`, `fft` and `stats` |
| [Coming from NumPy](numpy.md) | NumPy code beside the Baryon that does the same: making arrays, slicing, broadcasting, reductions, and what is not built yet |
| [NumPy's quickstart, line by line](numpy-quickstart.md) | Each line of NumPy's quickstart beside what you write in Baryon, for looking one up |
| [NumPy's and pandas's beginner guides, line by line](beginner-guides.md) | Each line of "the absolute basics for beginners" and "10 minutes to pandas", with what you type here and what differs |
| [pandas's getting started tutorials, line by line](pandas-tutorials.md) | The ten tutorials with the Titanic and air-quality tables, the same way |
| [Data, files and plots](data-files-and-plots.md) | `DataFrame`, files and paths, text tables and `.npy`, NetCDF, HDF5 and FITS, compression, and plots with `byplot` |
| [Tables and files](tables-and-files.md) | A table from a file and back, in six programs: sales by month, an export with other commas, no headings, a folder of logs, dates in Parquet, FITS and HDF5 |
| [A worked analysis with DataFrame](dataframes.md) | One pandas analysis written again in Baryon, from a CSV file with missing values to a CSV file, and how fast `DataFrame` runs beside pandas and Polars |
| [SciPy's user guide, line by line](scipy-guide.md) | Each line of SciPy's user guide, from integration to image processing, with what you type here and what differs |
| [Special functions](special-functions.md) | `scipy.special`'s functions: probability, elliptic integrals, Bessel functions and Gauss quadrature; moving from SciPy; speed against SciPy |
| [Integration](integration.md) | `scipy.integrate`'s functions: `quad`, integrating samples, differential equations with `solve_ivp` and DOP853; moving from SciPy; speed against SciPy |
| [Astronomy with AstroBaryon](astronomy.md) | AstroPy's jobs in Baryon: plan a night's observation, write times in every scale, turn a redshift into distances, each beside its AstroPy version |
| [Measuring with AstroBaryon](astronomy-measurements.md) | Find, centre and measure the stars in an image and fit one, then write a log's times in other formats and a spectral line in other units, each beside its AstroPy and Photutils version |
| [Photometry with Photutils-Baryon](astronomy-photometry.md) | Photutils' user-guide tasks: take away an uneven sky and measure every source, measure stars given by their place on the sky, follow a star's light outward and fit ellipses to a galaxy, each beside its Photutils version |
| [A Photutils script in Baryon: stars](photutils-stars.md) | Three whole Photutils programs brought over with as few changes as possible, circles with a local sky, PSF photometry with a shape built from the image and a crowded field, and a table of what has to change |
| [A Photutils script in Baryon: galaxies](photutils-galaxies.md) | Three more: from pixels to a catalog, the isophotes of a galaxy, and a radial profile with a curve of growth |
| [Choosing how to measure](astronomy-choices.md) | The choices in photometry: which point a coordinate names, one sky or a map of it, five ways to centre a star, widths and curves of growth, images of different sharpness, stars that must be fitted together, and what makes it fast, each beside its Photutils version |
| [Line up and stack a night's frames](astronomy-align.md) | Find the stars in five exposures, match them, move each frame onto the first and stack them, leaving out one of another field |
| [Calibrated frames, crowded stars and spectra](astronomy-calibration.md) | Turn a raw camera frame into light with an error for every pixel, measure stars that overlap by fitting the shape of a star, fit a galaxy's emission lines with your own model joined to others, and draw a finding chart with sky axes, each beside its AstroPy and Photutils version |
| [Look at a FITS image and measure a star](astronomy-viewer.md) | A FITS viewer in a window: stretch and limits, zoom, the place in the sky under the mouse, and a star's flux on a click |
| [Pictures and windows](pictures-and-windows.md) | From one photograph to a small picture editor in a window, in six programs: a picture for the web, a sheet of many, words, a cut-out, an array in a window |
| [Coming from Pillow](coming-from-pillow.md) | The jobs of Pillow's tutorial as Baryon programs: a folder of thumbnails, cutting and joining, colours, animations, and what is written another way |
| [Coming from scikit-image](coming-from-scikit-image.md) | The jobs of scikit-image's tutorials as Baryon programs: thresholds, objects found and measured, edges, touching things parted, and dull pictures made clear |
| [Coming from AstroPy's tables](astropy-tables.md) | AstroPy's guide to data tables section by section: what to write for each thing it does, what works in another way, and what is not here |
| [Coming from GIMP](coming-from-gimp.md) | Which call does the work of each entry in GIMP's menus, from Levels to Fuzzy Select, what is not here, and a picture brightened in its dark parts only |
| [Three worked examples, timed](worked-examples.md) | The giant planets, the area of the Mandelbrot set and a year of weather stations, each beside the same program in Python, with how long each takes |
| [Ten everyday astronomy programs](astronomy-examples.md) | Short jobs, each beside its AstroPy version: stack a night's frames, follow a star, match a catalog, plan an observation, a color-magnitude diagram, a color picture, a spectral line, a period, a table with units and a cutout |
| [From a raw frame to a catalog](astronomy-survey.md) | One image measured from start to finish by an astronomer who knows Photutils: take the sky away, find and split the sources, measure and fit them, and check the answer against the stars that were drawn, beside the Photutils program |

[Coding Baryon in VS Code](vscode.md) sets up an editor alongside them.
[Sharing a program you built](sharing-programs.md) says which notices go with one you give away.

## 1. Install `baryon`

[Install Baryon](install.md) has the steps for macOS and Linux, from a download or from source,
and takes about five minutes. Come back here when `baryon --version` prints a version.

## 2. A first program

A Baryon program is a folder of `.byn` files, called a package. It starts at the function `main`
in the file `main.byn`. Make a folder `hello` with this file; if you made it on the install page,
add the last line:

File `hello/main.byn`:

```python
def main():
    print("Hello, Baryon!")
    print("1 + 2 =", 1 + 2)
```

Run the program with `baryon run` and the name of its folder, from the folder above it:

```text
$ baryon run hello
Hello, Baryon!
1 + 2 = 3
```

Every command in this guide is written that way, so keep the guide's program folders, `hello`,
`ball` and `spring`, side by side in one folder and run the commands from there. Inside a
program's folder, the same command is `baryon run .`.

`baryon run` compiled the program to machine code and ran it. Run it again without a change and it
starts at once ([why](../reference/commands.md#the-kept-program)). For an executable of your own,
use `baryon build hello hello/program` instead, then run `hello/program`.

Both make a *debug build*, which compiles quickly but is not optimized. When a program runs long
enough to wait for, such as a big simulation, add `--release`: `baryon run --release hello`
takes longer to compile and runs up to ten times faster, with the same results
([Debug and release builds](../reference/commands.md#debug-and-release-builds)).

Every Baryon file is valid Python syntax, so any editor's Python mode highlights it. In VS Code,
the Baryon extension also underlines the compiler's errors as you type;
[Coding Baryon in VS Code](vscode.md) sets it up.

## 3. Numbers, functions and loops

How long does a ball take to fall 10 metres? Here is a simulation that steps time forward in small
increments until the ball reaches the ground:

File `ball/main.byn`:

```python
G: Final = 9.81


def fall(height: f64, dt: f64) -> f64:
    """How long, in seconds, a ball dropped from `height` metres takes to reach the ground."""
    position = height
    velocity = 0.0
    time = 0.0
    while position > 0.0:
        velocity -= G * dt
        position += velocity * dt
        time += dt
    return time


def main():
    for i in range(1, 4):
        height = 10.0 * i
        print(f"from {height:4.1f} m: {fall(height, 0.001):.2f} s")
```

```text
$ baryon run ball
from 10.0 m: 1.43 s
from 20.0 m: 2.02 s
from 30.0 m: 2.47 s
```

It reads as Python, with three differences that make it fast:

- **Every parameter has a type.** `f64` is a 64-bit floating-point number, Python's `float`;
  `i64` is a 64-bit integer, Python's `int`, and you may write `float` and `int` if you prefer.
  Knowing the types is what lets the compiler keep numbers in registers instead of boxing them.
- **Local variables need no types.** `position`, `velocity` and `time` take the type of their
  first value, `f64`, and keep it.
- **`G: Final = 9.81` is a constant**, computed by the compiler. A file holds only constants,
  functions and classes; there are no global variables.

Numbers mix as in Python: `10.0 * i` multiplies a float by the integer `i` and gives a float.
f-strings format numbers with Python's format specifications, such as `:4.1f`. The string right
after `def` documents the function, as in Python; `baryon doc` turns those into pages.

## 4. Let the compiler catch mistakes

Suppose you forget the time step when calling `fall`:

File `ball/main.byn`:

```python
G: Final = 9.81


def fall(height: f64, dt: f64) -> f64:
    """How long, in seconds, a ball dropped from `height` metres takes to reach the ground."""
    position = height
    velocity = 0.0
    time = 0.0
    while position > 0.0:
        velocity -= G * dt
        position += velocity * dt
        time += dt
    return time


def main():
    for i in range(1, 4):
        height = 10.0 * i
        print(f"from {height:4.1f} m: {fall(height):.2f} s")
```

Python would start the program and fail when it reached that line. Baryon finds the mistake
before anything runs. `baryon check` reports every problem in a package without building it,
which makes it the quickest way to find mistakes as you write:

```text
$ baryon check ball
error: `fall` is missing the argument `dt`
  --> main.byn:19:40
   |
19 |         print(f"from {height:4.1f} m: {fall(height):.2f} s")
   |                                        ^^^^^^^^^^^^ missing arguments

checked 1 file(s): 1 error(s)
```

Each message names the file, line and column, and points at the code. Here a default value is the
better fix, so that callers who do not care about the time step need not pass one. A parameter
with a default, as in Python, may be left out:

File `ball/main.byn`:

```python
G: Final = 9.81


def fall(height: f64, dt: f64 = 0.001) -> f64:
    """How long, in seconds, a ball dropped from `height` metres takes to reach the ground."""
    position = height
    velocity = 0.0
    time = 0.0
    while position > 0.0:
        velocity -= G * dt
        position += velocity * dt
        time += dt
    return time


def main():
    for i in range(1, 4):
        height = 10.0 * i
        print(f"from {height:4.1f} m: {fall(height):.2f} s")
```

```text
$ baryon check ball
checked 1 file(s): 0 error(s)
```

```text
$ baryon run ball
from 10.0 m: 1.43 s
from 20.0 m: 2.02 s
from 30.0 m: 2.47 s
```

## 5. A mass on a spring

A mass of 1 kg on a spring of stiffness `k` oscillates. The velocity Verlet method steps it
through time, and keeps its energy almost constant over millions of steps, which is why molecular
dynamics codes use it. This program is bigger, so it gets a package of two modules: the physics
in `physics/oscillator.byn`, and `main.byn` to run it.

File `spring/physics/oscillator.byn`:

```python
"""A mass on a spring, stepped with the velocity Verlet method."""


class State(Struct, Copy):
    """Where the mass is, in metres, and how fast it moves, in metres per second."""

    position: f64
    velocity: f64

    def energy(self, stiffness: f64) -> f64:
        """The total energy, kinetic plus potential, for a mass of 1 kg."""
        kinetic = 0.5 * self.velocity * self.velocity
        return kinetic + 0.5 * stiffness * self.position * self.position


class Unstable(Exception):
    """The time step is too long for the spring: the method would blow up."""

    dt: f64


def step(state: InOut[State], stiffness: f64, dt: f64):
    """Advances `state` by one time step `dt`."""
    acceleration = -stiffness * state.position
    state.position += state.velocity * dt + 0.5 * acceleration * dt * dt
    new_acceleration = -stiffness * state.position
    state.velocity += 0.5 * (acceleration + new_acceleration) * dt


def simulate(
    start: State, stiffness: f64, dt: f64, steps: i64
) -> Raises[Array[f64, 1], Unstable]:
    """The position after each of `steps` time steps, starting from `start`."""
    if stiffness * dt * dt >= 4.0:
        raise Unstable(dt)
    state = start
    positions = Array.zeros(steps)
    for i in range(steps):
        step(state, stiffness, dt)
        positions[i] = state.position
    return positions
```

File `spring/main.byn`:

```python
from physics.oscillator import State, Unstable, simulate


def main():
    try:
        positions = simulate(State(1.0, 0.0), 4.0, 0.01, 400)
        for i in range(0, len(positions), 50):
            print(f"t = {0.01 * (i + 1):4.2f} s   x = {positions[i]:+.4f} m")
    except Unstable as error:
        print(f"a time step of {error.dt} s is too long")
```

```text
$ baryon run spring
t = 0.01 s   x = +0.9998 m
t = 0.51 s   x = +0.5234 m
t = 1.01 s   x = -0.4343 m
t = 1.51 s   x = -0.9926 m
t = 2.01 s   x = -0.6383 m
t = 2.51 s   x = +0.3029 m
t = 3.01 s   x = +0.9656 m
t = 3.51 s   x = +0.7405 m
```

The mass starts at 1 m and swings through `-1` m and back with a period of π seconds, as
`x = cos(2t)` predicts for `k = 4`. Four new ideas carry the program:

- **Structs.** `class State(Struct, Copy)` declares a record of named fields, like a Python
  dataclass, stored as two consecutive `f64`s with no object header. `Copy` makes assigning one
  copy it, as a number is copied.
- **`InOut` parameters.** Arguments are borrowed read-only by default, so a function cannot change
  its caller's values by surprise. `step` takes `InOut[State]` because changing the state is its
  job, and its signature says so.
- **Arrays.** `Array.zeros(steps)` makes an array of `steps` floats, and `positions[i]` indexes it.
  Every index is checked: an index out of range stops the program with a message instead of
  reading the wrong memory.
- **Errors.** `simulate` can fail, and its return type says so: `Raises[Array[f64, 1], Unstable]`
  returns an array or raises `Unstable`. `raise` and `try`/`except` work as in Python, and the
  compiler checks that every error a call can raise is handled somewhere.

## 6. Tests

A test is a function decorated `@test`, with no parameters, that checks what it expects with
`assert`. Tests can sit in the file of the code they check or, as here, in a file of their own.
Velocity Verlet should conserve energy, and `simulate` should refuse a time step that is too
long, so add a file `tests.byn` with a test for each:

File `spring/tests.byn`:

```python
from physics.oscillator import State, Unstable, simulate, step


@test
def test_energy_is_conserved():
    state = State(1.0, 0.0)
    before = state.energy(4.0)
    for i in range(1000):
        step(state, 4.0, 0.01)
    drift = state.energy(4.0) - before
    assert -1e-4 < drift < 1e-4, "energy drifted"


@test
def test_long_steps_are_refused():
    try:
        positions = simulate(State(1.0, 0.0), 4.0, 1.5, 10)
        assert False, "a step of 1.5 s should be refused"
    except Unstable as error:
        assert error.dt == 1.5
```

`baryon test` builds every test in the package and runs each in its own process, so one failure
cannot stop the others:

```text
$ baryon test spring
running 2 tests
test tests.test_energy_is_conserved ... FAILED
test tests.test_long_steps_are_refused ... ok

failures:

---- tests.test_energy_is_conserved ----
panic: assertion failed: energy drifted
  --> tests.byn:11:5
backtrace, most recent call last:
  ...

test result: FAILED. 1 passed; 1 failed
```

The failed `assert` prints its message and its line, followed by a backtrace of the
calls that led there, shown here as `...`. Did the method fail, or the test? The energy of a
Verlet integrator does not stay exactly constant: it wobbles by up to about `(ω dt)² / 4` of the
total, where `ω = √k` is 2 rad/s here, so by about `2e-4` J of 2 J. The method is fine; the
tolerance was too tight. Change the first test's last line to allow for it:

File `spring/tests.byn`:

```python
from physics.oscillator import State, Unstable, simulate, step


@test
def test_energy_is_conserved():
    state = State(1.0, 0.0)
    before = state.energy(4.0)
    for i in range(1000):
        step(state, 4.0, 0.01)
    drift = state.energy(4.0) - before
    assert -1e-3 < drift < 1e-3, "energy drifted"


@test
def test_long_steps_are_refused():
    try:
        positions = simulate(State(1.0, 0.0), 4.0, 1.5, 10)
        assert False, "a step of 1.5 s should be refused"
    except Unstable as error:
        assert error.dt == 1.5
```

```text
$ baryon test spring
running 2 tests
test tests.test_energy_is_conserved ... ok
test tests.test_long_steps_are_refused ... ok

test result: ok. 2 passed; 0 failed
```

`baryon test` exits with status 0 when every test passes and 1 when one fails, so a CI job can run
it as it is. [Tests](../reference/tests.md) has the details.

To run only some tests, give `-k` and part of their name, as pytest's `-k` does:

```text
$ baryon test -k long spring
running 1 test
test tests.test_long_steps_are_refused ... ok

test result: ok. 1 passed; 0 failed; 1 filtered out
```

While you work, `baryon watch` rebuilds a package each time you save one of its files, and with
`--run` runs it too, so the result of an edit is on screen a moment after you save:

```sh
baryon watch --run spring spring/program
```

It keeps watching until you stop it with `Ctrl-C`.
[The `baryon` command](../reference/commands.md#baryon-watch) has the details.

## Where to go next

- [A tour of the language](language-tour.md) is the next page of this guide: the rest of the
  language, a section at a time.
- [Coding Baryon in VS Code](vscode.md) sets up the editor, with errors underlined as you type and
  tasks that run and test a package.
- [How strict the compiler is](compiler-checks.md) shows the errors a Python habit meets first,
  with each message and its fix.
- [Differences from Python](../reference/differences-from-python.md) lists every place a Python
  programmer will be surprised, with the reason.
- [Values and references](../reference/values-and-references.md) explains borrowing, `InOut`
  and moves, the one part of Baryon with no Python equivalent.
- [Arrays](../reference/arrays.md) covers `Array` and `Fixed`, the types numeric code is built
  on.
- The [example programs](../examples/README.md) are larger programs that build and run today:
  molecular dynamics, a heat equation solver, conjugate gradient, Runge-Kutta and Monte Carlo.
  [What works and what is coming](../reference/status.md) says what else the compiler builds.
- The [language reference](../reference/README.md) defines everything else.
