# Arithmetic on whole arrays

Operators and comparisons on whole [arrays](arrays.md), element by element: arithmetic,
broadcasting, comparisons that give masks, and choosing elements with a mask or positions.
[What works and what is coming](status.md#arrays) says which parts the compiler builds into programs
yet.
## Whole-array arithmetic

Arithmetic operators work element by element on whole arrays and views:

```python
x += alpha * direction
residual -= alpha * product
direction = residual + beta * direction
```

- The operands are two arrays whose shapes [broadcast](#broadcasting), as NumPy's do, or an
  array and a single number, which applies to every element. Shapes of `Array` operands are
  checked when the line runs, and shapes that do not broadcast panic; shapes of `Fixed` operands
  are checked when compiling. An `Array` and a `Fixed` array do not combine.
- The number mixing rules of [Types](types.md#number-mixing) apply to the element types.
- `/` of integer arrays gives an `f64` array, as in NumPy, and integer `//` and `%` panic on a
  zero divisor, as they do for two integers. Float division by zero gives NumPy's infinities and
  NaN; [Numbers](types.md#numbers) has the rule.
- `-a` negates each element and `+a` keeps it. Both need an array of numbers.
- `**` raises each element to a power, as `**` on two numbers does: `x ** 2`, `2.0 ** x` and
  `a ** b` of two arrays, and `x **= 2` in place. An integer power is checked for overflow,
  and a negative integer exponent panics, where NumPy raises `ValueError`.
- An expression of element-wise operations runs as a single loop with no temporary arrays.
  `x += alpha * direction` reads each element of `direction` once and writes each element of `x`
  once. Where every array has the shape of the result and lies in memory in one piece, as a
  variable's does and most slices' do not, a release build computes several elements at a time
  whatever the length of the rows: `exp(positions)` of shape `(n, 3)` takes as long as of
  `(3, n)`.
- An intermediate result stored in a name and read once, later in the same function, is not built
  either, when its elements are floats or complex numbers. The compiler moves its expression into
  the one that reads it, so these three lines run as one loop, as `c = (a * b + d) * 0.5` does:

  ```python
  t = a * b
  u = t + d
  c = u * 0.5
  ```

  Results are identical to the bit, and a shape mismatch still panics at the line it is on.
  Reading `t` a second time, changing `a`, `b` or `d` between the lines, a call between them, or
  integer elements keep each line its own loop.
- Assigning an expression to a name, `direction = residual + beta * direction`, means a new array
  for the result. When the expression reads the array the name holds, as this one reads
  `direction`, only whole and not through a slice, and the name owns its array (a variable, or an
  `Owned` or `InOut` parameter), the compiler writes the result into that array instead, so the
  update allocates nothing. `x += alpha * direction` is written in place the same way. The
  meaning does not change: each element is read before it is written.

`@` is the matrix product for rank-2 arrays and `Fixed` matrices, and between a matrix and a
vector; see [The matrix product](array-methods.md#the-matrix-product).

### Broadcasting

Two arrays of different shapes combine element by element when their shapes *broadcast*: when
one can be stretched to the other's shape by repeating it. The rules are NumPy's, so code ported
from NumPy gives the same results:

1. The shapes line up from the last dimension. An array of lower rank counts as having extra
   leading dimensions of length 1: a vector of length 4 against a 3 × 4 matrix is a 1 × 4 row.
2. In each dimension the lengths must be equal, or one of them must be 1.
3. The result has the higher rank, and in each dimension the length that is not 1. An array of
   length 1 in a dimension repeats its one element along it.

| `a` | `b` | `a + b` |
| --- | --- | --- |
| `(3, 4)` | `(4,)` | `(3, 4)`: `b` added to every row |
| `(3, 4)` | `(3, 1)` | `(3, 4)`: `b[i, 0]` added to every element of row `i` |
| `(3, 1)` | `(4,)` | `(3, 4)`: every sum `a[i, 0] + b[j]` |
| `(4,)` | `(1,)` | `(4,)`: the one element of `b` added to each |
| `(2, 3)` | `(4,)` | a panic: 3 and 4 differ and neither is 1 |

```python
def centered(samples: Array[f64, 2]) -> Array[f64, 2]:
    n, m = samples.shape
    means = Array.zeros(m)
    for i in range(n):
        means += samples[i, :]
    means /= n
    return samples - means  # each row minus the column means
```

`None` in a subscript adds a dimension of length 1, as NumPy's `None` (`numpy.newaxis`) does,
so a vector can stand as a column or a row. It takes no dimension of the array, so every
dimension still needs its index or slice: `x[:, None]` and `x[None, :]` of a vector `x` are
views of shape `(n, 1)` and `(1, n)`. Combining the two gives every pair, with no loop written:

```python
def separations(x: Array[f64, 1]) -> Array[f64, 2]:
    return x[:, None] - x[None, :]  # entry [i, j] is x[i] - x[j]
```

Like any slice, `x[:, None]` is a view of `x`'s memory, not a copy; NumPy's `x[None]`, which
leaves the last dimension out, is written `x[None, :]` here.

The rank of the result is known when compiling, so `Array[f64, 2] + Array[f64, 1]` is an
`Array[f64, 2]`. Whether an `Array` repeats along a dimension is known only when the line runs,
from its length there; a pair of lengths that are neither equal nor 1 panics, naming the
result's dimension, the result's length there and the length that does not fit:

```text
panic: array lengths differ in dimension 1: 3 and 4
```

`Fixed` shapes broadcast when compiling: `Fixed[f64, (3, 1)]` plus `Fixed[f64, (4,)]` is a
`Fixed[f64, (3, 4)]`, and shapes that do not broadcast are a compile error.

Writing into an existing array never changes its shape, as in NumPy. So `x += b`, `x -= b` and
the other in-place operators, and assigning into a slice, `grid[:, :] = row`, take operands that
broadcast to the target's shape: `grid += row` adds `row` to every row of `grid`, but `x += b`
with `x` of length 1 and `b` of length 3 panics, since `x` cannot grow. `x = x + b` gives a new
array of length 3 instead.

Cost: an operand that repeats is read again from memory, never copied, so `grid - means` reads
`means` once per row and allocates only the result. For an `Array` the program decides once per
line, before the loop, whether anything repeats; when nothing does, the loop is the same one
arrays of equal shapes run, so broadcasting costs nothing where it is not used.

### Comparisons

A comparison with an array on either side compares element by element and gives an array of
`bool`s, as in NumPy:

```python
def main():
    prices = Array([189.5, 410.0, 190.25, 171.0])
    volume = Array([100, 250, 300, 50])
    print(volume > 75)                          # [ True  True  True False]
    print((prices > 180.0) & (volume >= 250))   # [False  True  True False]
    print(~(prices == 410.0))                   # [ True False  True  True]
    print(250 in volume, 171 not in prices)     # True False
```

- `==`, `!=`, `<`, `<=`, `>` and `>=` compare two arrays whose shapes
  [broadcast](#broadcasting), or an array and a single value. The result is an
  `Array[bool, n]`, or a `Fixed` array of `bool`s, of the broadcast shape. Elements compare as
  two single values do, so the [number mixing](types.md#number-mixing) rules apply:
  `counts > 1.5` compares an integer array as floats.
- `&`, `|` and `^` combine two arrays of `bool`s element by element: and, or, and exclusive or.
  `~mask` is `not` of each element. All four also apply to integer arrays, bit by bit.
- `<<` and `>>` shift single whole numbers only: `a << 1` on an array is an error. Shift each
  element in a loop.
- Python's `and`, `or` and `not` take one `bool`, not an array, so write `&`, `|` and `~`.
  They bind tighter than comparisons, as in Python: the parentheses in
  `(prices > 180.0) & (volume >= 250)` are needed.
- A chain, `0.0 < a < 1.0`, is an error on arrays, since it means `and`. Write
  `(0.0 < a) & (a < 1.0)`.
- An array of `bool`s is not a condition: `if a > 0.0:` is an error, as it is ambiguous in
  NumPy.
- `x in a` is one `bool`, whether any element of an `Array` of numbers or `bool`s, of any rank,
  equals `x`, as NumPy's `(a == x).any()` (roadmap 1.14.25). `x not in a` is its opposite.
  `x` and the elements compare as `==` does, so `2 in prices` finds `2.0` and a NaN is in no
  array. It reads every element once and stores nothing.

A comparison is one loop that writes one byte per element. A comparison of two expressions,
`a * 2.0 <= b + 1.0`, computes both sides inside that loop and stores neither.

### Choosing elements

An array in a subscript chooses elements of an `Array`, as in NumPy. On a rank-1 `Array`:

```python
def main():
    prices = Array([189.5, 410.0, 190.25, 171.0])
    volume = Array([100, 250, 300, 50])
    print(prices[volume > 75])     # [189.5  410.   190.25]
    order = Array([3, 0, 0, 2])
    print(prices[order])           # [171.   189.5  189.5  190.25]
    prices[prices > 400.0] = 400.0
    print(prices)                  # [189.5  400.   190.25 171.  ]
```

- `a[mask]`, with `mask` an `Array[bool, 1]` of the same length, is the elements of `a` where
  `mask` is `True`, in order. A mask of another length panics.
- `a[positions]`, with `positions` an `Array[i64, 1]`, is the elements at those positions, in
  that order; a position may repeat. Each position is bounds-checked as an index is, so one
  below 0 or past the end panics. NumPy counts a negative position from the end; here only a
  negative literal index does, as in [Indexing](arrays.md#indexing).
- A `list` chooses as the array of its items does, as in NumPy: `prices[[3, 0]]` is
  `prices[Array([3, 0])]`. The list is copied into an array first, one allocation.
- Either is a new array that owns its elements, not a view, so it can be kept in a name,
  returned, or chosen from again: `volume[order][volume[order] > 60]`.
- `a[mask] = value` and `a[positions] = value` set every chosen element to one value, which is
  computed first.
- `a[mask] = values` and `a[positions] = values`, with `values` an array of `a`'s type, give
  each chosen element its own value, in order (roadmap 1.14.11). `values` has one element
  for each chosen element, or one element for all of them. Any other length panics with
  `array lengths differ in dimension 0: 3 and 2`, the number chosen and the number given,
  before anything is written; NumPy raises `ValueError`. A position that repeats keeps the
  last value written to it. `values` is only read, and may be `a` itself or a slice of it:
  the elements read are those from before the assignment.
- `values` can also be a `list`, written out or held in a name, `a[mask] = [1.0, 2.0]`: it is
  copied into the array `Array(values)` would build, one allocation, and stored as that array
  is (roadmap 1.14.22). A list of lists gives the rows of a matrix.
- The mask or positions may be taken from `a` itself or a view of it, `idx[idx] = 2` or
  `m[m[0, :]] = False`: they are copied first, one allocation, so every choice is read as it
  was before the store, as in NumPy (roadmap 1.9.94). The same holds for `a[a] += 10`.
- `a[mask] += x`, and `-=`, `*=`, `/=`, `//=`, `%=` and `**=`, change the chosen elements in place.
  `x` is a number or an array with one element for each chosen element. It is NumPy's rule: the
  chosen elements are read, the operator is applied to them as to a whole array, and the results are
  written back. So `counts[[0, 0, 2]] += 1` adds 1 to `counts[0]` once, not twice. As for a whole
  array, `/=` on an array of whole numbers is an error, since the result would be floats.

```python
def main() -> None:
    prices = Array([189.5, 410.0, 190.25, 171.0])
    high = prices > 190.0
    prices[high] = Array([400.0, 190.0])
    print(prices)                  # [189.5 400.  190.  171. ]
    prices[high] *= 2.0
    print(prices)                  # [189.5 800.  380.  171. ]
    prices[[0, 3]] -= Array([0.5, 1.0])
    print(prices)                  # [189. 800. 380. 170.]
    counts = Array([0, 0, 0])
    counts[[0, 0, 2]] += 1
    print(counts)                  # [1 0 1]
```

For now `values` has exactly `a`'s element type, so `prices[high] = [400, 190]`, a list of
`int`s, is an error (`a[mask] = counts.astype(f64)` converts an array), and an array of text or
with missing values takes one value only.

#### Choosing from a matrix

An `Array` of rank 2 or more takes a mask or positions too, as in NumPy (roadmap 1.14.16):

```python
def main() -> None:
    m = Array([[1.0, -2.0, 3.0], [-4.0, 5.0, -6.0]])
    print(m[m > 0.0])               # [1. 3. 5.]
    print(m[m[:, 0] > 0.0])         # [[ 1. -2.  3.]]
    print(m[[1, 0, 1]].shape)       # (3, 3)
```

- `m[mask]`, with `mask` an array of `bool`s of `m`'s rank and shape, is a rank-1 array of
  the elements where `mask` is `True`, in row-major order: row by row, as `m` is stored.
  A mask of another shape panics, naming the first dimension that differs, where NumPy
  raises `IndexError`.
- `m[rows]`, with `rows` a rank-1 mask as long as `m`'s first axis, or `i64` positions, an
  array or a `list`, chooses whole rows: the result keeps `m`'s rank and its other lengths.
  `m[[1, 0, 1]]` of a 2 × 3 matrix is a 3 × 3 matrix. Positions are bounds-checked against
  the first length.
- Each is a new array, as for a rank-1 `Array`. Cost: one allocation, a pass over the mask to
  count, and one copy of each chosen element.
- Assigning to a choice follows the rank-1 rules above (roadmap 1.14.18). `m[mask] = 0.0`
  sets every chosen element, `m[mask] = values` takes a rank-1 `values` with one element for
  each chosen element or one for all, and `m[mask] += x` changes them in place. For rows,
  `m[rows] = values` takes `values` of `m`'s rank and other lengths, with one row for each
  chosen row or one for all: `g[[0, 2]] = Array([[-1, -2, -3]])` sets both rows.
- `values` of a lower rank [broadcasts](#broadcasting) over the chosen rows, as NumPy's does
  (roadmap 1.14.20): its lengths line up with the last lengths of the rows chosen, and each is
  that length or 1. `g[[0, 2]] = Array([-1, -2, -3])` writes one row into both, and
  `g[[0, 2]] = Array([[7], [8]])` fills row 0 with 7 and row 2 with 8. A length that does not
  fit panics before anything is written, naming the dimension. A row repeated among the
  positions keeps the last row written to it, and `m[rows] op= x` changes it once, as in
  NumPy.
- For now a mask of a rank between 1 and the array's, which NumPy takes for the leading axes,
  is an error, and so are positions in an array of rank 2, for which the error shows the line to
  write (roadmap 1.14.36), and a `Fixed` array.

#### Arrays beside other indices

An array of positions, a rank-1 mask or a `list` of either may also stand in any dimension, beside
numbers, slices and other such arrays, as in NumPy (roadmap 1.14.80):

```python
def main() -> None:
    m = Array.arange(12).reshape(3, 4).copy()
    rows = Array([2, 0])
    print(m[rows, 1])               # [9 1]
    print(m[:, [3, 0]])             # the last column, then the first
    print(m[rows, 1:3])             # [[ 9 10]
                                    #  [ 1  2]]
    print(m[rows, [0, 3]])          # [8 3], the elements m[2, 0] and m[0, 3]
    m[m[:, 0] > 3, 0] = -1          # in the rows that start above 3
    m[:, [1, 2]] *= 10
    print(m)                        # [[  0  10  20   3]
                                    #  [ -1  50  60   7]
                                    #  [ -1  90 100  11]]
```

- **Several arrays go in pairs.** `m[rows, columns]` takes one element for each pair of positions,
  not every row with every column. The arrays have one length, or one position that serves all;
  other lengths panic, where NumPy raises `IndexError`.
- **The arrays make one dimension of the result**, and every slice and every dimension left out at
  the end keeps its own. The one dimension stands where the first array stands. When a slice lies
  between two arrays it comes first, and a number counts as an array for this: `c[0, :, order]` of
  a 2 × 3 × 4 array has the shape `(len(order), 3)`, as in NumPy.
- **Each is a new array**, and assigning follows the rules above: one value, an array that
  broadcasts, or `op=`, which changes a position that repeats once.
- Every position is checked before anything is read or written, so a position out of bounds leaves
  the array as it was.

Cost: one allocation, a pass over each array of positions to check it, and one copy of each
element. A mask is turned into an array of positions first. `m[:, columns]` reads the matrix row
by row, in the order it is stored.

Cost: `a[positions]` is one loop and one allocation. `a[mask]` reads the mask twice, once to
count and once to copy, so the result is allocated once at its final size. Assigning an array
to a choice allocates nothing, unless the array is `a` or a slice of it, which is copied
first. An in-place operator allocates one array of the chosen elements.
