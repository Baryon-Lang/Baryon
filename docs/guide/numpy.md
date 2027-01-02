# Coming from NumPy

This page is for a NumPy user moving to Baryon. It puts NumPy code beside the Baryon that does
the same: first one short analysis in each, then the everyday calls, one table at a time, and
last what NumPy does that Baryon does not do yet, with what to write instead. Every Baryon
program here is built and run in CI, and each prints what the NumPy code prints. It assumes you
have read [Arrays and numbers](arrays-and-numbers.md), which introduces `Array`. If you know
NumPy from its page for beginners, [that page line by line](beginner-guides.md) is quicker.
[NumPy's quickstart, line by line](numpy-quickstart.md) is the page for looking one line up.

Two things carry over unchanged. Arrays are stored row by row, as NumPy stores them, and results
follow NumPy's rules: broadcasting, `/` of integers giving floats, NaN and infinity from float
arithmetic, and the order a float sum adds in, so `sum`, `mean`, `var` and `std` give NumPy's
bits. What changes is that the compiler knows each array's element type and number of
dimensions, called its *rank*, so a program can be compiled to a loop with no interpreter in it.

## 1. One analysis, both ways

Four weather stations read the temperature every two hours. The NumPy original finds the mean of
each hour and each station, each reading's distance from its hour's mean, which stations run
warm, and how fast the first one warms up in the morning:

```python
import numpy as np

# Temperatures in degrees Celsius: one row per weather station, one column per hour.
readings = np.array([
    [11.2, 12.8, 14.9, 16.1, 15.4, 13.0],
    [10.7, 12.1, 14.2, 15.8, 15.0, 12.6],
    [12.9, 14.4, 16.8, 18.0, 17.1, 14.7],
    [9.8, 11.0, 13.1, 14.6, 13.9, 11.8],
])
hours = np.array([8.0, 10.0, 12.0, 14.0, 16.0, 18.0])
print(readings.shape, readings.size)

# The mean of each hour across stations, and of each station across hours.
hourly = readings.mean(axis=0)
station = readings.mean(axis=1)
print(hourly)
print(station)

# Anomalies: each reading minus its hour's mean, by broadcasting.
anomaly = readings - hourly
print(anomaly[2, :])
print(np.abs(anomaly).max(), anomaly.std(ddof=1))

# Which stations run warm, and the stations from coolest to warmest.
warm = station > station.mean()
print(warm, station[warm])
print(station.argsort())

# The first station's warming rate in the morning: least squares on the first four hours.
h = hours[:4]
t = readings[0, :4]
slope = ((h - h.mean()) * (t - t.mean())).sum() / ((h - h.mean()) ** 2).sum()
print(f"{slope:.4f} degrees per hour")
```

The same analysis in Baryon:

File `stations/main.byn`:

```python
def main():
    # Temperatures in degrees Celsius: one row per weather station, one column per hour.
    readings = Array([
        [11.2, 12.8, 14.9, 16.1, 15.4, 13.0],
        [10.7, 12.1, 14.2, 15.8, 15.0, 12.6],
        [12.9, 14.4, 16.8, 18.0, 17.1, 14.7],
        [9.8, 11.0, 13.1, 14.6, 13.9, 11.8],
    ])
    hours = Array([8.0, 10.0, 12.0, 14.0, 16.0, 18.0])
    print(readings.shape, readings.size)

    # The mean of each hour across stations, and of each station across hours.
    hourly = readings.mean(axis=0)
    station = readings.mean(axis=1)
    print(hourly)
    print(station)

    # Anomalies: each reading minus its hour's mean, by broadcasting.
    anomaly = readings - hourly
    print(anomaly[2, :])
    print(abs(anomaly).max(), anomaly.std(ddof=1))

    # Which stations run warm, and the stations from coolest to warmest.
    warm = station > station.mean()
    print(warm, station[warm])
    print(station.argsort())

    # The first station's warming rate in the morning: least squares on the first four hours.
    h = hours[:4].copy()
    t = readings[0, :4].copy()
    slope = ((h - h.mean()) * (t - t.mean())).sum() / ((h - h.mean()) ** 2).sum()
    print(f"{slope:.4f} degrees per hour")
```

```text
$ baryon run stations
(4, 6) 24
[11.15  12.575 14.75  16.125 15.35  13.025]
[13.9        13.4        15.65       12.36666667]
[1.75  1.825 2.05  1.875 1.75  1.675]
2.049999999999999 1.218561161512965
[ True False  True False] [13.9  15.65]
[3 1 0 2]
0.8400 degrees per hour
```

NumPy prints the same eight lines, digit for digit. Two lines changed:

- **No import.** `Array` is built into the language, so `np.` goes away and `np.array` becomes
  `Array`.
- **`hours[:4]` is copied before it is kept in a name.** A slice is a view of the array's
  memory, as in NumPy, and the compiler does not let a view outlive the line it is on yet, so a
  slice is used directly or copied. Section 3 shows the error you get otherwise.

Everything else, `mean(axis=0)`, broadcasting `readings - hourly`, the comparison, the mask,
`argsort` and the slices, is NumPy's code unchanged.

## 2. Making arrays

| NumPy | Baryon |
| --- | --- |
| `np.zeros(3)`, `np.zeros((2, 2))` | `Array.zeros(3)`, `Array.zeros((2, 2))` |
| `np.ones(3, dtype=np.int64)` | `Array.ones(3, i64)` |
| `np.full(3, 7.5)` | `Array.fill(3, 7.5)` |
| `np.array([3, 1, 2])` | `Array([3, 1, 2])`, an `Array[int, 1]` |
| `np.array([[1.0, 2.0], [3.0, 4.0]])` | `Array([[1.0, 2.0], [3.0, 4.0]])`, an `Array[f64, 2]` |
| `np.arange(5)`, `np.arange(0.0, 1.0, 0.25)` | `Array.arange(5)`, `Array.arange(0.0, 1.0, 0.25)` |
| `np.linspace(0.0, 1.0, 5)`, `np.logspace(-1, 2, 4)` | `Array.linspace(0.0, 1.0, 5)`, `Array.logspace(-1, 2, 4)` |
| `np.indices((3, 4))`, `np.mgrid[:3, :4]` | `Array.indices((3, 4))`, or `Array.indices((3, 4), f64)` for floats ([Grids](../reference/array-ranges.md#grids-of-coordinates)) |
| `np.meshgrid(x, y)` | `Array.meshgrid(x, y)` |
| `counts.astype(float)` | `counts.astype(float)` |
| `np.empty(n)` | `Array.zeros(n)`: there are no uninitialized arrays |
| `np.loadtxt`, `np.savetxt`, `np.load`, `np.save` | `Array.loadtxt`, `Array.savetxt`, `Array.load`, `Array.save` ([Data files](../reference/data-files.md)) |

The element type is `f64` unless the values, a second argument such as `i64`, or the type the
variable is declared with say otherwise: `masses: Array[f32, 1] = Array.zeros(n)`.
`Array.arange` and `Array.linspace` give NumPy's bits
([Evenly spaced numbers](../reference/array-ranges.md#evenly-spaced-numbers)). `astype`
converts each element as NumPy does while the value fits the new type, and panics where NumPy
would wrap it ([Converting elements](../reference/array-ranges.md#converting-elements)).

File `making/main.byn`:

```python
from math import sin


def main():
    print(Array.zeros(3), Array.zeros((2, 2)).shape)
    print(Array.ones(3, i64), Array.fill(3, 7.5))
    counts = Array([3, 1, 2])
    print(counts, counts / 2)

    # NumPy's arange, linspace and astype, under the same names.
    steps = Array.arange(5)
    grid = Array.linspace(0.0, 1.0, 5)
    print(steps, grid)
    print(counts.astype(float))

    # A function of each element: NumPy's sin(x) and abs(x).
    x = Array([0.0, 0.5, -1.0])
    print(sin(x), abs(x))
```

```text
$ baryon run making
[0. 0. 0.] (2, 2)
[1 1 1] [7.5 7.5 7.5]
[3 1 2] [1.5 0.5 1. ]
[0 1 2 3 4] [0.   0.25 0.5  0.75 1.  ]
[3. 1. 2.]
[ 0.          0.47942554 -0.84147098] [0.  0.5 1. ]
```

These are NumPy's lines. `sin` and the other `math` functions take arrays under their own
names, imported from `math` rather than called as `np.sin`
([On arrays](../reference/array-functions.md#on-arrays)).

## 3. Indexing, slicing and views

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `a[i, j]`, `a[-1]` | the same | A negative index works only as a literal. A negative index computed at run time panics |
| `m[0]`, `m[1:3]`, `m[i][j]` on a matrix, `c[0]` on a stack of images | the same | The first two and `c[0]` are views, as in NumPy; `m[i][j]` is as fast as `m[i, j]` |
| `a[i]` past the end | panics with the index and the length | NumPy raises `IndexError`; both stop |
| `a[1:5]` past the end | panics | NumPy shortens the slice silently |
| `np.array(rows)`, `rows` a list of lists | `Array(rows)` | A ragged `rows` panics where NumPy raises `ValueError`, and one written out is a compile error; an empty `rows` gives shape `(0, 0)` where NumPy gives `(0,)` |
| `v = a[:, 0]`, kept | `v = a[:, 0].copy()` | A view cannot be kept in a name yet; pass it or use it directly |
| `x[:, None] - x[None, :]` | the same | `x[None]` works too |
| `a[mask]`, `a[[3, 0]]`, `a[mask] = 0.0` | the same | On a matrix or higher, `m[m > 0.0]` and `m[[3, 0]]` choose as in NumPy, to read or assign, with values broadcast over the rows |
| `a[:, j]`, `a[i, 0]`, `a[i, j]`, `a[i, 1:3] = 0.0`, with arrays or lists `i` and `j` | the same | `a[i, j]` is one element for each pair, as in NumPy ([Arrays beside other indices](../reference/array-arithmetic.md#arrays-beside-other-indices)) |
| `a[mask] = b`, `a[mask] += 1.0`, `a[[0, 0]] += 1` | the same, on a rank-1 array | `b` is an array of `a`'s element type; a repeated position is changed once, as in NumPy |
| `np.concatenate([a, b], axis=1)`, `np.stack([a, b])` | `Array.concatenate([a, b], axis=1)`, `Array.stack([a, b])` | Arrays of one element type and one rank, written out in a list or a tuple, or held in a list a loop filled; the axis is a constant ([Joining arrays](../reference/array-ranges.md#joining-arrays)) |
| `np.vstack((a, b))`, `np.hstack((a, b))`, `np.column_stack((a, b))` | `Array.vstack((a, b))`, `Array.hstack((a, b))`, `Array.column_stack((a, b))` | |
| `np.array((a, b))` of two arrays, `np.array([(1.5, 2), (3, 4)])` | `Array((a, b))`, `Array([(1.5, 2), (3, 4)])` | Arrays are stacked, `Array(rows)` of a list of arrays too; tuples are read as lists |
| `a.flatten()`, `a.ravel()` | `a.flatten()`, `a.reshape(-1)` | `flatten` copies and the other is a view, as in NumPy |
| `a.ndim`, `len(a.shape)` | the same | |
| `np.moveaxis(c, 2, 0)`, `np.swapaxes(c, 0, 1)` | `c.transpose(2, 0, 1)`, `c.transpose(1, 0, 2)` | The whole order, written as constants |
| `a.T`, `a.transpose()`, `c.transpose(1, 2, 0)`, `a.reshape(n, m)`, `a.reshape(b.shape)` | the same, views of `a` | Kept in a name only as a copy, `a.T.copy()`, except that a new array, `Array.arange(15).reshape(3, 5)`, needs none; one length may be `-1`; `reshape` of a slice or a parameter is not built yet ([Transpose and reshape](../reference/arrays.md#transpose-and-reshape)) |

Every index is checked in every build, and the compiler removes the check from a loop when it
can prove the index stays in range. A negative index computed at run time panics on purpose: in
a stencil, `u[i - 1]` with `i` at 0 is a bug, and NumPy's rule would quietly read the far end of
the grid.

Keeping a slice in a name is a compile error, with the fix in the note. `baryon check`
reports it without building anything:

File `view/main.byn`:

```python
def main():
    readings = Array([11.2, 12.8, 14.9, 16.1])
    morning = readings[:2]
    print(morning.mean())
```

```text
$ baryon check view
error: a slice of an array cannot be kept
 --> main.byn:3:15
  |
3 |     morning = readings[:2]
  |               ^^^^^^^^^^^^ a view of the array's memory
  = note: a slice shows part of an array and holds no numbers of its own; to keep it, copy it: `morning = readings[:2].copy()`

checked 1 file(s): 1 error(s)
```

`print(readings[:2].mean())` works as it is, with no copy.

## 4. Arithmetic, functions and reductions

| NumPy | Baryon |
| --- | --- |
| `a + b`, `2.0 * a`, `a ** 2`, `a += b` | the same, with NumPy's broadcasting |
| `a > 0.0`, `(a > 0.0) & (b < 1.0)`, `~mask` | the same |
| `np.sin(a)`, `np.exp(a)`, `np.abs(a)` | `sin(a)`, `exp(a)`, `abs(a)`, with `sin` and `exp` imported from `math`; `floor(a)` gives `int`s, where NumPy's gives floats |
| `np.exp(1j * k * x)`, `np.sin(z)`, `np.sqrt(z)` of complex numbers | `exp(1j * k * x)`, `sin(z)`, `sqrt(z)`, imported from [`cmath`](../reference/python-modules.md#cmath) |
| `a.sum()`, `a.prod()`, `a.mean()`, `a.std(ddof=1)`, `a.min()`, `a.max()` | the same, with NumPy's bits; integers add and multiply in 64 bits, as in NumPy, so the sum of a `u16` image is a `u64` |
| `a.sum(axis=0)`, `a.prod(axis=0)`, `a.mean(axis=1)`, `a.sum(axis=(0, 1))` | the same, with NumPy's bits |
| `a.sum(axis=1, keepdims=True)` | the same, with `keepdims` written `True` or `False` |
| `a @ b`, `a.dot(b)` | the same |
| `np.clip(a, 0.0, 1.0)`, `np.round(a, 2)`, `np.nonzero(a)` | `a.clip(0.0, 1.0)`, `a.round(2)`, `a.nonzero()`, with NumPy's bits |
| `np.argmax(a)`, `np.argmin(a, axis=0)` | `a.argmax()`, `a.argmin(axis=0)` |
| `np.unravel_index(i, a.shape)` | `Array.unravel_index(i, a.shape)`, for one, two or three dimensions |
| `np.where(a > 0.0, a, 0.0)` | `Array.where(a > 0.0, a, 0.0)`; `np.where(mask)` is `mask.nonzero()` |
| `np.sort(a)`, `a.sort()`, `np.argsort(a)` | `Array.sort(a)`, `a.sort()`, `a.argsort()` |
| `np.unique(a, return_counts=True)` | `Array.unique(a, return_counts=True)`; `a.unique()` is pandas's, in the order of first appearance |
| `np.flip(a)`, `np.searchsorted(a, v)` | `Array.flip(a)`, `Array.searchsorted(a, v)` |
| `np.median(a)`, `np.median(m, axis=0)`, `np.percentile` | `median`, `median(m, axis=0)`, `percentile` from `stats` |
| `m.cumsum(axis=1)`, `m.cumprod(axis=0)`, `c.cumsum(axis=2)` | the same |
| `np.interp(x, xp, fp)` | `Array.interp(x, xp, fp)` |
| `np.polyfit(x, y, deg)`, `np.polyval(p, x)` | `Array.polyfit(x, y, deg)`, `Array.polyval(p, x)` |
| `np.maximum(a, 0.0)`, `np.isin(a, values)`, `np.convolve(a, v, "same")`, `np.pad(m, 1, "edge")`, `np.diff(m, axis=0)` | `Array.maximum(a, 0.0)`, `Array.isin(a, values)` and so on: [NumPy's functions of arrays](../reference/numpy-functions.md) |
| `np.append(a, x)`, `np.delete(m, i, axis=0)`, `np.argwhere(mask)`, `np.cross(a, b)`, `np.unwrap(p)`, `np.geomspace(1, 100, 5)` | `Array.append(a, x)`, `Array.delete(m, i, axis=0)` and so on: [NumPy's functions of arrays](../reference/numpy-functions.md) |
| `np.split(a, places)`, `np.hsplit(m, 2)`, `np.rot90(m)`, `np.tri(n)`, `np.vander(x, 3)`, `np.hanning(n)` | `Array.split(a, places)`, a list of new arrays, `Array.hsplit(m, 2)` and so on: [NumPy's functions of arrays](../reference/numpy-functions.md) |
| `np.eye(n)`, `np.diag(v)`, `np.zeros_like(a)`, `np.outer(a, b)`, `np.roll(a, 1)`, `np.gradient(f, x)` | `Array.eye(n)`, `Array.diag(v)` and so on: [NumPy's functions of arrays](../reference/numpy-functions.md) |
| `np.allclose(a, b)`, `np.sign(a)`, `np.angle(z)`, `np.roots(p)`, `np.bincount(k)` | `Array.allclose(a, b)`, `Array.sign(a)` and so on; `Array.roots` always gives complex numbers |
| `np.linalg.solve`, `np.linalg.norm`, `np.fft.rfft` | `solve` and `norm` from `linalg`, `rfft` from `fft` |
| `rng = np.random.default_rng(42)`, `rng.normal(0, 1, (3, 4))`, `rng.integers(6, size=5)`, `rng.poisson(image)` | `rng = default_rng(42)` from `random`, then the same calls, which draw the same numbers |
| `np.r_[0:1:5j]`, `np.block([[a, b], [c, d]])`, `np.apply_along_axis(f, 1, m)` | `Array.linspace(0.0, 1.0, 5)`, `Array.vstack([Array.hstack([a, b]), Array.hstack([c, d])])`, `Array([f(m[i, :]) for i in range(m.shape[0])])` |
| `np.polynomial.Polynomial([1, 2, 3])`, `Polynomial.fit(x, y, 2)`, `p(x)`, `p.deriv()` | `Polynomial` [from `interpolate`](../reference/polynomials.md), then the same calls |
| `np.poly1d(c)(x)`, `np.poly1d(c).deriv()`, `np.poly1d(c).roots` | `Array.polyval(c, x)`, `Array.polyder(c)`, `Array.roots(c)`, or a `Polynomial(c[::-1].copy())` |
| `np.ma.masked_where(a < 0, a).mean()`, `np.testing.assert_allclose(a, b)` | `a[a >= 0.0].mean()`, `assert Array.allclose(a, b)` |
| `np.random.Generator(np.random.Philox(key=seed))` | `Philox(seed)` from `random`, which draws the same numbers |

An expression such as `x += alpha * direction` runs as one loop with no temporary arrays,
where NumPy builds `alpha * direction` first. `(a * b).sum()` and `a.dot(b)` add in NumPy's
pairwise order, so they keep NumPy's bits too. Integer arithmetic is checked: an `int` array
that overflows panics, where NumPy wraps around without a word.

## 5. Coming

These NumPy habits do not compile today. Each is a gap to be filled, not a design choice, and
[What works and what is coming](../reference/status.md#arrays) tracks them:

| NumPy | Write instead |
| --- | --- |
| `x[1:].reshape(2, 3)` | `x[1:].copy().reshape(2, 3)` |
| `v = a[1:]`, kept | `v = a[1:].copy()` |
| `palette[image]`, with `image` of 2 rows and 4 columns and `palette` of 3 | `palette[image.flatten()].copy().reshape(2, 4, 3)` |
| `c[1, ...]` | `c[1, :, :]` |
| `rng.gamma()`, `rng.binomial()`, `rng.normal(size=5, dtype="f4")` | the [distributions built so far](../reference/random-numbers.md#default_rng), as `f64` and `int` |

When you type a NumPy name that is written another way here, the error says what to write.
File `habits/main.byn`:

```python
def main():
    a = Array([1.0, 2.0, 3.0])
    print(Array.square(a), a.item())
```

```text
$ baryon check habits
error: `Array` has no function `square`
 --> main.byn:3:11
  |
3 |     print(Array.square(a), a.item())
  |           ^^^^^^^^^^^^^^^ not defined
  = note: write `a ** 2`

error: `Array[f64, 1]` has no method `item` taking these arguments
 --> main.byn:3:28
  |
3 |     print(Array.square(a), a.item())
  |                            ^^^^^^^^ not defined
  = note: read the element by its position: `a[0]`

checked 1 file(s): 2 error(s)
```

A loop is not the slow path here that it is in Python: it compiles to machine code, as the
whole-array form does, so writing one costs lines, not speed.
[Loops that run fast](arrays-and-numbers.md#2-loops-that-run-fast) shows `prange` and `simd`,
which spread a loop over cores and vector lanes.

## Where to go next

[Arrays](../reference/arrays.md) in the reference gives every array operation with its cost.
[Arrays and numbers](arrays-and-numbers.md) covers `math`, `random`, `linalg`, `fft` and `stats`
in programs. [Data, files and plots](data-files-and-plots.md) reads and writes NumPy's `.npy`
files and text tables.
