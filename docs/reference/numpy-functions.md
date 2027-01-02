# NumPy's functions of arrays

The functions a script in physics or data analysis reaches for beside arithmetic, under NumPy's
names and with its results (roadmap 1.14.47 and 1.14.63 to 1.14.66). `np.roll(a, 1)` is
`Array.roll(a, 1)`, as every NumPy function on [arrays](arrays.md) is called through `Array`. Each
gives a new array, and costs one pass over it, unless the table says otherwise. `T` is any type of
number, `complex128` included.

| Call | Result |
| --- | --- |
| `Array.eye(N, M, k, dtype=T)`, `Array.identity(n)` | Ones on diagonal `k` and zeros elsewhere, `f64` unless `dtype` says otherwise |
| `Array.zeros_like(a)`, `Array.ones_like(a)`, `Array.full_like(a, value)` | An array of the shape and the type of `a`, of one to three dimensions; the first two take `dtype=`, and `dtype=bool` makes a mask |
| `Array.atleast_1d(x)` | An array that holds the number `x`, or a copy of an array of one to three dimensions (roadmap 1.14.83) |
| `Array.diag(v, k)` | The matrix with `v` on its diagonal `k` |
| `Array.diag(m, k)`, `Array.trace(m)` | The diagonal `k` of a matrix, and the sum of its diagonal |
| `Array.fill_diagonal(m, value)` | Nothing: writes `value` on the diagonal of `m` itself |
| `Array.triu(m, k)`, `Array.tril(m, k)` | `m` with zeros below, or above, its diagonal `k` |
| `Array.outer(a, b)`, `Array.kron(a, b)` | Every product `a[i] * b[j]`; the Kronecker product of two lines or two matrices |
| `Array.tile(a, n)`, `Array.tile(a, (down, across))` | A line or a matrix `n` times beside itself, or so many times below and beside itself |
| `Array.repeat(a, n)`, `Array.repeat(a, counts)` | Each element of a line `n` times, or as often as its number in the array `counts` says |
| `Array.repeat(m, n, axis=k)`, `Array.repeat(m, counts, axis=k)` | The same of the rows of a matrix for axis 0, or of its columns for axis 1; without an axis, of its elements in one line |
| `Array.pad(a, n, mode)`, `Array.pad(a, (before, after), mode)`, `Array.pad(m, ((top, bottom), (left, right)), mode)` | `a` with a border: `"constant"`, zeros or `constant_values=`, or the elements that `"edge"`, `"reflect"`, `"symmetric"` or `"wrap"` puts there |
| `Array.diff(a, n, axis=k)` | The differences of neighbours, `n` times over; of one to three dimensions, along the last axis unless `axis` says otherwise |
| `Array.roll(a, shift, axis=k)`, `Array.roll(a, (2, -1), axis=(0, 1))` | The elements moved `shift` places, those past the end coming in at the front; of one to three dimensions, along one axis or two |
| `Array.gradient(f, h)`, `Array.gradient(f, x)` | The slope of `f`, measured `h` apart or at the points `x` |
| `Array.gradient(m, y, x)`, `Array.gradient(m, h, axis=k)` | The slopes of a matrix down its columns and along its rows, two arrays; or one of them |
| `Array.bincount(x, weights, minlength=n)` | How often each whole number occurs in `x`, or the sum of the `weights` beside it |
| `Array.ptp(a)`, `Array.ptp(m, axis=k)` | The largest element less the smallest |
| `Array.isclose(a, b, rtol, atol)`, `Array.allclose(a, b)` | Whether each pair, or every pair, differs by at most `atol + rtol * abs(b)`: `1e-8` and `1e-5` |
| `Array.sign(x)`, `Array.sinc(x)`, `Array.angle(z, deg=True)` | -1, 0 or 1; `sin(pi * x) / (pi * x)`; the angle of a complex number |
| `Array.maximum(a, b)`, `Array.minimum(a, b)` | The larger, or the smaller, number at each place, and NaN where either is NaN; `Array.fmax` and `Array.fmin` give the other number there |
| `Array.nan_to_num(a, nan=0.0, posinf=x, neginf=y)` | A copy of `a` with 0 in place of NaN and the largest and smallest finite numbers in place of the infinities, or the numbers given |
| `Array.isin(a, values, invert=True)` | Whether each element of `a` is among `values`, or with `invert` is not: a mask |
| `Array.intersect1d(a, b)`, `Array.union1d(a, b)`, `Array.setdiff1d(a, b)`, `Array.setxor1d(a, b)` | The distinct numbers in both, in either, in `a` and not in `b`, and in only one, in rising order |
| `Array.digitize(x, bins, right=True)` | The bin each number of `x` falls in: `i` where `bins[i - 1] <= x < bins[i]`, or with `right` where `bins[i - 1] < x <= bins[i]` |
| `Array.convolve(a, v, mode)` | The sums of `a[i] * v[k - i]`: all of them, `"full"`, or `"same"` or `"valid"` |
| `Array.correlate(a, v, mode)` | The sums of `a[k + i] * v[i]`, with the conjugate of a complex `v`: `"valid"`, or `"same"` or `"full"` |
| `Array.append(a, values)`, `Array.insert(a, i, values)` | A line with `values`, a number or a line, after its last element or before its element `i` |
| `Array.delete(a, i)`, `Array.delete(m, i, axis=k)` | A line without its element `i`, or a matrix without its row or its column `i`; an array for `i` leaves out several |
| `Array.count_nonzero(a)`, `Array.count_nonzero(m, axis=k)` | How many elements are not zero, or not `False`: in all, or in each column or row |
| `Array.flatnonzero(a)`, `Array.argwhere(a)` | Where they are: positions in one line, or a row with the position of each |
| `Array.array_equal(a, b, equal_nan=True)` | Whether two arrays have one shape and equal elements; with `equal_nan` a NaN equals a NaN |
| `Array.split(a, n, axis=k)`, `Array.split(a, places)` | A `list` of `n` arrays of one size, or cut before the elements at `places`, a list or an array; of a line, or of the rows or columns of a matrix |
| `Array.array_split(a, n)`, `Array.hsplit(m, n)`, `Array.vsplit(m, n)` | The same with parts whose sizes differ by at most one; of columns; of rows |
| `Array.rot90(m, k)` | A matrix turned by `k` quarters of a turn, against the clock |
| `Array.tri(N, M, k, dtype=T)`, `Array.vander(x, N, increasing=True)` | Ones on diagonal `k` and below it; the powers of each number of `x`, a row for each |
| `Array.ravel_multi_index((i, j), shape)` | The place of row `i`, column `j` in a matrix read row by row, of numbers or of arrays: `Array.unravel_index` the other way round |
| `Array.hanning(M)`, `Array.hamming(M)`, `Array.blackman(M)`, `Array.bartlett(M)`, `Array.kaiser(M, beta)` | Windows of `M` points; [`signal.windows`](window.md) has more |
| `Array.cross(a, b)` | The vector product of two vectors of three elements, or of each pair of rows of two matrices |
| `Array.geomspace(start, stop, num, endpoint=True)` | `num` numbers from `start` to `stop`, each the same multiple of the one before |
| `Array.unwrap(p, discont, axis=k, period=2 * pi)` | Angles without jumps: whole turns are added until no step is longer than half a turn |
| `Array.roots(p)` | Where the polynomial `p`, highest power first, is 0 |
| `Array.polyder(p, m)`, `Array.polyint(p, m, k)` | The coefficients of the `m`-th derivative of `p`, or of its integral with `k` as the constant |
| `Array.poly(zeros)`, `Array.polydiv(p, q)` | The coefficients of the polynomial that is 0 at each of `zeros`; the quotient and the remainder of two polynomials |
| `Array.polyadd(p, q)`, `Array.polysub(p, q)`, `Array.polymul(p, q)` | The coefficients of the sum, the difference and the product of two polynomials |
| `mask.mean()` | The part of an array of `bool`s that is `True` |

`Array.polyfit(x, y, deg, cov=True)` gives the covariance matrix of the coefficients too: see
[Fitting a polynomial](array-functions.md#fitting-a-polynomial).

## An example: a chain of masses

Three equal masses joined by springs between two walls swing in three patterns, the eigenvectors of
one matrix. In a pattern every mass moves with one frequency.

```python
from linalg import LinAlgError, eigh
from math import sqrt


def main() -> Raises[None, LinAlgError]:
    n = 3
    stiffness = 2.0 * Array.eye(n) - Array.eye(n, k=1) - Array.eye(n, k=-1)
    squares, modes = eigh(stiffness)
    print(sqrt(squares).round(4))
    print(Array.allclose(modes.T @ modes, Array.eye(n)))

    first = modes[:, 0] * Array.sign(modes[0, 0])
    print((first / first.max()).round(4))
```

```text
[0.7654 1.4142 1.8478]
True
[0.7071 1.     0.7071]
```

## An example: a field from its potential

`gradient` takes the slope from the points on both sides, and from the nearest pair at the edges,
or the nearest three with `edge_order=2`. For a matrix the first array is the slope down the
columns, so the rows' coordinate comes first, as in NumPy. `roll` reads the neighbours in a lattice
whose edges meet, as in the Ising model.

```python
def main() -> None:
    y = Array.linspace(0.0, 1.0, 3)
    x = Array.linspace(0.0, 3.0, 4)
    xs, ys = Array.meshgrid(x, y)
    potential = xs * xs + 4.0 * ys
    down, along = Array.gradient(potential, y, x)
    print(-along[0, :], -down[:, 0])

    spins = Array([[1, -1, 1], [1, 1, -1], [-1, 1, 1]])
    neighbours = Array.roll(spins, 1, axis=0) + Array.roll(spins, -1, axis=0)
    neighbours += Array.roll(spins, 1, axis=1) + Array.roll(spins, -1, axis=1)
    print(neighbours)
```

```text
[-1. -2. -4. -5.] [-4. -4. -4.]
[[0 4 0]
 [0 0 4]
 [4 0 0]]
```

## An example: a noisy measurement

`convolve` with equal weights that add up to 1 is a running mean, and `mode="valid"` keeps the means
that need no number past the ends. `isin` picks the days of a list, and `digitize` says between
which two limits each number lies.

```python
from math import nan


def main() -> None:
    signal = Array([1.0, 5.0, nan, 2.0, 8.0, 3.0])
    clean = Array.nan_to_num(signal)
    print(Array.convolve(clean, Array.ones(3) / 3.0, mode="valid"))
    print(Array.maximum(clean, 2.0))

    day = Array([3, 4, 4, 5, 7, 9])
    good = Array.isin(day, Array([4, 7, 8]))
    print(clean[good], Array.setdiff1d(day, Array([4, 7, 8])))
    print(Array.digitize(clean, Array([2.0, 4.0, 6.0])))
```

```text
[2.         2.33333333 3.33333333 4.33333333]
[2. 5. 2. 2. 8. 3.]
[5. 0. 8.] [3 5 9]
[0 2 0 1 3 1]
```

`isin` costs a sort of the values and about `log2` of their number for each element, or one look in
a table when they are `int`s that lie close together, such as labels. The four functions of sets
sort both arrays, unless `assume_unique=True` says that neither holds a number twice. `convolve` and
`correlate` cost `len(a) * len(v)` products: for two long arrays
[`fftconvolve`](signal-spectra.md) of `signal` costs far less.

## An example: a boundary around a grid

`pad` with `mode="edge"` puts a border around a grid that holds the value next to it, so that no heat
flows out, and `diff` of the second order then gives how fast each cell warms.

```python
def main() -> None:
    warmth = Array([[0.0, 0.0, 4.0], [0.0, 8.0, 0.0]])
    inside = Array.pad(warmth, 1, mode="edge")
    change = Array.diff(inside, 2, axis=0)[:, 1:-1] + Array.diff(inside, 2, axis=1)[1:-1, :]
    print(change)
    print(change.sum())

    path = Array([1.0, -3.0, 0.0])
    print(Array.polyder(path), Array.polyint(path, k=2.0))
    print(Array.repeat(Array([1.5, 2.5]), Array([3, 1])))
```

```text
[[  0.  12.  -8.]
 [  8. -24.  12.]]
0.0
[ 2. -3.] [ 0.33333333 -1.5         0.          2.        ]
[1.5 1.5 1.5 2.5]
```

## An example: a phase that runs on

A measured phase lies between -pi and pi, so it jumps by a turn while the wave goes on steadily.
`unwrap` takes the jumps out, and the slope of what is left is the frequency. The torque of a force
is a cross product, and `argwhere` lists the hot pixels of an image.

```python
from math import cos, pi, sin


def main() -> None:
    t = Array.linspace(0.0, 1.0, 9)
    turns = 2.0 * pi * 3.2 * t
    wave = cos(turns) + 1j * sin(turns)
    phase = Array.angle(wave)
    print((phase / pi).round(2))
    print((Array.unwrap(phase) / pi).round(2))
    print((Array.gradient(Array.unwrap(phase), t) / (2.0 * pi)).round(6))

    arm, force = Array([0.0, 2.0, 0.0]), Array([10.0, 0.0, 5.0])
    print(Array.cross(arm, force))
    image = Array([[1, 9, 2], [8, 1, 1]])
    print(Array.argwhere(image > 5), Array.count_nonzero(image > 5, axis=0))
    print(Array.insert(Array.geomspace(1.0, 100.0, 3), 0, 0.0))
```

```text
[ 0.   0.8 -0.4  0.4 -0.8 -0.   0.8 -0.4  0.4]
[0.  0.8 1.6 2.4 3.2 4.  4.8 5.6 6.4]
[3.2 3.2 3.2 3.2 3.2 3.2 3.2 3.2 3.2]
[ 10.   0. -20.]
[[0 1]
 [1 0]] [1 1 0]
[  0.   1.  10. 100.]
```

## An example: runs in a log

A detector writes the number of its run beside each reading. `split` with the places where the
number changes gives an array for each run, whatever their lengths.

```python
def main() -> None:
    run = Array([7, 7, 7, 8, 8, 12])
    reading = Array([1.0, 3.0, 2.0, 5.0, 7.0, 4.0])
    starts = Array.flatnonzero(Array.diff(run)) + 1
    for part in Array.split(reading, starts):
        print(part, part.mean())

    zeros = Array([1.0, -2.0])
    p = Array.poly(zeros)
    print(p, Array.polyval(p, zeros))
    x = Array([0.0, 1.0, 2.0])
    print(Array.vander(x, 3) @ p)
```

```text
[1. 3. 2.] 2.0
[5. 7.] 6.0
[4.] 4.0
[ 1.  1. -2.] [0. 0.]
[-2.  0.  4.]
```

## What differs from NumPy

- `Array.roots` always gives complex numbers, since a type is known before the program runs; NumPy
  gives floats when every root is real. `Array.roots(p).real` gives those. The roots can come in
  another order, as the [eigenvalues](linear-algebra.md) they are found as can.
- `Array.sinc` of an `f32` is worked out in 64 bits and rounded once, so it is right to the last
  digit, where NumPy's can be off by one.
- `Array.diag(m)` is a new array, where NumPy's is a view that cannot be written to.
- `Array.isclose` compares two arrays of one shape, or an array and a number, of `f64` and of one
  or two dimensions. [`math.isclose`](array-functions.md#nearly-equal-numbers) is Python's, with
  other bounds.
- `Array.gradient` takes `f64` of one or two dimensions, and `complex128` of one. Convert whole
  numbers: `Array.gradient(counts.astype(f64))`.
- `deg=` and `cov=` are written out as `True` or `False`, since they decide what the call gives.
- What NumPy raises a `ValueError` for, such as too few points for a slope or a negative number in
  `bincount`, is a mistake in the program: it panics with NumPy's message.
- What is given to `maximum`, `minimum`, `fmax`, `fmin`, `isin`, a function of sets, `digitize`,
  `convolve` or `correlate` holds one type of number, where NumPy converts: write
  `Array.maximum(counts.astype(f64), 2.5)`
  ([`astype`](array-ranges.md#converting-elements)). `isin` takes a number, a line or a matrix and
  looks in a line; `return_indices` of `intersect1d` is not built.
- The last bits of a float sum of `convolve` or `correlate` can differ from NumPy's, which depend on
  the machine.
- The counts of `repeat` are an array, `Array([3, 1])`, and not a list. `k` of `polyint` is one
  number for every constant.
- `append` and `insert` take a line of numbers or `bool`s and not of text, and `insert` one place.
  What they add, and the places of `delete` and `split`, can be a list too.
  Each call copies the array, as in NumPy, so a loop that adds one element at a time fills a `list`
  and makes the array at the end: `Array(readings)`. `Array.concatenate` joins matrices.
- `count_nonzero`, `flatnonzero`, `argwhere` and `array_equal` take one or two dimensions, `unwrap`
  `f64` of one or two, and `cross` vectors of three elements, two lines or two matrices.
  `array_equal` of a line and a matrix is a compile error, where NumPy gives `False`.
- The parts that `split` and its neighbours give are copies, where NumPy's are views, and they take
  one or two dimensions, as `rot90` takes two.
- `poly` of complex numbers gives complex coefficients, where NumPy gives floats when the numbers
  come in conjugate pairs; it takes no matrix. `vander` of `u8` or another narrow integer keeps that
  type, where NumPy widens it to 64 bits: write `x.astype(int)`.
- `geomspace` takes two ends on one side of zero, and no complex ones.
- Not built yet: `prepend` and `append` of `diff`, `roll` along three axes at once, `repeat`, `tile`
  and `pad` of three dimensions, and the modes of `pad` that work out a border, such as `"mean"`.
