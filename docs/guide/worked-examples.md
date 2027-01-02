# Three worked examples, timed

Three whole programs, one from physics, one from mathematics and one from data, each written in
Baryon, in plain Python, and with NumPy or pandas. All the versions of an example print the same
numbers, so what is left to compare is how they read and how long they take.

| Example | What it shows |
| --- | --- |
| [The giant planets](#physics-the-giant-planets) | A simulation: a list of structs, small vectors, a loop over time |
| [The area of the Mandelbrot set](#mathematics-the-area-of-the-mandelbrot-set) | A count over a grid: complex numbers and a loop on every core |
| [A year of weather stations](#data-a-year-of-weather-stations) | A table: a CSV file with gaps, dates, groups and means |

[How long they take](#how-long-they-take) has the times and how they were measured.

Save each program in its own folder, as the line above it says, and run it from the folder that
holds that one. The Python versions are in
[`bench/worked_examples`](../../bench/worked_examples/README.md).

## Physics: the giant planets

How long is a year on Neptune? Start the Sun and its four giant planets in a line, each planet with
the speed that would keep it on a circle, and let gravity do the rest. Two bodies pull at each
other with a force that falls with the square of the distance between them, so each of the ten
pairs changes the speeds of both its bodies, and the speeds move the places. A planet has gone
round once each time it passes from below the Sun to above it.

Distances are in astronomical units, the distance from the Earth to the Sun, times in years and
masses in masses of the Sun. In these units the constant of gravity is 4π².

File `planets/main.byn`:

```python
"""The four giant planets round the Sun, by Newton's law of gravity."""

import sys
from math import pi, sqrt

G: Final = 4.0 * pi * pi
"""The constant of gravity, in astronomical units, years and masses of the Sun."""

Pair = Fixed[f64, (2,)]
"""Two numbers that belong together: across and up."""


class Body(Struct):
    """One body: its name, mass, place and speed."""

    name: str
    mass: f64
    place: Pair
    speed: Pair


def circling(name: str, mass: f64, distance: f64) -> Body:
    """A planet started on a circle round the Sun."""
    return Body(name.copy(), mass, Pair(distance, 0.0), Pair(0.0, sqrt(G / distance)))


def solar_system() -> list[Body]:
    """The Sun and the four giant planets in a line. The Sun moves a little against the planets,
    so that the five together stay in one place."""
    bodies = [
        Body("Sun", 1.0, Pair(0.0, 0.0), Pair(0.0, 0.0)),
        circling("Jupiter", 9.548e-4, 5.203),
        circling("Saturn", 2.859e-4, 9.537),
        circling("Uranus", 4.366e-5, 19.189),
        circling("Neptune", 5.151e-5, 30.070),
    ]
    for i in range(1, len(bodies)):
        bodies[0].speed -= bodies[i].mass * bodies[i].speed
    return bodies


def pull(bodies: InOut[list[Body]], dt: f64):
    """Changes every speed by what the others' gravity does in the time `dt`."""
    for i in range(len(bodies)):
        for j in range(i + 1, len(bodies)):
            apart = bodies[j].place - bodies[i].place
            squared = apart[0] * apart[0] + apart[1] * apart[1]
            strength = G * dt / (squared * sqrt(squared))
            bodies[i].speed += strength * bodies[j].mass * apart
            bodies[j].speed -= strength * bodies[i].mass * apart


def main() -> Raises[None, ValueError]:
    years = int(sys.argv[1])
    steps_a_year = 100
    dt = 1.0 / steps_a_year
    bodies = solar_system()
    rounds = [0] * len(bodies)
    first = [0.0] * len(bodies)
    last = [0.0] * len(bodies)
    pull(bodies, dt / 2.0)
    for step in range(years * steps_a_year):
        before = [body.place[1] - bodies[0].place[1] for body in bodies]
        for i in range(len(bodies)):
            bodies[i].place += dt * bodies[i].speed
        pull(bodies, dt)
        for i in range(1, len(bodies)):
            after = bodies[i].place[1] - bodies[0].place[1]
            if before[i] < 0.0 <= after:
                time = (step + before[i] / (before[i] - after)) * dt
                if rounds[i] == 0:
                    first[i] = time
                last[i] = time
                rounds[i] += 1
    for i in range(1, len(bodies)):
        year = (last[i] - first[i]) / (rounds[i] - 1)
        print(f"{bodies[i].name:8} {rounds[i]:5} times round, {year:8.3f} years each")
```

What follows `--` is handed to the program. A thousand years:

```text
$ baryon run planets -- 1000
Jupiter     84 times round,   11.884 years each
Saturn      34 times round,   29.377 years each
Uranus      11 times round,   83.742 years each
Neptune      6 times round,  164.348 years each
```

The real years are 11.86, 29.46, 84.01 and 164.8, all within a third of a percent. What is left
comes from the start: real planets move on slightly flattened orbits and do not stand in a line.

What to notice:

- **The speeds are half a step ahead of the places.** `pull(bodies, dt / 2.0)` before the loop
  does that. It is the leapfrog method: as cheap as the simplest one, but the orbits neither grow
  nor shrink over thousands of years.
- **`Pair` is a small vector of fixed length.** `bodies[j].place - bodies[i].place` subtracts both
  coordinates at once and keeps the result in registers. Python has no such type: the plain version
  writes each line twice, for x and for y, and NumPy makes an array of two numbers for it.
- **`bodies: InOut[list[Body]]` says that `pull` changes what it is given.** Without `InOut` the
  compiler refuses the two lines that change the speeds.
- **The loop that moves the bodies goes over indices.** `for body in bodies` only lends each body
  for reading.

In plain Python the heart of the program, `pull`, reads:

```python
def pull(bodies, dt):
    """Changes every speed by what the others' gravity does in the time `dt`."""
    for i, one in enumerate(bodies):
        for other in bodies[i + 1 :]:
            x = other.x - one.x
            y = other.y - one.y
            squared = x * x + y * y
            strength = G * dt / (squared * sqrt(squared))
            one.u += strength * other.mass * x
            one.v += strength * other.mass * y
            other.u -= strength * one.mass * x
            other.v -= strength * one.mass * y
```

The NumPy version has no loop over the pairs. It lists the ten pairs once, and for each step works
on all ten together. That pays when there are thousands of pairs; with ten, starting each operation
on an array costs more than the arithmetic in it.

## Mathematics: the area of the Mandelbrot set

Take a point of the plane as a complex number `c`, start from `z = 0`, and put `z * z + c` in the
place of `z` again and again. For some points `z` runs away, and for the others it stays within 2
of 0 for ever. Those others are the Mandelbrot set. Nobody has a formula for its area. Counting
the points of a grid gives a good estimate: the area of one square of the grid, times the number of
squares whose middle stays.

The set is the same above and below the real axis, so the program counts the upper half and doubles
it. A point that has stayed for a thousand steps counts as inside.

File `mandelbrot/main.byn`:

```python
"""The area of the Mandelbrot set, by counting the points of a grid that stay near 0."""

import sys

LIMIT: Final = 1000
"""How many steps a point must stay before it counts as inside."""


def stays(c: complex) -> bool:
    """Whether `z = z * z + c`, from 0, is still within 2 of 0 after `LIMIT` steps."""
    z = 0j
    for _ in range(LIMIT):
        z = z * z + c
        if z.real * z.real + z.imag * z.imag > 4.0:
            return False
    return True


def main() -> Raises[None, ValueError]:
    n = int(sys.argv[1])
    width = 2.5 / n
    inside = 0
    for row in prange(n // 2):
        for column in range(n):
            if stays(complex((column + 0.5) * width - 2.0, (row + 0.5) * width)):
                inside += 1
    print(f"{inside} points inside, area {2.0 * inside * width * width:.5f}")
```

With 400 points across:

```text
$ baryon run mandelbrot -- 400
19320 points inside, area 1.50938
```

Careful counts on far finer grids give 1.5066.

What to notice:

- **`prange` shares the rows among the processor's cores.** It is the only difference from a plain
  `range`. The compiler checks that the rows do not disturb each other, and adds up each core's own
  count of `inside`.
- **The function returns as soon as a point runs away.** Most points outside leave after a few
  steps, and one that stays costs all thousand.
- **`complex` is a type of its own**, two `f64` side by side. `z.real` and `z.imag` are its parts,
  as in Python.

The plain Python version is the same program with `range` for `prange` and without the types. The
NumPy version takes one row at a time and steps all its points together, and after each step drops
the points that ran away:

```python
for y in up:
    c = across + 1j * y
    z = np.zeros_like(c)
    for _ in range(LIMIT):
        z = z * z + c
        near = z.real * z.real + z.imag * z.imag <= 4.0
        if not near.all():
            z = z[near]
            c = c[near]
    inside += len(z)
```

## Data: a year of weather stations

A file holds the readings of some weather stations, one row for each, and now and then a
temperature is missing. Which months were the coldest, and where?

File `readings.csv`:

```text
station,time,temperature
Oslo,2026-01-03 06:00:00,-7.5
Oslo,2026-01-03 18:00:00,-4.0
Oslo,2026-07-03 12:00:00,21.5
Cairo,2026-01-03 06:00:00,9.0
Cairo,2026-01-03 18:00:00,
Cairo,2026-07-03 12:00:00,37.5
```

File `stations/main.byn`:

```python
"""The mean temperature of each weather station in each month, from a table of readings."""

import sys
from datetime import datetime


class Reading(Struct):
    """One row of the file."""

    station: str
    time: datetime
    temperature: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    readings: DataFrame[Reading] = DataFrame.read_csv(sys.argv[1])
    known = readings.dropna()
    print(f"{len(readings)} readings, {len(readings) - len(known)} without a temperature")
    monthly = (
        known.assign(month=known.time.dt.month)
        .groupby(["station", "month"])
        .agg(mean=("temperature", "mean"), coldest=("temperature", "min"))
    )
    print(monthly.sort_values("mean").head(5))
```

```text
$ baryon run stations -- readings.csv
6 readings, 1 without a temperature
  station  month   mean  coldest
0    Oslo      1  -5.75     -7.5
1   Cairo      1   9.00      9.0
2    Oslo      7  21.50     21.5
3   Cairo      7  37.50     37.5
```

What to notice:

- **`Reading` says what the columns are.** pandas finds out while it reads; Baryon checks each
  field against the type named here, and a file that does not fit ends the program with an error
  that names the row.
- **`f64 | None` marks the column that may have gaps.** `dropna` removes their rows, as in pandas.
- **Dates need no `parse_dates`.** The type `datetime` says it.

With pandas, the same work reads almost word for word the same:

```python
readings = pd.read_csv(sys.argv[1], parse_dates=["time"])
known = readings.dropna()
print(f"{len(readings)} readings, {len(readings) - len(known)} without a temperature")
monthly = (
    known.assign(month=known.time.dt.month)
    .groupby(["station", "month"], as_index=False)
    .agg(mean=("temperature", "mean"), coldest=("temperature", "min"))
)
print(monthly.sort_values("mean", ignore_index=True).head(5))
```

The plain Python version reads the rows with the `csv` module and keeps a count, a sum and the
least temperature in a dictionary.

## How long they take

Each program got more work than above, so that there is something to measure: 10,000 years of
planets, a grid 2,000 points across, and 5 million readings in a file of 179 MB. Seconds from
the start of the program to its end, the fastest of three runs:

| Example | Baryon, 4 cores | Baryon, one core | Plain Python | NumPy or pandas |
| --- | --- | --- | --- | --- |
| `planets` | 0.055 | 0.054 | 2.5 | 6.5 (NumPy) |
| `mandelbrot` | 0.30 | 1.2 | 41 | 3.2 (NumPy) |
| `stations` | 0.67 | 1.6 | 5.5 | 2.2 (pandas) |

Measured on January 1, 2027, on a shared cloud machine with Linux, 4 cores (Intel Xeon, 2.3 GHz) and
15 GB of memory: Python 3.13.18, NumPy 2.5.3, pandas 3.0.5, and Baryon with `baryon build
--release`. The time includes starting Python and importing NumPy or pandas, 0.06 and 0.23
seconds. It leaves out building the Baryon program, which took 0.2 seconds for `planets`, 0.1 for
`mandelbrot` and 1.4 for `stations`.

What the numbers say, and what they do not:

- **A loop of plain arithmetic gains most.** `planets` runs 47 times as fast as plain Python, on one
  core, because each operation on a number is one machine instruction instead of many. More cores do
  not help it: each step needs the one before.
- **NumPy is quick when an array is long.** It is 13 times as fast as plain Python on `mandelbrot`,
  with rows of 2,000 points, and slower than plain Python on `planets`, with ten pairs of bodies.
  In Baryon the plain loop is the quick way for both.
- **A table gains least.** pandas already reads and groups with compiled code. On one core Baryon
  takes 1.6 seconds and pandas 2.2; on all four it takes 0.67.
- **These are three programs, not all programs.** [Learn Baryon](learn.md#how-fast-is-it) points to
  larger comparisons, the ones where Baryon is slower included.

Your numbers will differ. To measure them on Linux, `python3 bench/worked_examples/run.py` in a copy
of the repository builds all the programs, checks that they agree, and prints the table.
