# The same program in Baryon and in Python

Seven short programs from physics, mathematics and data, each written in both languages (roadmap
0.8.11). Both print the same result, and the table says how long each takes, the one where Python is
faster included. The programs are written as a user would write them: plain loops where a loop is
natural, NumPy and pandas where those do the work.

## How long they take

| Program | Baryon, 1 core | Python, 1 core | Baryon, 4 cores | Python, 4 cores |
| --- | --- | --- | --- | --- |
| `orbit` | 64 ms | 3.2 s | 53 ms (+23%) | 2.6 s |
| `plate` | 1.2 s | 7.5 s | 1.2 s | 7.4 s |
| `magnet` | 120 ms | 3.4 s (+21%) | 120 ms (+22%) | 3.6 s (+10%) |
| `collatz` | 130 ms | 7.8 s | 48 ms | 2.4 s |
| `drum` | 990 ms | 710 ms | 680 ms | 360 ms |
| `median` | 280 ms | 1.4 s | 290 ms | 1.4 s |
| `stations` | 830 ms | 1.9 s (+15%) | 490 ms | 1.8 s |

Each time is that of the whole program, on one core and on four of an Intel Xeon at 2.1 GHz, a
shared machine in the cloud, with Python 3.13.18, NumPy 2.5.5 and pandas 3.1.2. The two languages
ran in turn, ten times each, and the table has the fastest run, which other work on the machine
disturbs least. Where the next one took over 10% longer, it says by how much. Python's times hold
its start, 11 ms, and the import of NumPy, 70 ms more, or of pandas, 250 ms more. The Baryon
programs were built from `main` on January 2, 2027 (`982da3ba64`) with `baryon build --release`. To
measure them on your machine, run `python3 bench/side_by_side/run.py` from the repository; [its
README](../../bench/side_by_side/README.md) says how it measures.

Three things decide how much you gain:

- **Loops over single numbers gain most.** The interpreter does much work for each of them.
- **Whole-array code gains less**, since NumPy is compiled. Baryon wins where a line has several
  operations, which it runs as one loop.
- **One long call to a library gains nothing**, and can lose: the drum's tones take Baryon 1.4 times
  as long on one core.

Each Baryon program is one file, `main.byn`, in a folder of its own. Run it with `baryon run`, or
build it once with `baryon build --release` and run the program that makes.

### And with Numba

[Numba](https://numba.pydata.org) compiles Python functions made of loops, so it is the closest
rival for `orbit`, `magnet` and `collatz`. Their [Numba
versions](https://github.com/Baryon-Lang/Baryon/tree/main/bench/side_by_side/with_numba) keep the
numbers in NumPy arrays and mark each function that has loops with `@njit(cache=True)`; `collatz`
has a parallel loop, `prange`, in place of `multiprocessing`. They print the same results, with
Numba 0.68.1:

| Numba | 1 core, first run | 1 core, later | 4 cores, first run | 4 cores, later |
| --- | --- | --- | --- | --- |
| `orbit` | 1.1 s | 600 ms | 1.2 s (+11%) | 650 ms (+10%) |
| `magnet` | 1.6 s | 770 ms | 1.6 s | 710 ms (+13%) |
| `collatz` | 1.3 s | 740 ms | 1.3 s | 680 ms |

Numba compiles in the first run and keeps the result for later ones. Without the start, its loops
take about 50, 180 and 130 ms on one core, where the whole Baryon programs take 64, 120 and 130:
about as long, and `magnet` half as long again. The rest is the start: Python, the import of Numba,
and the compiled code read back. So a long calculation should take about as long in both, and these
short ones are done five to ten times sooner in Baryon on one core.

## Physics: does Jupiter shake the Earth?

The sun, Earth and Jupiter pull on each other for a thousand years, a third of a day at a time. The
program reports how near and how far Earth gets.

File `orbit/main.byn`:

```python
from math import sqrt

def pull(x: Array[f64, 2], gm: Array[f64, 1], a: InOut[Array[f64, 2]]):
    """Sets `a` to the acceleration of each body by the pull of the others."""
    a[:] = 0.0
    for i in range(3):
        for j in range(3):
            if i != j:
                dx = x[j, 0] - x[i, 0]
                dy = x[j, 1] - x[i, 1]
                distance = sqrt(dx * dx + dy * dy)
                a[i, 0] += gm[j] * dx / distance**3
                a[i, 1] += gm[j] * dy / distance**3


def main():
    gm = Array([39.476926, 1.1857e-4, 0.0376962])  # the sun, Earth, Jupiter: au**3 / year**2
    x = Array([[0.0, 0.0], [1.0, 0.0], [5.2, 0.0]])
    v = Array([[0.0, -0.0026311], [0.0, 6.2831853], [0.0, 2.7552]])
    a = Array.zeros((3, 2))
    step = 0.001
    nearest, farthest = 1.0, 1.0
    pull(x, gm, a)
    for _ in range(1_000_000):
        v += 0.5 * step * a
        x += step * v
        pull(x, gm, a)
        v += 0.5 * step * a
        distance = sqrt((x[1, 0] - x[0, 0]) ** 2 + (x[1, 1] - x[0, 1]) ** 2)
        nearest = min(nearest, distance)
        farthest = max(farthest, distance)
    print(f"Earth stays {nearest:.6f} to {farthest:.6f} au from the sun")
```

```text
$ baryon run orbit
Earth stays 0.999969 to 1.001764 au from the sun
```

In Python, `orbit/main.py`:

```python
from math import sqrt

def pull(x, gm, a):
    """Sets `a` to the acceleration of each body by the pull of the others."""
    for i in range(3):
        a[i][0] = a[i][1] = 0.0
        for j in range(3):
            if i != j:
                dx = x[j][0] - x[i][0]
                dy = x[j][1] - x[i][1]
                distance = sqrt(dx * dx + dy * dy)
                a[i][0] += gm[j] * dx / distance**3
                a[i][1] += gm[j] * dy / distance**3


def main():
    gm = [39.476926, 1.1857e-4, 0.0376962]  # the sun, Earth, Jupiter: au**3 / year**2
    x = [[0.0, 0.0], [1.0, 0.0], [5.2, 0.0]]
    v = [[0.0, -0.0026311], [0.0, 6.2831853], [0.0, 2.7552]]
    a = [[0.0, 0.0] for _ in range(3)]
    step = 0.001
    nearest, farthest = 1.0, 1.0
    pull(x, gm, a)
    for _ in range(1_000_000):
        for i in range(3):
            for k in range(2):
                v[i][k] += 0.5 * step * a[i][k]
                x[i][k] += step * v[i][k]
        pull(x, gm, a)
        for i in range(3):
            for k in range(2):
                v[i][k] += 0.5 * step * a[i][k]
        distance = sqrt((x[1][0] - x[0][0]) ** 2 + (x[1][1] - x[0][1]) ** 2)
        nearest = min(nearest, distance)
        farthest = max(farthest, distance)
    print(f"Earth stays {nearest:.6f} to {farthest:.6f} au from the sun")


main()
```

Three bodies are too few for NumPy: starting one of its functions costs more than the three
additions it then does. So the Python program works with lists, and the interpreter looks up each
number and its type again at every step. Baryon settles the types before the program runs, and what
is left are the additions and the square roots.

## Physics: heat in a plate

A plate half a metre wide, one reading a millimetre, is held at 100 degrees along one edge. Each
step moves heat between neighbours.

File `plate/main.byn`:

```python
def main():
    plate = Array.fill((500, 500), 20.0)  # degrees, one reading a millimetre
    plate[0, :] = 100.0
    for _ in range(4000):
        around = plate[:-2, 1:-1] + plate[2:, 1:-1] + plate[1:-1, :-2] + plate[1:-1, 2:]
        plate[1:-1, 1:-1] += 0.2 * (around - 4.0 * plate[1:-1, 1:-1])
    for depth in [10, 50, 100]:
        print(f"{depth:3d} mm below the hot edge: {plate[depth, 250]:.3f} degrees")
```

```text
$ baryon run plate
 10 mm below the hot edge: 84.208 degrees
 50 mm below the hot edge: 36.906 degrees
100 mm below the hot edge: 20.994 degrees
```

In Python, `plate/main.py`:

```python
import numpy as np


def main():
    plate = np.full((500, 500), 20.0)  # degrees, one reading a millimetre
    plate[0, :] = 100.0
    for _ in range(4000):
        around = plate[:-2, 1:-1] + plate[2:, 1:-1] + plate[1:-1, :-2] + plate[1:-1, 2:]
        plate[1:-1, 1:-1] += 0.2 * (around - 4.0 * plate[1:-1, 1:-1])
    for depth in [10, 50, 100]:
        print(f"{depth:3d} mm below the hot edge: {plate[depth, 250]:.3f} degrees")


main()
```

Both programs say the same thing, whole arrays at a time. NumPy works out each sum and product in a
pass of its own, and writes a new array for most of them. Baryon joins the passes of a line into one
loop, so each number is read once.

## Physics: a magnet that melts

In the Ising model each atom is a small magnet that points up or down and likes to agree with its
four neighbours. Heat makes it turn at random. Near 2.27 the order breaks down, which the three
temperatures show.

File `magnet/main.byn`:

```python
from math import exp
from random import default_rng


def magnetism(temperature: f64, size: int, sweeps: int) -> Raises[f64, ValueError]:
    """The average share of aligned spins of a flat magnet, by Metropolis's rule."""
    rng = default_rng(7)
    spins = Array.fill((size, size), 1)
    chance = [1.0, 1.0, 1.0, exp(-4.0 / temperature), exp(-8.0 / temperature)]
    total = 0.0
    for sweep in range(sweeps):
        draws = rng.random((size, size))
        for i in range(size):
            for j in range(size):
                up, down = spins[(i - 1) % size, j], spins[(i + 1) % size, j]
                left, right = spins[i, (j - 1) % size], spins[i, (j + 1) % size]
                cost = spins[i, j] * (up + down + left + right)
                if draws[i, j] < chance[cost // 2 + 2]:
                    spins[i, j] = -spins[i, j]
        if sweep >= sweeps // 2:
            total += abs(spins.sum()) / size**2
    return total / (sweeps - sweeps // 2)


def main() -> Raises[None, ValueError]:
    for temperature in [1.8, 2.2, 2.6]:
        print(f"at {temperature}: {magnetism(temperature, 64, 2000):.4f} of the spins agree")
```

```text
$ baryon run magnet
at 1.8: 0.9570 of the spins agree
at 2.2: 0.7773 of the spins agree
at 2.6: 0.0835 of the spins agree
```

In Python, `magnet/main.py`:

```python
from math import exp

from numpy.random import default_rng


def magnetism(temperature, size, sweeps):
    """The average share of aligned spins of a flat magnet, by Metropolis's rule."""
    rng = default_rng(7)
    spins = [[1] * size for _ in range(size)]
    chance = [1.0, 1.0, 1.0, exp(-4.0 / temperature), exp(-8.0 / temperature)]
    total = 0.0
    for sweep in range(sweeps):
        draws = rng.random((size, size)).tolist()
        for i in range(size):
            for j in range(size):
                up, down = spins[(i - 1) % size][j], spins[(i + 1) % size][j]
                left, right = spins[i][(j - 1) % size], spins[i][(j + 1) % size]
                cost = spins[i][j] * (up + down + left + right)
                if draws[i][j] < chance[cost // 2 + 2]:
                    spins[i][j] = -spins[i][j]
        if sweep >= sweeps // 2:
            total += abs(sum(map(sum, spins))) / size**2
    return total / (sweeps - sweeps // 2)


def main():
    for temperature in [1.8, 2.2, 2.6]:
        print(f"at {temperature}: {magnetism(temperature, 64, 2000):.4f} of the spins agree")


main()
```

Each atom depends on the one turned before it, so whole-array operations don't apply, and the loop
has to be written out. The two programs draw the same random numbers: `default_rng(7)` gives those
of NumPy.

## Mathematics: the longest chain

Halve an even number; take three times an odd one, plus 1. Every number anyone has tried comes down
to 1. Which below a million takes longest?

File `collatz/main.byn`:

```python
def steps(start: int) -> int:
    """How many steps lead from `start` to 1: half an even number, 3 n + 1 of an odd one."""
    n = start
    count = 0
    while n != 1:
        n = n // 2 if n % 2 == 0 else 3 * n + 1
        count += 1
    return count


def main():
    limit = 1_000_000
    counts = Array.zeros(limit, dtype=int)
    for start in prange(1, limit):
        counts[start] = steps(start)
    longest = counts.argmax()
    print(f"{longest} takes {counts[longest]} steps, the average {counts[1:].mean():.3f}")
```

```text
$ baryon run collatz
837799 takes 524 steps, the average 131.434
```

In Python, `collatz/main.py`:

```python
from multiprocessing import Pool


def steps(start):
    """How many steps lead from `start` to 1: half an even number, 3 n + 1 of an odd one."""
    n = start
    count = 0
    while n != 1:
        n = n // 2 if n % 2 == 0 else 3 * n + 1
        count += 1
    return count


def main():
    limit = 1_000_000
    with Pool() as pool:
        counts = [0] + pool.map(steps, range(1, limit))
    longest = counts.index(max(counts))
    print(f"{longest} takes {counts[longest]} steps, the average {sum(counts) / (limit - 1):.3f}")


if __name__ == "__main__":
    main()
```

`prange` shares the loop among the cores. Python needs separate processes for that, and sends every
number and every result between them.

## Mathematics: the tones of a square drum

The tones of a drum come from the eigenvalues of a matrix that joins each point of the skin to its
neighbours, here 1,936 points. For a square drum the second and third tone are 1.58 times the first,
and the fourth is twice it.

File `drum/main.byn`:

```python
from linalg import LinAlgError, eigvalsh
from math import sqrt


def main() -> Raises[None, LinAlgError]:
    side = 44  # inner points along a side of a square drum one metre wide
    count = side * side
    matrix = Array.zeros((count, count))
    for i in range(side):
        for j in range(side):
            k = i * side + j
            matrix[k, k] = 4.0
            if j > 0:
                matrix[k, k - 1] = matrix[k - 1, k] = -1.0
            if i > 0:
                matrix[k, k - side] = matrix[k - side, k] = -1.0
    squares = eigvalsh(matrix)
    for k in range(4):
        print(f"tone {k + 1}: {sqrt(squares[k] / squares[0]):.4f} times the lowest")
```

```text
$ baryon run drum
tone 1: 1.0000 times the lowest
tone 2: 1.5804 times the lowest
tone 3: 1.5804 times the lowest
tone 4: 1.9988 times the lowest
```

In Python, `drum/main.py`:

```python
from math import sqrt

import numpy as np


def main():
    side = 44  # inner points along a side of a square drum one metre wide
    count = side * side
    matrix = np.zeros((count, count))
    for i in range(side):
        for j in range(side):
            k = i * side + j
            matrix[k, k] = 4.0
            if j > 0:
                matrix[k, k - 1] = matrix[k - 1, k] = -1.0
            if i > 0:
                matrix[k, k - side] = matrix[k - side, k] = -1.0
    squares = np.linalg.eigvalsh(matrix)
    for k in range(4):
        print(f"tone {k + 1}: {sqrt(squares[k] / squares[0]):.4f} times the lowest")


main()
```

Nearly all the time is spent in one call, and NumPy's is not Python: it runs OpenBLAS, which has
been tuned for each processor for decades and uses instructions Baryon's library doesn't yet. So
Python is faster here. Where a program is one call to NumPy or SciPy, moving it to Baryon gains
little, or loses.

## Data: how sure is a median?

Draw 2,000 values again and again from the 2,000 measured, and see how far the median moves. This
bootstrap gives a range for the median without a formula.

File `median/main.byn`:

```python
from random import default_rng
from stats import median, percentile


def main() -> Raises[None, ValueError]:
    rng = default_rng(3)
    incomes = rng.exponential(30_000.0, 2000)
    medians = Array.zeros(30_000)
    for k in range(30_000):
        again = incomes[rng.integers(0, 2000, 2000)]
        medians[k] = median(again)
    low, high = percentile(medians, 2.5), percentile(medians, 97.5)
    print(f"median {median(incomes):.0f}, 95% between {low:.0f} and {high:.0f}")
```

```text
$ baryon run median
median 20439, 95% between 18983 and 21964
```

In Python, `median/main.py`:

```python
import numpy as np
from numpy.random import default_rng


def main():
    rng = default_rng(3)
    incomes = rng.exponential(30_000.0, 2000)
    medians = np.zeros(30_000)
    for k in range(30_000):
        again = incomes[rng.integers(0, 2000, 2000)]
        medians[k] = np.median(again)
    low, high = np.percentile(medians, 2.5), np.percentile(medians, 97.5)
    print(f"median {np.median(incomes):.0f}, 95% between {low:.0f} and {high:.0f}")


main()
```

NumPy does the work inside each call, but it checks its arguments and makes new arrays at each of
90,000 calls. In Baryon a call is settled when the program is compiled.

## Data: two million readings

Write a table to a CSV file, read it back, leave out the frost and average each weather station.

File `stations/main.byn`:

```python
from random import default_rng


class Reading(Struct):
    station: int
    month: int
    degrees: f64


def main() -> Raises[None, ValueError | OSError]:
    rng = default_rng(11)
    count = 2_000_000
    table = DataFrame({
        "station": rng.integers(0, 200, count),
        "month": rng.integers(1, 13, count),
        "degrees": rng.normal(12.0, 8.0, count).round(1),
    })
    table.to_csv("readings.csv", index=False)

    readings: DataFrame[Reading] = DataFrame.read_csv("readings.csv")
    warm = readings[readings["degrees"] > 0.0]
    means = warm.groupby("station", as_index=False)["degrees"].mean()
    print(len(warm), "readings above freezing")
    warmest, coldest = means["degrees"].max(), means["degrees"].min()
    print(f"the warmest station averages {warmest:.3f} degrees, the coldest {coldest:.3f}")
```

```text
$ baryon run stations
1865481 readings above freezing
the warmest station averages 13.296 degrees, the coldest 12.849
```

In Python, `stations/main.py`:

```python
import pandas as pd
from numpy.random import default_rng


def main():
    rng = default_rng(11)
    count = 2_000_000
    table = pd.DataFrame({
        "station": rng.integers(0, 200, count),
        "month": rng.integers(1, 13, count),
        "degrees": rng.normal(12.0, 8.0, count).round(1),
    })
    table.to_csv("readings.csv", index=False)

    readings = pd.read_csv("readings.csv")
    warm = readings[readings["degrees"] > 0.0]
    means = warm.groupby("station", as_index=False)["degrees"].mean()
    print(len(warm), "readings above freezing")
    warmest, coldest = means["degrees"].max(), means["degrees"].min()
    print(f"the warmest station averages {warmest:.3f} degrees, the coldest {coldest:.3f}")


main()
```

pandas is compiled too, so the gain is smaller than that of the loops. A `DataFrame[Reading]` names
its columns and their types, so a misspelled column is an error before the program runs.
