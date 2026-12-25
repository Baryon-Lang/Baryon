# 21. A project: planets around the Sun

This last chapter builds one program from beginning to end and uses something from nearly every
chapter before it. It moves the planets with nothing but the law of gravity, checks itself, and
draws the result.

## What we want to know

Isaac Newton found that the Sun pulls on every planet, less strongly the farther away it is. If you
know where a planet is and how fast it moves, you can work out where it will be a day later. Repeat
that 365 times, and you have a year.

In the units that astronomers use, the arithmetic is friendly. Lengths are in *astronomical units*,
the distance from the Sun to the Earth. Times are in years. Masses are in Suns. In these units the
strength of gravity is `4 * pi * pi`.

## Step 1: a vector

Positions and speeds have two parts, `x` and `y`. (Real orbits are tilted a little, in a third
direction. We leave that out.) Chapter 10 showed how to make a type that can be added and
multiplied. This one goes into a file of its own:

File `planets/vector.byn`:

```python
"""Arrows in the plane."""

from math import sqrt


class Vector(Struct, Copy):
    """A position in astronomical units, or a velocity in astronomical units per year."""

    x: f64
    y: f64

    def __add__(self, other: Vector) -> Vector:
        return Vector(self.x + other.x, self.y + other.y)

    def __sub__(self, other: Vector) -> Vector:
        return Vector(self.x - other.x, self.y - other.y)

    def __mul__(self, factor: f64) -> Vector:
        return Vector(self.x * factor, self.y * factor)

    def length(self) -> f64:
        return sqrt(self.x * self.x + self.y * self.y)
```

## Step 2: bodies and gravity

A body has a name, a mass, a position and a velocity. The pull of one body on another points from
the one to the other and grows weaker with the square of the distance:

File `planets/gravity.byn`:

```python
"""Bodies that attract each other, moved step by step."""

from math import pi

from vector import Vector

GRAVITY: Final = 4.0 * pi * pi


class Body(Struct):
    """A star or a planet."""

    name: str
    mass: f64
    """In masses of the Sun."""
    position: Vector
    velocity: Vector


def acceleration(bodies: list[Body], i: int) -> Vector:
    """How strongly all the others pull on body number `i`."""
    total = Vector(0.0, 0.0)
    for j in range(len(bodies)):
        if j != i:
            toward = bodies[j].position - bodies[i].position
            distance = toward.length()
            total = total + toward * (GRAVITY * bodies[j].mass / distance ** 3)
    return total


def step(bodies: InOut[list[Body]], dt: f64):
    """Moves every body forward by `dt` years."""
    for i in range(len(bodies)):
        bodies[i].velocity = bodies[i].velocity + acceleration(bodies, i) * (dt / 2.0)
    for i in range(len(bodies)):
        bodies[i].position = bodies[i].position + bodies[i].velocity * dt
    for i in range(len(bodies)):
        bodies[i].velocity = bodies[i].velocity + acceleration(bodies, i) * (dt / 2.0)


def energy(bodies: list[Body]) -> f64:
    """The energy of motion plus the energy of gravity. It should not change."""
    total = 0.0
    for i in range(len(bodies)):
        speed = bodies[i].velocity.length()
        total += 0.5 * bodies[i].mass * speed * speed
        for j in range(i):
            distance = (bodies[i].position - bodies[j].position).length()
            total -= GRAVITY * bodies[i].mass * bodies[j].mass / distance
    return total
```

`step` goes half a step with the speed, a whole step with the position, and another half with the
speed. This order is called the *leapfrog* method. Simpler orders let the planets spiral slowly
away; the leapfrog keeps them on their paths for as long as you like.

Look at the first lines of the functions. `acceleration` and `energy` borrow the bodies and only
read them. `step` says `InOut`, because moving them is its job.

## Step 3: tests

Before looking at any planet, test what must be true:

File `planets/tests.byn`:

```python
from math import pi
from gravity import Body, energy, step
from vector import Vector


def sun_and_earth() -> list[Body]:
    return [
        Body("Sun", 1.0, Vector(0.0, 0.0), Vector(0.0, 0.0)),
        Body("Earth", 3.0e-6, Vector(1.0, 0.0), Vector(0.0, 2.0 * pi)),
    ]


@test
def test_a_year_brings_the_earth_back():
    bodies = sun_and_earth()
    for day in range(1000):
        step(bodies, 0.001)
    away = (bodies[1].position - Vector(1.0, 0.0)).length()
    assert away < 0.001


@test
def test_energy_does_not_change():
    bodies = sun_and_earth()
    before = energy(bodies)
    for day in range(10000):
        step(bodies, 0.001)
    assert abs(energy(bodies) / before - 1.0) < 1e-5


@test
def test_nothing_happens_without_forces():
    bodies = [Body("Rock", 1.0, Vector(0.0, 0.0), Vector(2.0, 0.0))]
    step(bodies, 0.5)
    assert abs(bodies[0].position.x - 1.0) < 1e-12
```

```text
$ baryon test planets
running 3 tests
test tests.test_a_year_brings_the_earth_back ... ok
test tests.test_energy_does_not_change ... ok
test tests.test_nothing_happens_without_forces ... ok

test result: ok. 3 passed; 0 failed
```

None of these compares with a table of planets. The first knows that a year is a year. The second
knows that energy cannot appear from nowhere, which is the best single check of a simulation like
this one. The third is a case simple enough to work out in your head.

## Step 4: reading the planets

The data live in a file, so that you can add a planet, or invent one, without touching the program:

File `planets.csv`:

```text
name,mass,distance,speed
Sun,1.0,0.0,0.0
Mercury,1.66e-7,0.3075,12.44
Venus,2.45e-6,0.7184,7.439
Earth,3.0e-6,0.9833,6.389
Mars,3.23e-7,1.3814,5.590
Jupiter,9.55e-4,4.9508,2.895
```

Each planet is given at the point of its orbit that is nearest to the Sun, with the speed that it
has there. The program reads the file, runs for as many years as it is told, prints what it finds,
and draws the paths:

File `planets/main.byn`:

```python
import argparse
import byplot as plt
from gravity import Body, energy, step
from vector import Vector


class Options(Struct, Fields):
    """Moves the planets around the Sun and draws their paths."""

    file: str
    """A CSV file with the columns name, mass, distance and speed."""
    years: f64 = 12.0
    """How long to run."""
    steps: int = 1000
    """How many steps to take in a year."""
    plot: str = "orbits.svg"
    """The image file to write."""


class Row(Struct):
    """The columns of the file."""

    name: str
    mass: f64
    distance: f64
    speed: f64


def read_bodies(path: str) -> Raises[list[Body], OSError | ValueError]:
    """Puts each body on the x axis, moving straight up."""
    table: DataFrame[Row] = DataFrame.read_csv(path)
    bodies: list[Body] = []
    for i in range(len(table)):
        position = Vector(table.distance[i], 0.0)
        velocity = Vector(0.0, table.speed[i])
        bodies.append(Body(table.name[i].copy(), table.mass[i], position, velocity))
    return bodies


def main() -> Raises[None, OSError | ValueError]:
    options = argparse.parse_args(Options)
    bodies = read_bodies(options.file)
    count = len(bodies)
    dt = 1.0 / options.steps
    total = int(options.years * options.steps)

    x = Array.zeros((count, total))
    y = Array.zeros((count, total))
    turns = Array.zeros(count)
    before = energy(bodies)
    for now in range(total):
        for i in range(count):
            x[i, now] = bodies[i].position.x
            y[i, now] = bodies[i].position.y
        step(bodies, dt)
        for i in range(1, count):
            # A body that comes up through the x axis on the right has finished a turn.
            if y[i, now] < 0.0 <= bodies[i].position.y and bodies[i].position.x > 0.0:
                turns[i] = f64(now + 1) * dt if turns[i] == 0.0 else turns[i]

    print(f"{'body':<10}{'farthest':>10}{'year':>8}")
    for i in range(1, count):
        farthest = ((x[i, :] - x[0, :]) ** 2 + (y[i, :] - y[0, :]) ** 2).max() ** 0.5
        print(f"{bodies[i].name:<10}{farthest:>10.3f}{turns[i]:>8.3f}")
    print(f"energy changed by {abs(energy(bodies) / before - 1.0):.1e} of itself")

    ax = plt.axes()
    for i in range(count):
        ax.plot(x[i, :], y[i, :], label=bodies[i].name, linewidth=1.0)
    ax.set_xlim(-10.0, 8.0)
    ax.set_ylim(-6.7, 6.7)
    ax.set_xlabel("x (astronomical units)")
    ax.set_ylabel("y (astronomical units)")
    ax.legend(loc="upper left")
    ax.savefig(options.plot)
```

```text
$ baryon build --release planets orbits
built orbits from 4 file(s)
```

```text
$ ./orbits planets.csv
body        farthest    year
Mercury        0.467   0.241
Venus          0.729   0.616
Earth          1.017   1.000
Mars           1.666   1.881
Jupiter        5.472  11.880
energy changed by 3.2e-07 of itself
```

![The paths of five planets around the Sun, with Jupiter's far outside the others](images/orbits.svg)

The column `year` is the time for one turn, in years of the Earth, and it came out of the law of
gravity, a distance and a speed. Compare it with the table in chapter 18: 0.241 for Mercury, 0.615
for Venus, 1.881 for Mars, 11.86 for Jupiter.

## Can you trust the answer?

Now change the question. In this file the Earth starts with a speed of 4 instead of 6.389:

File `slow.csv`:

```text
name,mass,distance,speed
Sun,1.0,0.0,0.0
Earth,3.0e-6,0.9833,4.0
```

```text
$ ./orbits slow.csv --plot slow.svg
body        farthest    year
Earth          0.983   0.482
energy changed by 1.0e-07 of itself
```

At that speed the Earth is too slow to stay outside. It falls toward the Sun, passes it closely and
climbs out again, on a long narrow path, and a year lasts less than half as long. But close to the
Sun the Earth is fast, and a thousandth of a year is a long step. Is the answer still right? Ask
again with ten times as many steps:

```text
$ ./orbits slow.csv --plot slow.svg --steps 10000
body        farthest    year
Earth          0.983   0.481
energy changed by 1.0e-09 of itself
```

The year changed by about two parts in a thousand, so the answer holds. When more steps change the
answer a lot, the first answer was wrong. Ask every simulation this question.

## Looking back over the program

- **Three files, three jobs.** `vector.byn` knows nothing of planets, and `gravity.byn` knows
  nothing of files or pictures. Each can be tested by itself and used again.
- **The first lines tell the story.** You can see from them what each function needs, what it gives,
  what it may change, and how it can fail.
- **The data are outside.** A different solar system is a different file.
- **It checks itself.** It has tests, and each run reports how well energy was kept.

> **In Python**
>
> A Python version would look much the same line by line, since `argparse`, pandas and Matplotlib
> have the same names. The inner loop, `acceleration`, would be the trouble. It runs 24,000 times
> for each body, and you would have to rewrite it with NumPy, or in another language, before you
> could add a thousand asteroids. Here you only add lines to the file.

> **In Rust**
>
> A Rust version would be as fast and as safe. It would need libraries for reading the table, for
> the options and for the plot, each with its own style, and marks such as `&`, `&mut` and
> `.clone()` in most places where the Baryon program has nothing.

## Where to go from here

You know the language now. What is left is practice, and finding your way in what others have made.
Some next steps:

- Change this program. Add Saturn, with a mass of 2.86e-4, a distance of 9.02 and a speed of 2.147.
  Make Jupiter as heavy as a star, and see what becomes of the Earth.
- The [guide](../README.md) goes deeper into arrays, plots, special functions and astronomy. If you
  also know Python, or plan to learn it, [Coming from Python](../coming-from-python.md) sets the two
  side by side.
- The [language reference](../../reference/README.md) is the place to look things up.
- The [example programs](../../examples/README.md) solve real problems in a page or two each. Read
  one a week.
- When you find a mistake in Baryon, or in this book, tell us at
  <https://github.com/Baryon-Lang/Baryon/issues>.
