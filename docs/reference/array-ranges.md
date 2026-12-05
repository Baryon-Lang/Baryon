# Ranges and conversions of arrays

NumPy's most used names for making one [array](arrays.md) from numbers or from other arrays,
under the same names: `Array.arange` and `Array.linspace` make an array of evenly spaced
numbers, `a.astype(dtype)` converts an array's elements to another number type (roadmap
1.14.7), and `Array.concatenate` and `Array.stack` join arrays (roadmap 1.14.9). The other
ways to make an array are in [Creating arrays](arrays.md#creating-arrays), and the other
methods in [Methods](array-methods.md#methods).

## Evenly spaced numbers

`Array.arange` and `Array.linspace` are NumPy's `arange` and `linspace` (roadmap 1.14.7), and
give NumPy's results bit for bit.

| Call | Result |
| --- | --- |
| `Array.arange(stop)` | `0, 1, …` below `stop` |
| `Array.arange(start, stop)`, `Array.arange(start, stop, step)` | `start`, `start + step`, … up to but not including `stop`; `step` is 1 when left out and may be negative |
| `Array.linspace(start, stop)`, `Array.linspace(start, stop, num)` | `num` points from `start` to `stop`, both included; 50 points when `num` is left out |
| `Array.linspace(start, stop, num, endpoint=False)` | `num` points from `start`, the last one step short of `stop` |

```python
def main() -> None:
    print(Array.arange(5))                              # [0 1 2 3 4]
    print(Array.arange(10, 0, -3))                      # [10  7  4  1]
    print(Array.arange(0.0, 1.0, 0.25))                 # [0.   0.25 0.5  0.75]
    print(Array.linspace(0, 1, 5))                      # [0.   0.25 0.5  0.75 1.  ]
    print(Array.linspace(0.0, 4.0, 3, endpoint=False))  # [0.         1.33333333 2.66666667]
```

- **`arange` of whole numbers is an `Array[int, 1]` and of floats an `Array[f64, 1]`**, as
  in NumPy. The arguments are all whole numbers or all floats: with an `int` variable `n`,
  write `Array.arange(0.0, float(n), 0.5)`. For now there is no `dtype=`; convert the result
  with [`astype`](#converting-elements), as in `Array.arange(n).astype(f32)`.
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
- **Cost**: one allocation and one pass over the elements.

## Joining arrays

`Array.concatenate` and `Array.stack` are NumPy's `concatenate` and `stack` for rank-1 arrays
(roadmap 1.14.9). The arrays are written out in a list.

| Call | Result |
| --- | --- |
| `Array.concatenate([a, b, c])` | A rank-1 array of `a`'s elements, then `b`'s, then `c`'s |
| `Array.stack([a, b, c])` | A matrix with `a`, `b` and `c` as its rows, of shape `(3, len(a))` |

```python
def main() -> None:
    morning = Array([1.5, 2.5, 3.5])
    evening = Array([-1.0, 0.0, 9.0])
    joined = Array.concatenate([morning, evening, morning[:1]])
    print(joined)       # [ 1.5  2.5  3.5 -1.   0.   9.   1.5]
    day = Array.stack([morning, evening])
    print(day.shape)    # (2, 3)
    print(day[1, :])    # [-1.  0.  9.]
```

- **The arrays are only read.** The list is not built, so no array moves into it and each
  can be used afterwards, as the frames of [`concat`](dataframe-operations.md) can. The list
  must be written out in the call: a list held in a variable is not taken yet.
- **One element type**, a number type or `bool`. NumPy converts mixed arrays to a common
  type; here that is a compile error, and `astype` converts one first:
  `Array.concatenate([counts.astype(f64), weights])`.
- **`stack` needs arrays of one length**, and panics with
  `array lengths differ in dimension 0: 3 and 2` otherwise, where NumPy raises `ValueError`.
  `concatenate` takes any lengths, empty arrays included.
- **A view is taken as its own elements**: `Array.concatenate([grid[0, :], grid[:, 1]])` joins
  a row and a column.
- **For now** both take rank-1 arrays only and there is no `axis=`, so a matrix is not
  joined to a matrix, and `stack` always makes rows.
- **Cost**: one allocation and one copy of every element.
