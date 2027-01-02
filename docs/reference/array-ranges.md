# Ranges and conversions of arrays

NumPy's most used names for making one [array](arrays.md) from numbers or from other arrays,
under the same names: `Array.arange` and `Array.linspace` make an array of evenly spaced
numbers, `Array.indices` and `Array.meshgrid` make the [coordinates of a
grid](#grids-of-coordinates), `a.astype(dtype)` converts an array's elements to another number
type (roadmap 1.14.7), and `Array.concatenate` and `Array.stack` join arrays (roadmap 1.14.9). The other
ways to make an array are in [Creating arrays](arrays.md#creating-arrays), and the other
methods in [Methods](array-methods.md#methods).

## Evenly spaced numbers

`Array.arange`, `Array.linspace` and `Array.logspace` are NumPy's `arange`, `linspace` and
`logspace` (roadmap 1.14.7 and 4.2.19.22). The first two give NumPy's results bit for bit.

| Call | Result |
| --- | --- |
| `Array.arange(stop)` | `0, 1, …` below `stop` |
| `Array.arange(start, stop)`, `Array.arange(start, stop, step)` | `start`, `start + step`, … up to but not including `stop`; `step` is 1 when left out and may be negative |
| `Array.linspace(start, stop)`, `Array.linspace(start, stop, num)` | `num` points from `start` to `stop`, both included; 50 points when `num` is left out |
| `Array.linspace(start, stop, num, endpoint=False)` | `num` points from `start`, the last one step short of `stop` |
| `Array.logspace(start, stop, num)` | `num` numbers from `10 ** start` to `10 ** stop`, each the same multiple of the one before; `num`, 50 when left out, and `endpoint` are `linspace`'s |
| `Array.logspace(start, stop, num, base=2.0)` | the same with the powers of another `base` |

```python
def main() -> None:
    print(Array.arange(5))                              # [0 1 2 3 4]
    print(Array.arange(10, 0, -3))                      # [10  7  4  1]
    print(Array.arange(0.0, 1.0, 0.25))                 # [0.   0.25 0.5  0.75]
    print(Array.linspace(0, 1, 5))                      # [0.   0.25 0.5  0.75 1.  ]
    print(Array.linspace(0.0, 4.0, 3, endpoint=False))  # [0.         1.33333333 2.66666667]
    print(Array.logspace(1, 4, 4))                      # [   10.   100.  1000. 10000.]
```

- **`arange` of whole numbers is an `Array[int, 1]` and of floats an `Array[f64, 1]`**, as
  in NumPy. The arguments are all whole numbers or all floats: with an `int` variable `n`,
  write `Array.arange(0.0, float(n), 0.5)`. For now there is no `dtype=`; convert the result
  with [`astype`](#converting-elements), as in `Array.arange(n).astype(f32)`.
- **`logspace` takes the powers, not the numbers**: `Array.logspace(-3, 2, 6)` runs from 0.001 to
  100. It is `base ** Array.linspace(start, stop, num)`, as in NumPy, which is within one unit in
  the last digit of ours, since the two compute a power each its own way. For now `base` is one
  number, and there is no `dtype=` or `axis=`.
- **Prefer `linspace` for floats.** `arange`'s length is `(stop - start) / step` rounded up,
  so a `step` that is not exact in binary can give one element more than expected, as in
  NumPy: `Array.arange(1.0, 1.3, 0.1)` has four elements, the last a little under 1.3.
  `linspace` takes the number of points instead.
- **`linspace` is always an `Array[f64, 1]`**; `start` and `stop` may each be a whole number
  or a float. Its last point, with the end included, is `stop` itself. `num` of 0 gives an
  empty array and of 1 gives `[start]`. For now there is no `retstep=`, `dtype=` or `axis=`.
- **An empty range is an empty array**: `Array.arange(3, 3)` and `Array.arange(5, 2)` have
  no elements.
- **Arguments that give no array panic**, where NumPy raises an error: a `step` of zero, a
  float length that is infinite or not a number, and a negative `num`. Neither function has
  a `Raises`.
- **Cost**: one allocation and one pass.

## Grids of coordinates

`Array.indices` and `Array.meshgrid` are NumPy's `indices` and `meshgrid` for two axes (roadmap
4.7.52): two arrays that hold the coordinates of every element of an image, so that a formula in
`x` and `y` makes the whole image.

| Call | Result |
| --- | --- |
| `Array.indices((rows, columns))` | the row and the column of each element, two `Array[int, 2]` |
| `Array.indices((rows, columns), f64)` | the same as numbers of that type |
| `Array.meshgrid(x, y)` | the `x` and the `y` of each point of the grid of two rank-1 arrays, a row for each `y` |
| `Array.meshgrid(x, y, indexing="ij")` | the same with a row for each `x` |

```python
from math import exp


def main() -> None:
    y, x = Array.indices((3, 4), f64)
    star = exp(-((x - 1.0) ** 2 + (y - 1.0) ** 2) / 2.0)
    print(star.round(2))
    # [[0.37 0.61 0.37 0.08]
    #  [0.61 1.   0.61 0.14]
    #  [0.37 0.61 0.37 0.08]]
```

- **`np.mgrid[:rows, :columns]` is `Array.indices((rows, columns))`.** For a grid that starts
  elsewhere, `np.mgrid[y0:y1, x0:x1]`, add the start to each array: `y + y0` and `x + x0`.
- **The shape is NumPy's `dimensions`** when it is passed by name.
- **The shape has two axes**, and `meshgrid` takes two arrays of one element type. NumPy takes any
  number of either.
- **Another `indexing` panics**, where NumPy raises `ValueError`.
- **Cost**: two arrays of the grid's size. In a hot loop over a large image, compute from the
  loop's `i` and `j` instead, which stores nothing.

## Converting elements

`a.astype(dtype)` is NumPy's `astype` (roadmap 1.14.7): a new array with `a`'s shape and each
element converted to the number type `dtype`. Whole-array arithmetic never changes an element
type by itself beyond the [number mixing rules](types.md#number-mixing), so this is how an
array of counts becomes floats, a mask becomes zeros and ones, or an `f64` array becomes `f32`.

```python
def main() -> None:
    counts = Array([1, 2, 300])
    print(counts.astype(f64) / 2.0)        # [  0.5   1.  150. ]
    print(Array([1.9, -2.9]).astype(int))  # [ 1 -2]
    print((counts > 1).astype(int))        # [0 1 1]
```

- **Each element converts as the call `dtype(x)` converts one number**
  ([Conversions](types.md#conversions)): a float to an integer rounds toward zero, and an
  `f64` to an `f32` rounds to the nearest. `dtype` is an integer, float or complex type,
  written by position or as `dtype=`, and Python's names work: `int` is `i64` and `float` is
  `f64`. A `bool` converts to 0 or 1.
- **A value the new type cannot hold panics**, as the call does: `Array([1, 256]).astype(u8)`
  stops with ``the value does not fit in `u8` ``, and so does a NaN or an infinity converted
  to an integer. NumPy wraps such an integer and leaves such a float undefined; Baryon stops
  instead, because a silently wrapped number is a wrong answer with no error.
- **It always copies**, as NumPy's does by default, the same type included, so changing the
  result leaves `a` as it was. A view converts only its own elements, and the result is
  contiguous.
- **For now** complex elements convert only to a complex type, as `float(z)` is an error for
  one number; `astype(bool)` is not built, and `a != 0` gives the same array; and a `Fixed`
  array has no `astype`.
- **Cost**: one allocation and one pass over the elements, several at a time in a release build,
  its check included ([Conversions](types.md#conversions)): 0.21 nanoseconds an element from `f32`
  to `u8`. A conversion to a float type that is part of a longer expression, or that is only
  reduced, stores no array of its own, except from a longer float type to a shorter:
  `counts.astype(f64).sum()` and `(mask.astype(f64) * weights).sum()` read each element once.
  Neither does the same type, as `a.astype(f64) / 2.0` of an `f64` array, nor `a.copy()` in an
  expression, where `a` is a variable or a field; a view, or a parameter, which may be one, is
  copied first (roadmap 3.1.34).

## Joining arrays

`Array.concatenate` and `Array.stack` are NumPy's `concatenate` and `stack`, for arrays of any
rank (roadmap 1.14.9 and 1.14.15). The arrays are written out in a list or a tuple, or held in a
list, also in a generic function, and `axis=` chooses the axis, the first when it is not given.
`Array.vstack` and `Array.hstack` are the same by NumPy's other names (roadmap 1.14.30), and take
no axis; so is `Array.column_stack`, and `Array([a, b])` of arrays is `Array.stack([a, b])`
(roadmap 1.14.32).

| Call | Result |
| --- | --- |
| `Array.concatenate([a, b, c])` | `a`'s elements, then `b`'s, then `c`'s, along the first axis: for rank-1 arrays, one longer array; for matrices, `b`'s rows below `a`'s |
| `Array.concatenate([a, b], axis=1)` | The same along axis 1: for matrices, `b`'s columns to the right of `a`'s |
| `Array.stack([a, b, c])` | An array of a rank more, with `a`, `b` and `c` along a new first axis: for rank-1 arrays, a matrix with them as its rows, of shape `(3, len(a))` |
| `Array.stack([a, b], axis=1)` | The same with the new axis second: for rank-1 arrays, a matrix with them as its columns |
| `Array.vstack((a, b))` | `a` above `b`: rank-1 arrays become the rows of a matrix, others join along axis 0; a rank-1 array beside a matrix is a row of it |
| `Array.hstack((a, b))` | `a` beside `b`: rank-1 arrays join end to end, others along axis 1 |
| `Array.column_stack((a, b))` | `a` beside `b`: rank-1 arrays become the columns of a matrix, others join along axis 1; a rank-1 array beside a matrix is a column of it, so `Array.column_stack([Array.ones(len(x)), x])` is the matrix of a fit, for one `x` or a matrix of them |
| `Array.block([[a, b], [c, d]])` | A matrix of blocks: `b` beside `a`, and `c` and `d` below them (roadmap 1.14.83). Blocks side by side have as many rows, and the rows of blocks the same width; a rank-1 array is a piece of one row. The lists are written out in the call, and one row alone is `Array.block([a, b])` |
| `Array((a, b))`, `Array([a, b])` | The same as `Array.stack([a, b])` |

```python
def main() -> None:
    morning = Array([1.5, 2.5, 3.5])
    evening = Array([-1.0, 0.0, 9.0])
    joined = Array.concatenate([morning, evening, morning[:1]])
    print(joined)       # [ 1.5  2.5  3.5 -1.   0.   9.   1.5]
    day = Array.stack([morning, evening])
    print(day.shape)    # (2, 3)
    print(day[1, :])    # [-1.  0.  9.]
    week = Array.concatenate([day, day * 2.0], axis=1)
    print(week.shape)   # (2, 6)
    pairs = Array.stack([morning, evening], axis=1)
    print(pairs[0, :])  # [ 1.5 -1. ]
    print(Array.vstack((morning, evening)).shape)  # (2, 3)
    print(Array.hstack((morning, evening)).shape)  # (6,)
    print(Array.column_stack((morning, evening)).shape)  # (3, 2)
    print(Array((morning, evening)).shape)  # (2, 3)
    corner = Array.zeros((2, 2))
    print(Array.block([[corner, day], [pairs, Array.ones((3, 3))]]).shape)  # (5, 5)
```

- **The arrays are only read.** A list or tuple written out in the call is not built, so no array
  moves into it and each can be used afterwards, as the frames of
  [`concat`](dataframe-operations.md) can.
- **A list of arrays** that a loop filled, a function gave or a comprehension makes is joined with
  as many arrays as it holds, and keeps them (roadmap 1.14.79):

  ```python
  def main() -> None:
      tracks: list[Array[f64, 1]] = []
      for speed in [1.0, 2.0, 3.0]:
          tracks.append(speed * Array.linspace(0.0, 1.0, 5))
      print(Array(tracks).shape)               # (3, 5)
      print(Array.concatenate(tracks).shape)   # (15,)
      print(Array.stack(tracks, axis=1)[1, :])  # [0.25 0.5  0.75]
  ```

  An empty list panics, where NumPy raises `ValueError`; only `Array(tracks)` of an empty list
  gives an array, of shape `(0, 0)`. A tuple held in a variable is not taken yet.
- **One element type**, a number type or `bool`. NumPy converts mixed arrays to a common
  type; here that is a compile error, and `astype` converts one first:
  `Array.concatenate([counts.astype(f64), weights])`.
- **One rank**, but for rank-1 arrays beside matrices in `column_stack` and `vstack` (roadmap
  1.14.75). Other arrays of different ranks are a compile error, where NumPy raises `ValueError`
  when the program runs.
- **The axis is a constant**: a literal such as `1` or `-1`, counted from the last as in
  NumPy, or a `Final` constant. It may also be the second argument, `Array.stack([a, b], 1)`.
  An axis outside the result's rank is a compile error, where NumPy raises `AxisError`. For
  `concatenate` the axis is one the arrays have, 0 to rank - 1; for `stack` it is one of the
  result's, 0 to rank, so `Array.stack([a, b], axis=-1)` puts the new axis last.
- **The other lengths must match.** `concatenate` takes any lengths along its axis, empty
  arrays included, and `stack` none: every other length is checked against the first array's
  when the program runs, and a difference panics with
  `array lengths differ in dimension 1: 2 and 1`, where NumPy raises `ValueError`.
- **A view is taken as its own elements**: `Array.concatenate([grid[0, :], grid[:, 1]])` joins
  a row and a column.
- **Cost**: one allocation and one copy of every element.
