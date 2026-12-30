# Sorting, searching and distinct elements

NumPy's functions that put an [array](arrays.md) in order, turn it round, look numbers up in an
ordered one or find its distinct elements, under NumPy's names and with its results (roadmap
1.14.29). `np.sort(a)` is `Array.sort(a)`, as every NumPy function on arrays is called through
`Array`.

| Call | Result |
| --- | --- |
| `Array.sort(a)` | A new array of the elements of `a` in rising order; of a matrix, each row sorted |
| `Array.sort(m, axis=0)` | A new matrix with each column sorted |
| `a.sort()` | Sorts the rank-1 array `a` itself and gives nothing back |
| `Array.flip(a)` | A new array with the elements in reverse order, along every axis |
| `Array.flip(m, axis=0)`, `Array.flip(m, axis=1)` | A new matrix with its rows, or its columns, in reverse order |
| `Array.flip(c, axis=k)` | The same of an array of rank 3, along axis 0, 1 or 2 |
| `Array.searchsorted(a, v)` | Where `v`, a number or an array of them, goes in the ordered array `a` |
| `Array.unique(a)` | The distinct elements of `a` in rising order |
| `Array.unique(a, return_counts=True)` | Those, and how many times each appears |

```python
def main() -> None:
    counts = Array([2, 1, 5, 3, 7, 4, 6, 8])
    print(Array.sort(counts), Array.flip(counts))
    counts.sort()
    print(counts, Array.searchsorted(counts, 5))

    grid = Array([[3, 1], [2, 5]])
    print(Array.sort(grid, axis=0))
    print(Array.flip(grid, axis=1))

    throws = Array([4, 2, 4, 6, 2, 4])
    faces, times = Array.unique(throws, return_counts=True)
    print(faces, times)
```

```text
[1 2 3 4 5 6 7 8] [8 6 4 7 3 5 1 2]
[1 2 3 4 5 6 7 8] 4
[[2 1]
 [3 5]]
[[1 3]
 [5 2]]
[2 4 6] [2 3 1]
```

## Sorting

- **NaN goes last**, as in NumPy, and equal elements keep the order they stand in, so `-0.0` and
  `0.0` stay as they were.
- **`a.sort()` changes `a`**, so `a` is a local variable, a slice of one, `a[2:6].sort()`, or an
  `InOut` parameter. It gives `None`, as in NumPy: `b = a.sort()` does not hold the sorted array.
- **From largest to smallest** is the same slice as in NumPy: `Array.sort(a)[::-1]`.
- **To sort one array by another**, use the positions: `names[scores.argsort()]`
  ([Sorting positions](array-methods.md#sorting-positions)).
- `a` holds whole numbers or floats and has rank 1 or 2. An array of `str` is sorted by its
  positions, `words[words.argsort()]`. NumPy's `kind=` and `order=` are not built.
- **Cost for `f64`:** with the vector instructions of an x86-64 processor, AVX2 or AVX-512, and on
  every core from 300,000 numbers on. On one core of a 2.3 GHz Xeon a thousand random numbers take
  3.7 microseconds, a million 8.7 ms and 16 million 215, or 102 on four cores, where NumPy takes 160
  on one with AVX-512. NaN and `-0.0` add little.
- **Cost for `i64`, and for `f64` on other processors:** about `n` steps, whatever the values. The
  sort puts the numbers in order by their bits, eight at a time, and compares only neighbours. More
  than 100,000 are divided into parts of 8,192 to 65,536 first, which every core sorts. A million
  take 24 ms on one core of the same machine. Integers in a range not much wider than their number,
  up to a million different ones, are counted. On those processors an array of `f64`s that holds NaN
  or `-0.0` is sorted by `a.argsort()` and one more pass, about 1.6 times as long.
- **Cost of the rest:** an array that rises already is copied, a million in 2 ms. An array of another
  type, such as `f32`, takes about `n log n` comparisons, 0.13 s for a million; `a[a.argsort()]`
  gives the same array and converts it first, which is faster for a long one.

## Reversing

`Array.flip` copies, where NumPy's gives a view. For a view, which costs nothing, write the slice:
`a[::-1]`, `m[::-1, :]` for the rows and `m[:, ::-1]` for the columns. An array of any copy type can
be flipped, of rank 1, 2 or 3: `Array.flip(photo, axis=1)` mirrors an image of rows, columns and
colours. NumPy's tuple of axes is not built; the slice `photo[::-1, ::-1, :]` reverses two.

## Looking numbers up

`Array.searchsorted(a, v)` gives the position in `a` before which `v` keeps the order: the first
position whose element is not less than `v`. With `side="right"` it is the first whose element is
greater, so the difference of the two is how many elements equal `v`. A `v` past the end gives
`len(a)`.

```python
def main() -> None:
    edges = Array([0.0, 10.0, 20.0, 30.0])
    print(Array.searchsorted(edges, 10.0), Array.searchsorted(edges, 10.0, side="right"))
    print(Array.searchsorted(edges, Array([5.0, 25.0, 99.0])))
```

```text
1 2
[1 3 4]
```

- **`a` must be in rising order**, which is not checked, as NumPy does not check it. NaN comes after
  every number.
- **`v` has the element type of `a`.** Convert it when it does not: `counts.astype(f64)`.
- Any other `side` panics with NumPy's message.
- **Cost:** about log₂ `n` comparisons for each number.

## Distinct elements in order

`Array.unique(a)` is `numpy.unique`: each distinct element of a rank-1 array once, in rising order.
The method `a.unique()` is pandas's, and keeps the order in which they first appear
([Distinct elements](array-methods.md#distinct-elements)).

Three keywords add an array to the result, which is then a tuple with the distinct elements first and
the others in this order:

| Keyword | The array it adds |
| --- | --- |
| `return_index=True` | The position in `a` where each distinct element first appears |
| `return_inverse=True` | For each element of `a`, the position of its value among the distinct ones, so `values[inverse]` is `a` again |
| `return_counts=True` | How many times each appears |

- **They are written out as `True` or `False`**, since they decide the type of the result.
- **NaN counts as one element**, the last, as in NumPy.
- **A matrix is read as one row first**: `Array.unique(m.reshape(m.size))`. NumPy does that by
  itself. The distinct rows, NumPy's `axis=0`, are not built.
- **Cost:** that of `a.argsort()`, a pass, and up to three arrays of `n` whole numbers.
