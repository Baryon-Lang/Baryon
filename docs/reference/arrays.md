# Arrays

[What works and what is coming](status.md#arrays) says which parts of this chapter the compiler
builds into programs yet.

Arrays are the language's reason to exist, so they are built in, not a library. There are two
array types, chosen by one question: is the shape known when the code is written
([decision 0007](../decisions/0007-array-types.md))?

| Type | Shape known | Stored | Use it for |
| --- | --- | --- | --- |
| `Array[T, rank]` | at run time | on the heap | grids, particle arrays, matrices of any size |
| `Fixed[T, shape]` | when compiling | inline, in registers or on the stack | positions, velocities, small tensors |

`Array[f64, 3]` is a 3-dimensional grid of any size. `Fixed[f64, (3,)]` is a 3-vector, and
`Fixed[f64, (3, 3)]` a 3 × 3 matrix. The rank (number of dimensions) of an `Array` is part of its
type; the lengths of its dimensions are not.

A `Fixed` array may have thousands of elements, but it stays on the stack, of which a program has
8 MB on most machines, and every copy of it copies them all. Keep large data in an `Array`.

## NumBaryon

NumBaryon is the name of Baryon's array and numerics layer: what NumPy is to Python. It is a name
for documentation, not a package. Its arrays are built into the language and need no import:
`Array`, `Fixed`, slicing, broadcasting, `@` and the array methods in this chapter. Its libraries
are ordinary standard-library modules, imported under their own names, never under `numbaryon`:

- `math` and `random` for numbers ([random numbers](random-numbers.md));
- `stats` for statistics ([Statistics](statistics.md));
- `linalg` and `fft` for linear algebra and Fourier transforms
  ([Linear algebra and FFT](linear-algebra.md)).

NumBaryon keeps NumPy's names and results wherever it matches NumPy, so this reference often
compares the two.

## Element types

An array's elements are all of one copy type: a number, `bool`, a `Fixed` array, or a struct
declared `Copy`. `Array[Vec3, 1]` with `Vec3 = Fixed[f64, (3,)]` stores N positions as 3N
consecutive `f64`s, with no pointers between them. An operator on the whole of such an array,
`positions * 2.0`, is not built yet, nor are a comparison, `in`, `sum`, `max` and the other methods
that calculate, and `print` of the whole: each is an error that says what to write, such as a loop,
`positions[i] *= 2.0`. Only adding into a part of an array that a parallel loop
[accumulates](parallel-loops.md) is built, `forces[0:2] += 1.0`.

Elements are copy types so that reading an element is always a copy and never a borrow, which keeps
array code free of ownership questions. Arrays of non-copy values (an array of lists) are not in
version 0; use `list` for those.

The one exception is text: `Array[str, 1]` holds strings, stored end to end, and reading an
element borrows it. It has its own chapter, [Arrays of text](text-arrays.md).

An element may also be missing: `Array[f64 | None, 1]` holds numbers any of which may be
`None`, stored as the numbers and one bit for each. See [Missing values](missing-values.md).

## Layout

Arrays are row-major ([decision 0008](../decisions/0008-row-major-arrays.md)): the last index
varies fastest, as in C and NumPy. In `a[i, j, k]`, neighbours in `k` are neighbours in memory, so
the innermost loop of a loop nest should run over the last index:

```python
for i in range(nx):
    for j in range(ny):
        for k in range(nz):
            total += a[i, j, k]  # walks memory in order
```

On Linux an array of 4 MiB or more asks for memory pages of 2 MiB, which are filled and found
faster than those of 4 KiB: adding up the columns of a 4000 by 4000 array takes 38 ms with them and
139 without. An array of more than 32 MiB whose size in bytes a large power of two divides, 1 MiB,
keeps small pages, as one of 4096 by 4096 does: walking down its columns takes steps of a power of two, which fill the
same few places of the processor's cache over and over, and large pages make that worse. A side a
little longer than a power of two, 4104 for 4096, walks fastest.

New pages take long to fill the first time, so on Linux the memory of a freed array of 32 MiB or
more whose size 1 MiB divides is kept for the next array of exactly that size, 256 MiB in all at
most. A loop that copies a 4096 by 4096 array of `f64` on each pass takes 19 ms a pass with it and
38 without.

Arrays of up to 2.5 MiB get the memory of any that were freed before them: a loop that makes three
arrays of 300 by 300 on each pass, `b = a + 1.0`, `c = b * a` and `d = c - b`, takes 45 µs a pass
with it and 138 without. When the arrays of 128 KiB or more take 64 MiB less than they once did, the
memory that none uses goes back to the system. The block of such an array is 2,560 bytes longer than
the array, so that a loop never reads and writes at the same place of two pages at once, which makes
a processor wait.

`Array.zeros` of up to 2.5 MiB is filled with zeros at once. A longer one asks the system for new
memory, whose large pages are cleared only where the program writes. Its small pages are cleared
when it is made, on every core, since threads that add into them, as `a[i, j] += x` in a `prange`
loop does, would wait for each other. Small pages are those at the two ends of an array, up to 4 MiB
together, and all those of an array of less than 4 MiB or of the long ones above, such as 4096 by
4096 `f64`, which takes 9 ms on four cores. Where Linux is set to give no large pages, every page is
small.

A new array is contiguous. A view (a slice) has an offset and a stride per dimension, which is how a
view can skip elements or pick a column without copying.

## Creating arrays

| Expression | Result |
| --- | --- |
| `Array.zeros(shape)` | Every element zero |
| `Array.ones(shape)` | Every element one |
| `Array.fill(shape, value)` | Every element `value`; the element type is `value`'s type |
| `Array(values)` | A rank-1 array with the elements of the list `values`, or of a tuple written out, `Array((2, 3, 4))` |
| `Array([[1.0, 2.0], [3.0, 4.0]])` | An array of rank 2 or more from nested lists, written out or held in variables; see [From nested lists](#from-nested-lists) |
| `a.copy()` | A new contiguous array with `a`'s elements; one move of memory, or one a row for a part cut out, unless `a` skips elements |
| `Array.fromfile(path, dtype)` | A rank-1 array of the elements in a binary file; see [Array files](files-and-processes.md#array-files) |
| `Array.frombuffer(data, dtype)` | A rank-1 array of the elements held in bytes, an `Array[u8, 1]`; see [Bytes as numbers](array-functions.md#bytes-as-numbers) |
| `Array.arange(start, stop, step)` | A rank-1 array of the numbers from `start` up to but not including `stop`, `step` apart; see [Evenly spaced numbers](array-ranges.md#evenly-spaced-numbers) |
| `Array.linspace(start, stop, num)` | A rank-1 `Array[f64, 1]` of `num` points spaced evenly from `start` to `stop`; see [Evenly spaced numbers](array-ranges.md#evenly-spaced-numbers) |
| `Array.logspace(start, stop, num)` | A rank-1 `Array[f64, 1]` of `num` numbers from `10 ** start` to `10 ** stop`, evenly spaced in the logarithm; `base=` raises another number |
| `Array.concatenate([a, b])`, `Array.stack([a, b])` | Arrays joined along an axis they have, or stacked along a new one, `axis=` choosing it; see [Joining arrays](array-ranges.md#joining-arrays) |
| `Array.loadtxt(fname)` | An array of the numbers in a text table, such as a CSV file; see [Text tables](data-files.md#text-tables) |
| `Array.load(file)` | An array read from NumPy's `.npy` file; see [`.npy` files](data-files.md#npy-files) |

`shape` is a tuple of integers with one entry per dimension, `(nx, ny, nz)`, or a single integer
for rank 1. The rank is the tuple's length, and the entries may be any integer values. The tuple may
be written out or held in a value, such as another array's shape, `Array.zeros(image.shape)`, or a
variable `size = (nx, ny)`. A negative entry panics when the line runs,
`array length -2 is negative`, naming the first negative one, where NumPy raises `ValueError`;
two negative entries do too, though their product is positive.

The element type, when the expression does not fix it, is decided in this order:

1. the optional argument after the shape, or after `fill`'s value, as in NumPy's
   `zeros(shape, dtype)`: `Array.zeros((n,), Vec3)` or `Array.zeros((n,), dtype=Vec3)`. `dtype`
   is the only keyword they take, and `Array(values)` takes none: write
   `Array(values).astype(f32)`;
2. otherwise the element type written on the class, `Array[f32, 1].zeros(n)` or
   `Array[f32].zeros((n,))`, where a rank written there must match the shape's;
3. otherwise the type the context needs, such as a parameter's or an annotated variable's type:
   `masses: Array[f32, 1] = Array.zeros(n)`;
4. otherwise `f64`, as NumPy's default is `float64`.

Two of them that disagree are an error, such as `Array[f64, 1].zeros(n, dtype=f32)`.

In a generic function the element type may be the function's type parameter, when the parameter
is bounded by `Number` or `Float`. The array is then built at the type of each call:

```python
def twice[T: Number](values: Array[T, 1]) -> Array[T, 1]:
    result = Array.zeros(len(values), T)
    for at in range(len(values)):
        result[at] = values[at] + values[at]
    return result
```

`twice(Array([1, 2, 3]))` gives `[2 4 6]`, an array of `int`, and `twice(Array([1.5, 2.0]))`
gives `[3. 4.]`. A parameter with no bound has no zero, so `Array.zeros(n, T)` is an error there.
Under `Copy` the parameter may also stand for a tuple or an optional, which an array cannot
hold: a call that makes such an array, as `filled((1, 2.5), 3)` for
`def filled[T: Copy](x: T, n: i64) -> Array[T, 1]`, is reported as not built yet (issue #975).
For an array with missing values write `Array[f64 | None, 1]` itself.

`Array.zeros` of numbers or `bool`s costs no pass over a large array: the operating system hands out
memory that already holds zeros, and each part takes real memory only when the program first touches
it, but for the parts that [Layout](#layout) says are cleared at once. So start from `zeros`, not
`ones` or `fill`, when a loop is about to write every element, above all a
[`prange`](parallel-loops.md) loop, whose cores then share that first touch too.

A [union](structs.md#unions-of-structs) has no zero or one either, so `Array.zeros` and
`Array.ones` of a union are errors: no member is picked to stand for the union. Name the members
the array starts with instead, in a list with the array type written out, or repeat one member
with `Array.fill`:

```python
Shape = Circle | Square

shapes: Array[Shape, 1] = Array([Circle(1.0), Square(2.0)])
walls: Array[Shape, 1] = Array.fill(100, Circle(0.0))
```

### From nested lists

Lists written inside lists give an array of rank 2 or more, as NumPy's `np.array` does. The
rank is how deep the lists go, and the shape is read from the lists:

```python
grid = Array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])  # Array[f64, 2], shape (2, 3)
cube = Array([[[1, 2], [3, 4]], [[5, 6], [7, 8]]])  # Array[int, 3], shape (2, 2, 2)
weights: Array[f64, 2] = Array([[1, 2], [3, 4]])  # whole numbers written, floats stored
```

The element type follows the rules of a rank-1 `Array(values)`: the type the lists hold, or the
type the context needs. The lists are never built: the array is allocated at its shape and each
element is written into place, one allocation in all.

Whole numbers written beside floats are floats, in any order and at any rank, as in NumPy (roadmap
1.14.59):

```python
start = Array([1, 2.5])  # Array[f64, 1]: [1.  2.5]
grid = Array([[1, 2.5], [3, 4]])  # Array[f64, 2]
```

The whole numbers are written in the call; the floats may be any expression,
`Array([0, math.pi / 2])`. A whole number held in a variable is converted by hand,
`Array([f64(n), 2.5])`. A whole number first in the list that no `f64` holds exactly, such as
`9007199254740993`, is an error where NumPy rounds it, and a plain list `[1, 2.5]` is still an
error: a list holds one type.

A tuple written out is read as a list, at any level, so rows may be written `(1.5, 2, 3)`. Arrays
written out are stacked as the rows of a new array, `Array((a, b))`, the same as
[`Array.stack([a, b])`](array-ranges.md#joining-arrays) (roadmap 1.14.32):

```python
grid = Array([(1.5, 2, 3), (4, 5, 6)])  # Array[f64, 2], shape (2, 3)
first = Array((1.0, 2.0))
both = Array((first, first * 2.0))  # shape (2, 2); `first` is only read
```

Every list at one depth must have the same length. NumPy raises `ValueError` for a ragged list
when the program runs; Baryon checks the shape when it compiles:

```text
error: the lists that make an array must all have the same length at each depth: this one has 3 items, the first at its depth has 2
 --> main.byn:2:28
  |
2 |     a = Array([[1.0, 2.0], [3.0, 4.0, 5.0]])
  |                            ^^^^^^^^^^^^^^^ expected 2 items
```

Lists held in variables work too: the whole list of rows, or a row beside one that is written out:

```python
rows = [[1.0, 2.0], [3.0, 4.0]]
grid = Array(rows)  # Array[f64, 2], shape (2, 2)
row = [1.0, 2.0]
below = Array([[5.0, 6.0], row])  # shape (2, 2)
```

Their lengths are known only when the program runs, so the shape is read from the first list
at each depth and every other list is checked against it before the array is allocated. A
ragged list panics there, naming the dimension and the two lengths, where NumPy raises
`ValueError`. The array is a copy: changing `rows` afterwards leaves it as it was. An empty
`rows` gives an array of shape `(0, 0)`, one zero for each depth the type has, where NumPy's
`np.array([])` gives `(0,)` because it cannot see the type. Cost: one pass to check the lengths
and one to copy the elements, one allocation.

### Fixed arrays

A `Fixed` array is created by calling its type with its elements, or with one of the same
functions without the shape:

```python
Vec3 = Fixed[f64, (3,)]
Mat3 = Fixed[f64, (3, 3)]

origin = Vec3.zeros()
up = Vec3(0.0, 0.0, 1.0)
identity = Mat3((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
```

The type may also be written out: `Fixed[f64, (3,)].zeros()`.

A rank-1 `Fixed` array unpacks like a tuple of its elements: `x, y, z = up`. So does a rank-1
`Array` of numbers, a row, a column or another slice included, `x, y = centroid_com(data)` or
`x, y = positions[0, :]`: its elements are read and the array stays usable. Its length is checked
when the line runs, and another length panics with both counts, `too many values to unpack
(expected 2, got 3)`, where NumPy raises `ValueError`.

An array of rank 2 or more unpacks into its rows, as in NumPy: `first, second = grid`, and its
columns with `x, y = grid.T`. Each name gets a copy of its row, since a name cannot hold a view,
so changing `first` leaves `grid` as it was; in NumPy it changes `grid` too. The cost is one copy
of the array. It works on a line of its own; as one of several values, `(a, b), n = (grid, 1)`,
it is a compile error.

## Shape

`a.shape` is a tuple of the dimension lengths, `len(a)` is the length of the first dimension, and
`a.size` is the total number of elements, as in NumPy. `a.ndim` is the number of dimensions, the
rank, which the compiler knows for every array. For a `Fixed` array, all four are
compile-time values.
`a.shape[k]` takes a constant `k`, a literal or a `Final`; a negative one counts from the end, so
`a.shape[-1]` is the length of the last dimension.

## Indexing

`a[i, j, k]` takes one integer index per dimension and gives the element, by copy. Assigning to it,
`a[i, j, k] = 1.0`, changes the element, which requires that `a` can be changed: a local variable or
an `InOut` parameter.

**Dimensions left out at the end are read whole**, as in NumPy: `m[0]` is `m[0, :]`, the first row
of a matrix, `c[0]` the first image of a stack, and `m[1:3]` the rows 1 and 2. What they give is a
view, as a [slice](#slicing) is, so nothing is copied, writing to it changes the array, and keeping
it under a name needs `.copy()`:

```python
def main():
    m = Array.arange(6.0).reshape(2, 3)
    print(m[0], m[1].sum(), len(m[0]))
    m[0] = 7.0
    m[1] += m[0]
    m[1][2] = -1.0
    first = m[0].copy()
    print(m, first)
```

```text
[0. 1. 2.] 12.0 3
[[ 7.  7.  7.]
 [10. 11. -1.]] [7. 7. 7.]
```

`m[i][j]` is the element `m[i, j]`, compiled to the same code, so neither is faster. A
[`DeviceArray`](gpu.md) on a GPU needs every index written. A loop over the rows, `for row in m`,
is not built yet: write `for i in range(len(m))` and read `m[i]`.

Indices count from 0. A negative literal counts from the end, as in Python: `a[-1]` is the last
element, and `a[:-1]` all but the last; `-0` is 0, the first. So does any negative constant, a
`Final` such as `NEG: Final = -1` or an expression of constants such as `1 - 3`, in an index or a
slice bound, checked or unchecked: `a[NEG]` is `a[-1]`. An index computed at run time must be
in range, from 0 to the dimension's length minus 1; a negative one panics. This differs from Python
on purpose: in a stencil, `u[i - 1]` with `i` at 0 is almost always a bug, and Python's rule would
silently read the far edge of the grid instead of stopping.

### Bounds checks

Every index is checked against its dimension in every build mode, and an index out of range panics
with the index, the dimension and its length ([decision 0010](../decisions/0010-bounds-checks.md)).
Inside `for i in range(start, stop)`, the compiler makes a check once, before the loop, when the
index moves by the same step on every pass and the array's shape does not change in the loop. The
index may add or take away a constant and up to four values. Each is `i` or a value the loop does
not change, alone or multiplied by a constant or by another value the loop does not change: `a[i]`,
`u[i - 1]`, `b[row, i + 1]`, `row[i + shift]`, `row[i * step]`, `grid[row * width + i]` and
`a[n - 1 - i]` all qualify. If those checks pass for the first and last pass, the loop runs without
them; if one fails, the loop runs with every check and panics at the same element, with the same
message, as it would otherwise. So most loops pay nothing.

A nest of loops makes such checks once for all its loops. In `for row in range(rows):` around
`for column in range(columns):`, `a[row, column]` is checked before the outer loop, since the inner
one goes through the same columns for every row. An inner loop that stops elsewhere on each pass,
such as `for column in range(row)`, makes its checks each time it starts. A check behind a test of
two integers that never change, such as `if colors < channels:`, is made once too, and only counts
when the test holds.

Indices into `Fixed` arrays are checked when compiling wherever the index is a compile-time value,
a literal or a `Final` constant: one past its dimension's length, counting from the end when
negative, is a compile error, such as `index 5 is out of range for dimension 0 of length 3`
for `v[5]` on a `Fixed[f64, (3,)]`, and one in range needs no check when the program runs.

### Unchecked access

Inside `with unsafe:`, `a.unchecked[i, j]` reads or writes an element with no bounds check. An index
out of range there is undefined behavior: the program may crash or silently corrupt memory. Use it
only where a benchmark shows the check costs time the compiler could not remove, and say in a
comment why the index is in range. Outside `with unsafe:`, `a.unchecked[i]` is a compile error that
says to move the access inside one or to index `a[i]`.

Only the bounds check is skipped. `a.unchecked[i]` is the element `a[i]` to every other check, so
`f(a[0], a.unchecked[0])` with an `InOut` parameter is the same error as `f(a[0], a[0])`, and a
parallel loop treats an unchecked write as a write to `a`. `.unchecked` exists on an `Array` and a
`Fixed` only; on a list it is a compile error, since a list's index is always checked.

```python
with unsafe:
    total += a.unchecked[indices[k]]  # every entry of indices is < len(a), checked at load time
```

## Slicing

`a[start:stop:step]` on a dimension selects a range of it, as in Python; `a[:, 0]` takes column 0 of
a matrix. A slice is a view: it refers to `a`'s memory and copies nothing. How views may be used is
in [Values and references](values-and-references.md#slices).

`start` and `stop` must lie within the dimension, and a slice out of range panics rather than being
shortened. Python shortens it silently; here, as with indices, a range that does not fit the array
is treated as the bug it usually is. Negative literals and constants count from the end, as with
indices.

`None` among the indices adds a dimension of length 1 to the view, for
[broadcasting](array-arithmetic.md#broadcasting): `x[:, None]` is a vector seen as a column, and
`x[None]` as a row.

A view, a frame's column `df["a"]`, the elements an array chooses, `a[a < 0.0]`, or an element
of an array with missing values is not yet a target of unpacking or of a `for` loop, as in
`a[0:2], n = pair` or `for a.T in mats:`. That is a compile error that says to assign it in a
statement of its own, `a[0:2] = value`, which writes the elements. A target that an assignment
refuses, such as an element of a text array or a property, is refused the same way there.

### Transpose and reshape

`a.T` is the transpose of an array of two or more dimensions, all its axes the other way round,
and `a.reshape(n, m)`, or `a.reshape((n, m))`, reads
the elements of an array in a new shape of 1 to 4 dimensions, in row-major order. Both are views,
as in NumPy ([decision 0074](../decisions/0074-transpose-and-reshape-views.md)): they copy
nothing, and writing through one changes `a`. They follow the rules of a slice, in
[Values and references](values-and-references.md#slices): pass one to a function, use it in an
array expression, or assign into it, but copy it, `a.T.copy()`, to keep it in a name. An array
made in the same expression [needs no copy](#keeping-a-new-array-in-another-shape).
`a.transpose()` is `a.T` by NumPy's other name.

```python
def main():
    a = Array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    print(a.T @ a)                # the 3 by 3 product, with no copy of a
    a.T[0, 1] = 50.0              # writes a[1, 0]
    flat = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    flat.reshape(2, 3)[1, :] = 0.0
    print(flat)                   # [1. 2. 3. 0. 0. 0.]
    rows = flat.reshape(2, 3).copy()
```

The shape may also be a tuple that a variable, a call or another array gives, as in
`noise.reshape(data.shape)`; the result has one dimension for each of its items. A list cannot
say how many dimensions the result has, so it is a compile error.

The lengths of `reshape` must hold as many elements as `a` has, and none may be negative; other
lengths panic when the line runs, with both counts, where NumPy raises `ValueError`. Lengths that
are negative, or whose product does not fit in an `int`, panic saying so, in a release build as
well: their product is never allowed to wrap round to the array's size.

One length may be written `-1`, and is then worked out from the others, as in NumPy:
`a.reshape(3, -1)` is three rows of as many columns as it takes, and `a.reshape(-1)` is `a` as one
row (roadmap 1.14.34). Lengths that do not divide the elements evenly panic:
`Array.arange(15).reshape(4, -1)` says that an array of size 15 does not fit a shape of 12 elements,
the 4 by 3 that comes nearest. So does a length of 0 beside the `-1`, since any length would do.
Only a `-1` written in the call is worked out: a length that the program computes as -1 panics, as
any negative length does, and two in one call are a compile error.

#### Keeping a new array in another shape

`reshape` of an array made in the same expression, by a call or an operation, gives that array
itself in its new shape (roadmap 1.14.35). Nothing else holds the array, so it can be kept, returned
or stored with no `.copy()`, and no element is copied:

```python
def main():
    a = Array.arange(15).reshape(3, 5)
    b = (a * 2).reshape(5, 3)     # a * 2 is a new array
    b[0, 0] = 99                  # a does not change
    print(a.shape, b.shape)       # (3, 5) (5, 3)
    c = a.reshape(5, 3).copy()    # a still holds its array, so c needs a copy
```

`c = a.reshape(5, 3)` is a compile error: NumPy would let `a` and `c` show the same elements, and a
Baryon name owns its array alone. The transpose of a new array, `Array.arange(6).reshape(2, 3).T`,
still needs a copy to be kept, and so does the reshape of a quantity array: reshape first and
multiply by the unit last, `x = Array.arange(6.0).reshape(2, 3) * u.m`.

#### An order of axes

`c.transpose(1, 2, 0)`, or `c.transpose((1, 2, 0))`, puts the axes of an array in the order you
write (roadmap 1.14.40): axis 0 of the view is axis 1 of `c`, axis 1 is axis 2, and axis 2 is
axis 0. It is a view under the same rules as `c.T`. Name every axis once, each as a constant, a
literal or a `Final`; a negative one counts from the last. A colour picture is the usual reason:
files hold it as rows, columns and channels, and many calculations want the channels first.

```python
def main():
    picture = Array.zeros((480, 640, 3))              # rows, columns, channels
    planes = picture.transpose(2, 0, 1).copy()        # channels, rows, columns
    print(planes.shape, picture.T.shape)              # (3, 480, 640) (3, 640, 480)
    picture.transpose(2, 0, 1)[0, :, :] = 1.0         # writes picture[:, :, 0]
    print(picture[0, 0, :])                           # [1. 0. 0.]
```

An array lies in memory with its last axis next to each other, and a view does not move it, so a
long calculation over a transpose may run faster on a copy.

Current limits, each a compile error that says it is not built yet: `reshape` of a slice, a
parameter or a field, or of a `case` capture of one, which may not lie in memory in the order the
new shape reads (NumPy copies then), so copy it first, `a[1:].copy().reshape(2, 3)`; and `order=`.
The transpose of an array of one dimension, which NumPy gives as the array itself, is a compile
error that says so.

`a.flatten()` is the elements of an array of any rank, or of a view of one, as a new rank-1 array,
row by row (roadmap 1.14.30). It always copies, so it can be kept in a name and changed without
changing `a`. NumPy's `a.ravel()`, which gives a view where it can, is `a.reshape(-1)`.

```python
def main():
    a = Array([[1, 2, 3], [4, 5, 6]])
    print(a.ndim, a.flatten())    # 2 [1 2 3 4 5 6]
    print(a.T.flatten())          # [1 4 2 5 3 6], column by column
    a.reshape(-1)[0] = 9          # writes a[0, 0]
```

Flattening costs one allocation and one pass over the elements.

## More on arrays

This chapter continues on these pages:

| Page | What it covers |
| --- | --- |
| [Arithmetic on whole arrays](array-arithmetic.md) | Operators on whole arrays, broadcasting, comparisons and masks, choosing elements |
| [Array methods](array-methods.md) | `sum`, `min`, `max`, `mean`, `var`, `std`, whole or along an axis, `argsort`, `unique`, `dot`, and the matrix product `@` |
| [Sorting, searching and distinct elements](array-order.md) | `Array.sort`, `a.sort()`, `Array.flip`, `Array.searchsorted` and `Array.unique` |
| [NumPy's functions of arrays](numpy-functions.md) | `Array.eye`, `diag`, `zeros_like`, `roll`, `gradient`, `outer`, `kron`, `bincount`, `isclose`, `sign`, `maximum`, `isin`, `convolve`, `roots` and others |
| [Ranges and conversions of arrays](array-ranges.md) | `Array.arange`, `Array.linspace`, `a.astype(dtype)`, `Array.concatenate` and `Array.stack` |
| [Bytes, printing and functions of arrays](array-functions.md) | `Array.frombuffer` and `tobytes`, `print(a)`, math functions, exact sums, `Array.interp` and random numbers |
