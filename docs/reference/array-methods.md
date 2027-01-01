# Array methods

The methods of [arrays](arrays.md): sums, extremes, means and variances, whole or along an
axis, sorting positions, distinct elements, and the matrix product.
[What works and what is coming](status.md#arrays) says which parts the compiler builds into programs
yet.
## Methods

Version 0 defines these. The standard library (roadmap 1.14) adds the rest of NumPy's familiar
set.

| Method | Result |
| --- | --- |
| `a.copy()` | A new contiguous array with the same elements |
| `a.sum()`, `a.min()`, `a.max()` | The sum, smallest and largest element. The sum of `bool` elements counts the `True` ones and is an `int`, as in NumPy: `(a > 0.0).sum()` is how many elements are positive. The sum of integers is an `int`, or a `u64` for unsigned ones, whatever the elements' own width: see [Sums of integers](#sums-of-integers) |
| `mask.any()`, `mask.all()` | Whether an element of an array of `bool`s is `True`, and whether every one is, over the whole array whatever its rank, as in NumPy: `(a > 0.0).all()`. Of an empty array `any()` is `False` and `all()` is `True`. An array of numbers is compared first, `(a != 0).any()`. Cost: one pass over the whole array |
| `mask.any(axis=k)`, `mask.all(axis=k)` | The same for each line along axis `k`, an array of `bool`s with that axis removed. `axis` can be a tuple and `keepdims=True` keeps the axis. See [Reductions along an axis](#reductions-along-an-axis) |
| `a.prod()` | The product of every element, multiplied from the first in row-major order as NumPy multiplies, so a float product has NumPy's bits. Of `bool`s it is an `int`, and of an empty array 1. See [Reductions along an axis](#reductions-along-an-axis) |
| `a.sum(axis=k)`, `a.prod(axis=k)`, `a.min(axis=k)`, `a.max(axis=k)` | The sums, products, smallest and largest elements along axis `k`: an array with that axis removed. See [Reductions along an axis](#reductions-along-an-axis) |
| `a.sum(axis=(j, k))`, and the same on `prod`, `min`, `max`, `mean`, `var`, `std`, `any` and `all` | The reduction along several axes together. See [Several axes at once](#several-axes-at-once) |
| `a.sum(axis=k, keepdims=True)`, and the same on `prod`, `min`, `max`, `mean`, `var`, `std`, `any` and `all` | The reduction with the reduced axis kept at length 1, so the result has `a`'s rank. See [Keeping the reduced axis](#keeping-the-reduced-axis) |
| `a.mean()`, `a.mean(axis=k)` | The mean of the elements, or of each line along axis `k`, with NumPy's bits. See [Means and variances](#means-and-variances) |
| `a.var(ddof=0)`, `a.std(ddof=0)`, each with `axis=k` | The variance and standard deviation of float elements, dividing by `n - ddof`, with NumPy's bits |
| `a.dot(b)` | The dot product of two rank-1 arrays or vectors of numbers of the same length |
| `a.argmax()`, `a.argmin()` | The position of the largest and of the smallest element of an `Array`, an `i64`. See [Positions and running totals](#positions-and-running-totals) |
| `a.argmax(axis=k)`, `a.argmin(axis=k)` | The position along axis `k` for each place of the other axes. See [Positions in an image](#positions-in-an-image) |
| `Array.unravel_index(indices, a.shape)` | The row and the column of a position. See [Positions in an image](#positions-in-an-image) |
| `Array.where(condition, x, y)` | `x`'s element where `condition` is true and `y`'s where it is not. See [Choosing between two arrays](#choosing-between-two-arrays) |
| `a.cumsum()`, `a.cumprod()`, each with `axis=k` | The running sums and products of an `Array` of rank 1 to 3, a new array: of `a`'s elements in order, or along axis `k` in `a`'s shape. See [Positions and running totals](#positions-and-running-totals) |
| `Array.diff(a)` | Each element of a rank-1 `Array` less the one before it, a new array one element shorter. See [Positions and running totals](#positions-and-running-totals) |
| `a.argsort()` | The positions that put a rank-1 `Array` in rising order, an `Array[i64, 1]`. See [Sorting positions](#sorting-positions) |
| `a.sort()` | Puts a rank-1 `Array` in rising order; `a` must be changeable. See [Sorting](array-order.md#sorting) |
| `a.unique()`, `a.nunique()` | The distinct elements of a rank-1 `Array` in the order they first appear, and how many there are. See [Distinct elements](#distinct-elements) |
| `a.isna()`, `a.notna()`, `a.dropna()`, `a.fillna(value)` | For a rank-1 `Array` of floats, with a NaN taken as missing as in pandas: a mask of `bool`s, a new array without the NaNs, and one with `value` in their place. See [Taking the gaps out](missing-values.md#taking-the-gaps-out) |
| `a.astype(dtype)` | A new array of the same shape with each element converted to `dtype`, as NumPy's `astype` gives; an `Array` only. See [Converting elements](array-ranges.md#converting-elements) |
| `a.round()` | A new array with each element rounded to the nearest whole number, ties to even |
| `a.round(decimals)` | A new array with each element rounded to `decimals` places, NumPy's bits. See [Clipping, rounding and nonzero](#clipping-rounding-and-nonzero) |
| `a.clip(lo, hi)` | A new array with each element raised to `lo` and lowered to `hi`, of any rank; either can be `None`, and they can be named `min=` and `max=`. See [Clipping, rounding and nonzero](#clipping-rounding-and-nonzero) |
| `a.flatten()` | The elements of an `Array` of any rank as a new rank-1 array, row by row. See [Transpose and reshape](arrays.md#transpose-and-reshape) |
| `a.nonzero()` | The positions of the elements of an `Array` that are not zero, as a tuple of one `Array[i64, 1]` for each dimension. See [Clipping, rounding and nonzero](#clipping-rounding-and-nonzero) |
| `a.fill(value)` | Sets every element to `value`; `a` must be changeable |
| `a.tofile(path)` | Writes every element to a binary file, as NumPy's `tofile` does; an `Array` only. See [Array files](files-and-processes.md#array-files) |
| `a.tobytes()` | The elements' bytes as a new `Array[u8, 1]`, as NumPy's `tobytes` gives; an `Array` only. See [Bytes as numbers](array-functions.md#bytes-as-numbers) |

`a.min()` and `a.max()` of an empty array panic, a `Fixed` array with a dimension of length 0 too,
since there is no smallest element of none; NumPy raises `ValueError`. If any element is a float
NaN, the result is NaN, as `numpy.min` gives. Python's `min(x, y)` of two numbers keeps its own rule
instead: it returns `y` only when `y < x`. When `0.0` and `-0.0` tie for the smallest or largest,
`a.min()` and `a.max()`, and their axis forms, return the one met first. NumPy's choice depends on
which SIMD path it runs and is often the last one, so the sign of a zero result can differ from
NumPy's; the two zeros compare equal (roadmap 1.9.186), as in [`quantile` and
`percentile`](statistics.md). Each makes one pass, which ends at the first NaN: four million `f64`s
take 1.3 ms, and 2 ms when they are sorted. From 262,144 floats in one or two dimensions up the
cores share the work, a piece of 131,072 elements or a longer row at a time, with the same result on
any number of them; a NaN then ends the search of its own piece. An image of 4000 by 4000 `f64`s
takes 3.5 ms on four cores and 11.5 on one. Of a whole-array expression, such as `abs(a - b).max()`,
they give the same result without storing the expression ([decision
0041](../decisions/0041-one-pass-reductions.md)); one of `bool`s, and `e.max(axis=k)`, store it
first.

`a.dot(b)` of two `Array`s of different lengths panics, as whole-array arithmetic does:

```text
panic: array lengths differ in dimension 0: 3 and 4
```

`a.fill(value)` changes `a`, so `a` must be a local variable or an `InOut` parameter, as for
assigning to an element. `value` converts to the element type as an assignment would.

```python
from math import sqrt


def residual_norm(residual: Array[f64, 1]) -> f64:
    return sqrt(residual.dot(residual))


def reset(forces: InOut[Array[f64, 1]]):
    forces.fill(0.0)
```

### Positions and running totals

`a.argmax()`, `a.argmin()`, `a.cumsum()` and `a.cumprod()` are NumPy's methods of those names,
and `Array.diff(a)` is `numpy.diff(a)` (roadmap 1.14.9). Each takes a rank-1 `Array` and gives
NumPy's result; `argmax` and `argmin` take [any rank](#positions-in-an-image) too, and `cumsum` and
`cumprod` [two or three dimensions and an `axis`](#running-totals-along-an-axis).

```python
def main() -> None:
    flow = Array([1.5, 4.0, -2.0, 4.0])
    print(flow.argmax(), flow.argmin())  # 1 2
    print(flow.cumsum())                 # [1.5 5.5 3.5 7.5]
    print(flow.cumprod())                # [  1.5   6.  -12.  -48. ]
    print(Array.diff(flow))              # [ 2.5 -6.   6. ]
    print((flow > 2.0).argmax())         # 1
```

- **`argmax` and `argmin` give the first position** when several elements are equal. A NaN
  counts as both the largest and the smallest, as in NumPy, so with a NaN in the array both
  give the position of the first one. Of an array of `bool`s, `mask.argmax()` is the position
  of the first `True`. An empty array panics, where NumPy raises `ValueError`. Complex
  numbers have no order and are a compile error. Four million `f64`s in random order take 1.1 ms,
  as in NumPy; numbers that keep rising to the last take several times as long, since each is
  the largest so far.
- **`cumsum` and `cumprod` work from the left**, one element after another, as NumPy's do, so
  the last running sum can differ in its last bits from [`a.sum()`](#the-order-sum-adds-in),
  which adds in pairs. They take integers, floats and complex numbers; `bool`s count as 0 and
  1 and give an `Array[i64, 1]`.
- **`Array.diff(a)`** is `a[1:] - a[:-1]` as a new array, empty for an array of one element or
  none. NumPy has no `a.diff()` method, so, as for every NumPy function that takes an array,
  it is called through `Array`. For now there is no `n=`, `prepend=` or `append=`.
- **Integers add and multiply in 64 bits**, as in NumPy: the result holds `int`s, or `u64`s for
  unsigned elements ([Sums of integers](#sums-of-integers)). A result that does not fit those
  [overflows](types.md#integer-overflow) as any integer arithmetic does.
- **For now** `diff` takes rank-1 arrays only and has no `axis=`. A view, such as one column
  `grid[:, 0]`, is a rank-1 array.
- **Cost**: one pass each; `cumsum`, `cumprod` and `diff` allocate their result, and an array
  of `bool`s is first copied in 64 bits.

### Running totals along an axis

`cumsum` and `cumprod` of a matrix take an `axis`, as in NumPy (roadmap 1.14.32): axis 0 goes down
each column and axis 1 along each row. An array of three dimensions takes axes 0 to 2 (roadmap
1.14.41), so `c.cumsum(axis=0)` adds up its layers.

```python
def main() -> None:
    m = Array([[3, 1, 2], [0, 5, 4]])
    print(m.cumsum(axis=1))  # rows [3 4 6] and [0 5 9]
    print(m.cumsum(axis=0))  # rows [3 1 2] and [3 6 6]
    print(m.cumsum())        # [ 3  4  6  6 11 15]
```

- **With no axis a matrix is read row by row**, as one long array, and the result has rank 1.
  Three dimensions are read layer by layer in the same way.
- **The axis** may be computed while the program runs, and may count from the end, `-1` for the
  last. One the array does not have panics, where NumPy raises `AxisError`.
- **For now** the array has rank 1 to 3 and holds numbers: `mask.astype(int).cumsum(axis=0)`
  counts along a matrix of `bool`s.
- **Cost**: one pass. With no axis the array is copied first.

### Positions in an image

`argmax` and `argmin` of an `Array` of two or more dimensions count the position row by row, as
NumPy does, and `Array.unravel_index`, NumPy's function of that name, turns it into the row and the
column (roadmap 4.2.18.21).

```python
def main() -> None:
    image = Array([[1.0, 5.0, 2.0], [9.0, 0.0, 3.0]])
    print(image.argmax())                                 # 3
    row, column = Array.unravel_index(image.argmax(), image.shape)
    print(row, column)                                    # 1 0
    print(image.argmax(axis=0))                           # [1 0 1]
    print(image.argmin(axis=1))                           # [0 1]
    rows, columns = Array.unravel_index(Array([1, 5]), image.shape)
    print(rows, columns)                                  # [0 1] [1 2]
```

- **`axis=k`**, or `k` alone, gives the position along that axis for each place of the others: an
  array of `i64` with that axis removed. `axis=-1` is the last. The axis is a whole number written
  in the program, and one that the array does not have is a compile error.
- **Ties and NaNs** follow the rule above, along each line too: the first of equal elements, and
  the first NaN before every number.
- **`Array.unravel_index(indices, shape)`** takes a shape of one, two or three dimensions and
  gives a tuple of that many `int`s. With an `Array[int, 1]` of positions and a shape of two it
  gives the rows and the columns, as `image[rows, columns]` takes them in NumPy. A position
  outside the shape panics, where NumPy raises `ValueError`.
- **Cost**: one pass over the array, which allocates only the result. Along the first axis each
  column is read to its end before the next, which on a large image is about four times slower than
  along the last.

### Choosing between two arrays

`Array.where(condition, x, y)` is NumPy's `where` with three arguments (roadmap 4.2.18.21): a new
array with `x`'s element where `condition` is true and `y`'s where it is not.

```python
from math import inf


def main() -> None:
    height = Array([12.0, 48.0, 71.0, 35.0])
    airmass = Array([4.6, 1.34, 1.06, 1.74])
    up = height > 30.0
    print(Array.where(up, airmass, inf).argmin())         # 2
    print(Array.where(up, height, 0.0))                   # [ 0. 48. 71. 35.]
    print(Array.where(up, 1, -1))                         # [-1  1  1  1]
    print(Array.where(up, height, 0.0).sum())             # 154.0
```

- **Each argument is an array or one value**, at least one is an array, and the three
  [broadcast](array-arithmetic.md#broadcasting) as the operands of `+` do.
- **The condition is a `bool`** or an array of them. NumPy also takes numbers and reads 0 as false;
  here write `a != 0`.
- **`x` and `y` are numbers or `bool`s.** The result has the element type that `x + y` has, so whole
  numbers and floats give floats, and a number literal takes the type of the other. Arrays with a
  unit and arrays of text are not built yet.
- **Both sides are computed for every element**, as in NumPy: `Array.where(a > 0.0, 1.0 / a, 0.0)`
  divides by the zeros too, and keeps none of the results.
- **`numpy.where(condition)`** with one argument is `mask.nonzero()`.
- **Cost**: one pass. In a longer expression it joins the loop of the whole, so
  `Array.where(up, height, 0.0).sum()` stores no array.

### Clipping, rounding and nonzero

`a.clip(lo, hi)`, `a.round(decimals)` and `a.nonzero()` are NumPy's methods of those names
(roadmap 1.14.12), with NumPy's results bit for bit.

```python
import math


def main() -> None:
    grid = Array([[0.125, -3.0], [2.675, math.nan]])
    print(grid.clip(0.0, 1.0))           # [[0.125 0.   ] [1.      nan]]
    print(grid.round(2))                 # [[ 0.12 -3.  ] [ 2.68   nan]]
    print(Array([1234.5, 1250.0]).round(-2))   # [1200. 1200.]
    print(Array([15, 25, 14]).round(-1))       # [20 20 10]
    (wet,) = Array([0.0, 1.5, 0.0, 2.0]).nonzero()
    print(wet)                           # [1 3]
    (rows, columns) = Array([[0, 4], [5, 0]]).nonzero()
    print(rows, columns)                 # [0 1] [1 0]
```

- **`clip` keeps the array's type.** Bounds of another integer type convert to it, and one that does
  not fit panics; NumPy gives the wider type instead.
- **`clip` raises each element to `lo`, then lowers it to `hi`**, NumPy's
  `minimum(maximum(a, lo), hi)`, so when `lo` is above `hi` every element is `hi`. A NaN
  element stays NaN, and a NaN bound makes every element NaN, as in NumPy. Whole numbers with a
  float bound give an array of `f64`, as NumPy promotes them; otherwise the result keeps the
  element type.
- **Either bound can be left out**, as in NumPy (roadmap 1.14.23): `a.clip(None, hi)` only
  lowers, `a.clip(lo)` and `a.clip(lo, None)` only raise, and `a.clip()` copies. The bounds can
  also be named as NumPy names them, `a.clip(min=0.0)`, `a.clip(max=1.0)` or
  `a.clip(0.0, max=1.0)`, or as pandas does, `a.clip(lower=0.0, upper=1.0)`. A bound left out is written `None` itself, not a value that may be
  `None` when the program runs. With one bound, a tie between `0.0` and `-0.0` gives the bound,
  as NumPy's `maximum` and `minimum` do, so `Array([-0.0]).clip(0.0)` is `[0.]`; with two, the
  element is kept, as NumPy's `clip` keeps it.
- **`round(decimals)` rounds half to even at NumPy's scale**: with `f` ten to the power of
  `|decimals|`, it computes `rint(x * f) / f`, or `rint(x / f) * f` for negative `decimals`, so
  `2.675` rounds to `2.68` and the bits match NumPy's, where Python's `round(2.675, 2)` gives
  `2.67`, rounding the exact binary value instead. `decimals` may be given as `decimals=`.
  Whole numbers are copied for `decimals` of 0 or more and rounded to tens, hundreds and so on
  for negative ones, through an `f64` as NumPy does, so a value past `2**53` rounds as that
  float does; a result that does not fit the element type panics, where NumPy wraps.
- **`nonzero` gives a tuple of one array of positions for each dimension**, as NumPy does
  (roadmap 1.14.24): element `k` of the arrays together is the index of the `k`-th element that
  is not zero, in row-major order. A NaN is not zero; `-0.0` is. It takes arrays of numbers and
  of `bool`s of any rank. The tuple cannot index an array yet, so `a[a.nonzero()]` is a compile
  error; `a[a != 0]` chooses the same elements.
- **Complex numbers** are a compile error for all three, and `bool`s for `clip` and `round`.
- **Cost**: one pass and one new array each; `nonzero` reads the array twice, once to count.

### Sorting positions

`a.argsort()` gives the positions of the elements of a rank-1 `Array` in rising order, so
`a[a.argsort()]` is `a` sorted, as [`Array.sort(a)`](array-order.md) gives it, and `a.argsort()[0]` is where its smallest element stands.

```python
prices = Array([189.5, 410.0, 171.0])
order = prices.argsort()
print(order, prices[order])
```

This prints `[2 0 1] [171.  189.5 410. ]`.

- **Equal elements keep the order they stand in**: the sort is stable, as NumPy's is with
  `kind="stable"`. NumPy's default sort may order equal elements another way.
- **NaN goes last**, as in NumPy. `False` comes before `True`.
- **Complex elements have no order** and are a compile error; NumPy sorts them by their
  real part.
- `a` is read, not changed. Arrays of higher rank and NumPy's `axis=` and `kind=` are not
  built.
- **Cost:** about `n` steps, whatever the values: numbers are put in order by their bits, eight at
  a time, on every core above 100,000 elements. Sixteen million random numbers take 0.70 s on one
  core of a 2.3 GHz Xeon and 0.32 on four. Integers in a range not much wider than `n` are counted,
  in one pass, on one core. Up to six arrays of `n` numbers while it runs.

### Distinct elements

`a.unique()` gives the distinct elements of a rank-1 `Array`, each once, in the order they
first appear, as a new array of the same element type. `a.nunique()` gives how many there
are, an `i64`. Both follow pandas, so they work the same on a column of a
[`DataFrame`](dataframes.md), `df.day.unique()`
([decision 0045](../decisions/0045-dataframe.md)), and on
[an array of text](text-arrays.md#distinct-elements).

```python
days = Array([3, 1, 3, 2, 1])
print(days.unique(), days.nunique())
```

This prints `[3 1 2] 3`.

- **The order is the order of first appearance**, as in pandas. NumPy's `np.unique` sorts
  instead: that is [`Array.unique(a)`](array-order.md#distinct-elements-in-order).
- **NaN is one element of `unique`, and `nunique` does not count it**, as in pandas. `0.0`
  and `-0.0` are one element, the one that comes first.
- **Complex elements are a compile error** for now, since the elements are compared by
  sorting them.
- `a` is read, not changed. Arrays of higher rank and pandas's `dropna=` are not built.
- **Cost:** two passes for integers in a range not much wider than `n`, with a table of the
  range, and one with a hash table for numbers of which about a quarter or fewer are distinct, or
  for text. Otherwise that of a sort, as [`argsort`](#sorting-positions) has, and four arrays of
  `n` integers while it runs.

### The order `sum` adds in

Floating-point addition is not associative, so the order a sum adds in changes its last bits and
how much rounding error it collects. `a.sum()` of floats fixes the order: NumPy's pairwise tree,
so the result has the same bits as `numpy.sum` of the same array. Rounding error grows with the
logarithm of the length rather than the length, at the same cost as adding one element at a time.

The bits match NumPy's for an array in its own memory order, a forward-stepped view of one, and
a sum along one axis. NumPy picks its order from the memory layout, and Baryon from the shape,
so three kinds of view match NumPy only to rounding, as accurate but not always to the last bit
(roadmap 1.9.216):

- a sum along several axes when one of the kept axes has length 1, and a whole sum of a stepped
  view that leaves an axis of length 1, such as `a[:, ::2].sum()` of shape `(5000, 3)`;
- the whole sum of a transposed view, `m.T.sum()`, which NumPy adds in memory order;
- a reversed view of rank 2 or more with over 8,192 elements, such as `m[::-1, :].sum()`, which
  NumPy adds in chunks of its 8,192-element buffer.

`mean`, `var` and `std` of the same views differ from NumPy's with their sums.

The elements are taken in row-major order (decision 0008) as one run of `n` values, and summed by
this tree, written in Python:

```python
def pairwise(v):
    n = len(v)
    if n < 8:
        total = -0.0
        for x in v:
            total += x
        return total
    if n <= 128:
        t = list(v[:8])
        whole = n - n % 8
        for i in range(8, whole, 8):
            for lane in range(8):
                t[lane] += v[i + lane]
        total = ((t[0] + t[1]) + (t[2] + t[3])) + ((t[4] + t[5]) + (t[6] + t[7]))
        for x in v[whole:]:
            total += x
        return total
    half = n // 2
    split = half - half % 8
    return pairwise(v[:split]) + pairwise(v[split:])

a_sum = 0.0 + pairwise(elements)
```

The `0.0` added last is the identity of `+`, so an empty array sums to `0.0`. An `f32` array adds
in `f32` throughout, as NumPy does. Integer sums add one element at a time: integer addition is
exact, so the order cannot change the result.

The two halves of the tree do not depend on each other, so from 524,288 elements (4 MB of `f64`) up
the cores share its largest branches. The bits are the same on any number of cores, and inside a
[`prange`](parallel-loops.md) loop, where the core that runs the iteration adds alone. A view whose
elements do not lie side by side, such as a column or `image[::2, ::2]`, is copied 128 elements at a
time, never whole. `a.mean()` and `a.dot(b)` add in the same way. In milliseconds, on a 2.3 GHz
Xeon:

| `f64` elements | One core | Four cores | NumPy 2.5.5 |
| --- | ---: | ---: | ---: |
| `a.sum()`, 1,000,000 | 0.28 | 0.13 | 0.27 |
| `a.sum()`, 16,000,000 | 6.8 | 2.3 | 6.7 |
| `a.dot(a)`, 16,000,000; `(a * a).sum()` in NumPy | 8.2 | 2.6 | 34 |
| `m.T.sum()`, 3000 × 3000, which NumPy adds in memory order | 13 | 2.6 | 3.5 |
| `m[::2, 1:].sum()`, 3000 × 3000 | 5.5 | 0.9 | 2.1 |

### Sums of integers

A camera writes 16-bit counts, and the sum of an image of them does not fit 16 bits. So `sum`,
`prod`, `cumsum` and `cumprod` of integers, whole or along an axis, add in 64 bits as NumPy's do
([decision 0122](../decisions/0122-sums-of-narrow-integers.md)): signed elements and `bool`s give
`int`s, unsigned ones `u64`s. The built-in `sum` of a list, an array or a generator does too, and
so does `sum()` of an array with [missing values](missing-values.md), as in pandas.

```python
def main():
    counts = Array([60000, 60001, 60002]).astype(u16)
    print(counts.sum(), counts.cumsum())   # 180003 [ 60000 120001 180003]
    print(sum(counts))                     # 180003
```

- **To keep a sum in the element type, convert it**: `u16(counts.sum())`, which panics when it
  does not fit. A generic function that returns its own number type cannot return `values.sum()`
  for narrow integers; it adds in a loop, `total += value`.
- **`dot` and `@` keep the element type**, as in NumPy, and so does `a + b`. The dot product of
  16-bit counts overflows; write `(a.astype(int) * b.astype(int)).sum()`.
- **Cost**: one pass on one core. Elements of 8 and 16 bits are added 32,768 at a time in 32 bits,
  which cannot overflow, and only those sums in 64, so a 4-megapixel image of `u16` takes 0.3 ms to
  sum, where NumPy takes 1.5 ms.

A sum of a whole-array expression, such as `(a * b).sum()` or `((u - v) * (u - v)).sum()`,
adds in the same tree, so it has the same bits as storing the expression and summing it, and as
`numpy.sum`.

- **It never stores the expression.** The compiler computes the elements one leaf of the tree at
  a time, at most 128 of them, into a small buffer, sums each leaf, and adds the leaf sums in
  the tree's order ([decision 0041](../decisions/0041-one-pass-reductions.md)). That saves an
  array as large as the expression and a pass over it.
- **It applies to `Array`s of floats, and also of integers and `bool`s**, whose sum of an
  expression, such as `(a * b + r).sum()` or `(a > 0.0).sum()`, keeps one running total and
  checks each `+` for overflow as before.
- **A sum along an axis** of an expression is one pass too, as the next section says.
- **`Fixed` arrays**, which are small, store the expression first.

`a.dot(b)` of floats adds its products in the same tree: each product `a[i] * b[i]` is rounded,
never fused with the add that follows, and the products are summed as `sum` sums its elements. So
`a.dot(b)` has the same bits as `(a * b).sum()` and as `numpy.sum(a * b)`, without building `a * b`.
`numpy.dot` itself calls BLAS, whose order depends on the machine, so its last bits can differ. For
fewer than 8 elements, such as a 3-vector, the tree adds in plain order. The same reasoning fixes
the order of reductions in parallel loops; see [reproducible
reductions](parallel-loops.md#reproducible-reductions).

### Reductions along an axis

`a.sum(axis=k)`, `a.prod(axis=k)`, `a.min(axis=k)` and `a.max(axis=k)` reduce along one axis, as
NumPy's do. The result has `a`'s lengths without axis `k`: each of its elements reduces the line of
elements of `a` along `k` that passes through it. For a grid of shape `(rows, columns)`, `axis=0`
gives one value per column and `axis=1` one per row. A negative axis counts from the last, so
`axis=-1` is the last axis; the axis can also be written without its name, `a.sum(1)`.

| `a` | `a.sum(axis=0)` | `a.sum(axis=1)` |
| --- | --- | --- |
| `Array[f64, 2]` of shape `(3, 4)` | `Array[f64, 1]` of length 4 | `Array[f64, 1]` of length 3 |
| `Array[f64, 3]` of shape `(2, 3, 4)` | `Array[f64, 2]` of shape `(3, 4)` | `Array[f64, 2]` of shape `(2, 4)` |
| `Fixed[f64, (2, 3)]` | `Fixed[f64, (3,)]` | `Fixed[f64, (2,)]` |
| `Array[f64, 1]` of length 5 | one `f64`, the same as `a.sum()` | an error |

The axis is a constant whole number: a literal, a negated literal or a `Final` constant, since the
result's rank depends on it. An axis the array does not have is an error when compiling:

```text
error: axis 2 is out of range for `Array[f64, 2]`, which has 2 axes
```

A float sum along an axis has the same bits as `numpy.sum(a, axis=k)`. NumPy adds in two orders,
and Baryon follows both. When the axis is the innermost in memory, each line is summed by the
pairwise tree of [`a.sum()`](#the-order-sum-adds-in). Otherwise each result starts at `0.0` and
the elements are added one at a time from the first, which reads the array in row-major order.
The innermost axis is the one whose elements lie closest together, ignoring axes of length 1: the
last axis of a new array, but the first of a transpose `m.T`, and the only one of length above 1
in an `n × 1` array. A function's parameter may hold either, so the test runs with the program,
from the strides; it costs one comparison per axis. Integer sums are exact in any order, and
overflow is checked as `+` checks it. A sum along a tuple of axes keeps the row-major rule below.

A sum along an axis of a whole-array expression, such as `((u - v) * (u - v)).sum(axis=0)`,
adds in the same orders without storing the expression (decision 0041's amendment). Along any
axis but the last of floats, each value is computed and added into its place. Along the last,
each row is computed into a one-row buffer and summed by the pairwise tree, so it keeps its
bits. The only memory is the result and one row. An expression's innermost axis is its last;
one exception is a current limit: along an axis followed only by axes of length 1, such as the
first of `n × 1` or the middle of `p × n × 1`, NumPy sums pairwise where Baryon adds one at a
time, so the last bit can differ.

`a.prod()` and `a.prod(axis=k)` start at 1 and multiply the elements one at a time from the
first, in row-major order, along every axis: that is NumPy's order for products, floats included,
so the bits are NumPy's. A product of `bool`s is an `int`, and an empty line gives 1. Integer
overflow is checked as `*` checks it, so a product past the type's range panics where NumPy
wraps around; a `--release` build wraps as NumPy does. Complex numbers multiply as `*` does.

`a.min(axis=k)` and `a.max(axis=k)` follow the rules of `a.min()`: a NaN anywhere in a line makes
that result NaN, and an axis of length 0 panics, even when the other axes are long, as NumPy
raises. An empty result, from a length of 0 in another axis, is fine.
Along the last axis each row of floats or 64-bit integers is scanned several elements at a time,
as `a.max()` scans the whole array, and along the others a row is compared with the results so far
several elements at a time. 64-bit integers are compared one at a time along those axes.

```python
def column_means(samples: Array[f64, 2]) -> Array[f64, 1]:
    """The mean of each column of a table of samples, one row per sample."""
    return samples.sum(axis=0) / samples.shape[0]


def peak_per_channel(signal: Array[f64, 2]) -> Array[f64, 1]:
    """The largest value of each row, one row per channel."""
    return signal.max(axis=-1)
```

Each reduction reads the array once and allocates only its result.

`sum`, `mean`, `var`, `std`, `min` and `max` along one axis of a large `Array` of `f32` or `f64` run
on every core, with the same bits on any number of them, since no line depends on another: sums and
means from 524,288 elements, the others from half as many. Up to 1,024 neighbouring lines are
reduced together, four rows of them at a time, so their results stay in the core's own cache while
the array goes by. Inside a [`prange`](parallel-loops.md) loop the core that runs the iteration does
the work alone. A smaller array, one with fewer than 16 elements along its last axis, integers, and
a tuple of axes are reduced on one core. In milliseconds, for `f64` on a 2.3 GHz Xeon, 15 images of
1024 × 1024 and a table of 3000 × 3000:

| | One core | Four cores | NumPy 2.5.5 |
| --- | ---: | ---: | ---: |
| `images.mean(axis=0)` | 9.5 | 3.6 | 10.8 |
| `images.std(axis=0)` | 12.8 | 5.6 | 63.9 |
| `images.max(axis=0)` | 11.2 | 3.8 | 8.9 |
| `images.mean(axis=2)` | 9.8 | 3.8 | 7.9 |
| `images.std(axis=2)` | 17.2 | 6.7 | 53.7 |
| `images.sum(axis=1)` | 6.6 | 2.3 | 6.2 |
| `table.sum(axis=0)` | 3.2 | 1.3 | |
| `table.T.std(axis=0)` | 8.3 | 4.0 | |

`any` and `all` of an array of `bool`s take an axis the same way: whether a line holds a `True`, and
whether it holds nothing else. A line without elements gives `False` for `any` and `True` for `all`,
as in NumPy. So the rows of a table that hold no NaN are one mask:

```python
from math import isfinite


def complete_rows(table: Array[f64, 2]) -> Array[f64, 2]:
    """The rows of a table whose every value is finite."""
    return table[isfinite(table).all(axis=1)]
```

### Several axes at once

The axis can be a tuple of axes, as in NumPy: `a.sum(axis=(0, 2))` reduces along axes 0 and 2
together, and the result has `a`'s lengths without them. `sum`, `prod`, `min`, `max`, `mean`,
`var`, `std`, `any` and `all` take one, on an `Array` or a `Fixed` array. A tuple that names every
axis gives one element, the same as the reduction with no axis.

| `a` of shape `(4, 3, 5)` | Shape of the result |
| --- | --- |
| `a.sum(axis=(0, 2))`, the same as `a.sum(axis=(2, 0))` | `(3,)` |
| `a.max(axis=(1, -1))` | `(4,)` |
| `a.mean(axis=(0, 1, 2))`, the same as `a.mean()` | one `f64` |
| `a.sum(axis=(0, 2), keepdims=True)` | `(1, 3, 1)` |

```python
def channel_means(images: Array[f64, 3]) -> Array[f64, 1]:
    """The mean of each channel of a stack of images, indexed by row, column and channel."""
    return images.mean(axis=(0, 1))
```

The tuple is written out in the call, each entry a constant as one axis is, and names each axis
once:

```text
error: axis 0 is named twice
```

A float sum along several axes has the bits of `numpy.sum(a, axis=(...))`, which adds in an order of
its own, unless a kept axis has length 1 ([which views differ](#the-order-sum-adds-in)). The reduced
axes at the end of the shape, those that include the last axis and run back from it without a gap,
span one block of memory each time, and each block is summed by the pairwise tree of
[`a.sum()`](#the-order-sum-adds-in). Each result then starts at `0.0`, and the block sums, or the
elements when the last axis is kept, are added into it one at a time in row-major order. So
`a.sum(axis=(0, 2))` is not always `a.sum(axis=2).sum(axis=0)` to the last bit, in NumPy or here.
`mean`, `var` and `std` use these sums and divide by the number of elements reduced. Cost: one pass
over the array, as for one axis.

### Keeping the reduced axis

`keepdims=True` keeps each axis a reduction removes, with length 1, as NumPy's does. The result
then has the rank of the array, so it [broadcasts](array-arithmetic.md#broadcasting) against the
array it came from. `sum`, `prod`, `min`, `max`, `mean`, `var`, `std`, `any` and `all` of an
`Array` take it, along an axis or not:

| `a` of shape `(3, 4)` | Shape of the result |
| --- | --- |
| `a.sum(axis=0, keepdims=True)` | `(1, 4)` |
| `a.max(axis=1, keepdims=True)` | `(3, 1)` |
| `a.mean(keepdims=True)` | `(1, 1)` |
| `a.sum(axis=0, keepdims=False)`, the same as `a.sum(axis=0)` | `(4,)` |

```python
def row_shares(counts: Array[f64, 2]) -> Array[f64, 2]:
    """Each element of a table as a fraction of the total of its row."""
    return counts / counts.sum(axis=1, keepdims=True)
```

The values are those of the reduction without `keepdims`, bit for bit. `keepdims` is written
`True` or `False`, since the result's rank depends on it, for the reason the axis is a constant:

```text
error: `keepdims` must be written `True` or `False`
```

Cost: the reduction, and one copy of its result. **For now** `keepdims=True` is built for an
`Array`; a `Fixed` array reduces without it.

### Means and variances

`a.mean()`, `a.var()` and `a.std()` are NumPy's `mean`, `var` and `std` of the whole array, and
give the same bits as NumPy, because they round in the same places NumPy does:

- `a.mean()` is `a.sum()` divided by `n`, the number of elements. The mean of floats keeps their
  type, so the mean of an `Array[f32, 1]` is an `f32`, and the mean of integers is an `f64`.
- `a.var()` is the mean squared distance from the mean: the [pairwise sum](#the-order-sum-adds-in)
  of `(a - m) * (a - m)`, where `m` is `a.mean()`, divided by `n - ddof`. The keyword `ddof`,
  "delta degrees of freedom", is an `int` and defaults to 0, as in NumPy, which gives the
  population variance; `ddof=1` gives the sample variance, the one Python's
  `statistics.variance` computes.
- `a.std()` is the square root of `a.var()`, with the same `ddof`.

On a column of a `DataFrame` both need `ddof` written, since pandas's default is 1:
[Columns](dataframes.md#columns).

`var` and `std` take arrays of floats; `mean` takes integers too. The mean of an integer array
narrower than 64 bits sums the integers exactly, in `i64`, as `a.sum()` does, and converts the
total to `f64` once, which has NumPy's bits while the total stays below 2⁵³. The mean of `i64` or
`u64` elements converts each one to `f64` and adds them in order, so it never wraps either:
nanosecond timestamps average to the right size. Each addition rounds once, so for totals past 2⁵³
the last bits can differ from NumPy's, which adds the same floats pairwise. `mean` of a complex
array is on [its own page](array-functions.md#parts-of-a-complex-array).

An empty array has no mean: `a.mean()` is NaN, 0 / 0, as NumPy's is, without NumPy's warning.
When `n - ddof` is 0 or less, the variance divides by 0 and is infinity or NaN, again as NumPy's
is.

```python
from math import sqrt


def standardize(x: Array[f64, 1]) -> Array[f64, 1]:
    """`x` shifted to mean 0 and scaled to standard deviation 1: z-scores."""
    return (x - x.mean()) / x.std()


def standard_error(samples: Array[f64, 1]) -> f64:
    """The standard error of the mean of independent samples."""
    return samples.std(ddof=1) / sqrt(f64(len(samples)))
```

`a.mean()` reads the array once. `a.var()` and `a.std()` read it twice, once for the mean and
once for the squares, which are summed as they are computed, one leaf of the pairwise tree at a
time ([decision 0041](../decisions/0041-one-pass-reductions.md)), so no second array is
allocated. NumPy's two-pass formula is used rather than a one-pass running update because it is
NumPy's: a one-pass formula would round in other places and give other bits.

Each also takes an axis, as [`a.sum(axis=k)`](#reductions-along-an-axis) does, by position or as
`axis=`, alongside `ddof`. The result drops that axis, and each element is the statistic of one
line along it: `a.mean(axis=k)` is `a.sum(axis=k)` divided by the length along `k`, with the
bits of `numpy.mean(a, axis=k)`, and `a.var(axis=k, ddof=1)` subtracts each line's mean from the
line, squares, sums along `k` in `a.sum(axis=k)`'s order and divides by `n - ddof`, with the bits
of `numpy.var`. Along an axis they take floats only.

```python
def standardize_columns(table: Array[f64, 2]) -> Array[f64, 2]:
    """Each column of a table of samples, one row per sample, shifted to mean 0 and scaled to
    sample standard deviation 1."""
    return (table - table.mean(axis=0)) / table.std(axis=0, ddof=1)
```

Large arrays run [on every core](#reductions-along-an-axis) and store nothing but the result. For
smaller ones, along any axis but the last, `a.var()` adds each squared difference into its result as
it is worked out, so the only new memory is the means and the result. Along the last axis, or one
that only axes of length 1 follow, it stores the squares in an array the size of `a` before summing
them pairwise: one extra array, written and read once.

### The matrix product

`a @ b` multiplies two `Array`s or two `Fixed` arrays, as NumPy's `@` does:

| `a` | `b` | `a @ b` |
| --- | --- | --- |
| matrix, shape `(n, k)` | matrix, shape `(k, m)` | matrix, shape `(n, m)` |
| matrix, shape `(n, k)` | vector, length `k` | vector, length `n` |
| vector, length `k` | matrix, shape `(k, m)` | vector, length `m` |

For the dot product of two vectors, use `a.dot(b)`. Entry `[i, j]` of the result is the sum over
`p` of `a[i, p] * b[p, j]`, and the number mixing rules of [Types](types.md#number-mixing) give
its element type. The result is a new array, so `x = m @ x` reads the old `x` throughout.

The lengths that meet, `k`, must match. For `Fixed` arrays the compiler checks that; for `Array`s
a mismatch panics when the line runs and names `a`'s last dimension:

```text
panic: array lengths differ in dimension 1: 3 and 2
```

```python
def apply(m: Array[f64, 2], x: Array[f64, 1], b: Array[f64, 1]) -> Array[f64, 1]:
    return b - m @ x
```

Each entry adds its products one at a time, from `p = 0`, so the result has the same bits on
every machine and any number of cores. This order is not part of the language: with the build
option [`--blas`](commands.md#matrix-products-through-blas), `@` of two `f32` or `f64` matrices
calls BLAS, faster still on large matrices, which adds in an order that depends on the machine,
as NumPy's `@` does. Where the last bits must be reproducible in every build, use `dot` and
`sum`, whose order is fixed.

Two `f32` or `f64` matrices are multiplied in blocks that stay in the processor's caches, by the
widest vector registers the machine has, and on every core from about 126 × 126 up. A view, such
as `a.T @ b`, costs the same as an array. These are microseconds for two `f64` matrices, beside
NumPy 2.5 with OpenBLAS, on a 2.3 GHz Xeon with AVX-512:

| Size | One core | NumPy, one core | Four cores | NumPy, four cores |
| --- | --- | --- | --- | --- |
| 8 × 8 | 0.15 | 0.69 | 0.15 | 0.72 |
| 32 × 32 | 2.1 | 1.8 | 2.1 | 1.9 |
| 100 × 100 | 72 | 25 | 70 | 25 |
| 500 × 500 | 6,900 | 3,600 | 2,100 | 1,000 |
| 1000 × 1000 | 45,000 | 27,000 | 13,000 | 8,000 |
| 2000 × 2000 | 350,000 | 190,000 | 91,000 | 49,000 |

NumPy's lead on large matrices is the fused multiply-add, which rounds a product and its sum once
and which not every processor has. Baryon rounds each on its own to give the same bits
everywhere.

When `b` has few columns, up to 24 of `f64` with AVX-512, 12 with AVX and 6 without, `a` is read
where it lies and not copied first, if its rows are contiguous. A 2000 × 2000 matrix times one of 4
columns takes 2.1 ms on one core and 1.3 on four.

The product of a matrix with its own transpose, `a.T @ a` as in a least-squares fit or a covariance,
has the same numbers on both sides of its diagonal, so about half of them are computed and the rest
copied. With up to 100 columns it takes about as long as in NumPy: 0.33 ms for 1000 × 100 `f64`s on
one core of a 2.8 GHz Xeon.

A matrix and a vector on either side of it, both `f32` or both `f64`, are multiplied with several rows
of the matrix read together in the widest registers the machine has, and a large matrix is shared
among the cores: from 131,072 elements up for `m @ v`, from 500,000 for `v @ m`. Each entry still
adds its products one at a time from the first, so the bits are those of the plain loop. For `f64`,
on that Xeon:

| Rows × columns | `m @ v`, one core | four cores | `v @ m`, one core | four cores |
| --- | --- | --- | --- | --- |
| 100 × 100 | 1.3 µs | the same | 1.0 µs | the same |
| 300 × 300 | 12 µs | the same | 11 µs | the same |
| 1000 × 1000 | 0.24 ms | 0.13 ms | 0.24 ms | 0.14 ms |
| 4000 × 4000 | 8.7 ms | 2.8 ms | 10 ms | 3.4 ms |

`Fixed` matrices, integers and arrays of two element types are multiplied by compiled loops on one
core.
