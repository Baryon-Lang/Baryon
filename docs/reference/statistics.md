# Statistics

The mean, variance and standard deviation are array methods, `a.mean()`, `a.var()` and `a.std()`,
described in [Means and variances](array-methods.md#means-and-variances). The `stats` module holds
the rest of NumPy's statistics functions, with NumPy's names and results ([decision
0042](../decisions/0042-statistics.md)):

| Function | Result | NumPy |
| --- | --- | --- |
| `median(a)` | The middle value of `a` sorted, or the mean of the two middle values | `numpy.median(a)` |
| `median(m, axis=k)` | The median of each column of a matrix for `k = 0`, of each row for `k = 1` | `numpy.median(m, axis=k)` |
| `median(stack, axis=k)` | The median of each line of an `Array[f64, 3]`: for `k = 0`, of each pixel over the images | `numpy.median(stack, axis=k)` |
| `quantile(a, q)` | The value below which a fraction `q` of `a` lies, `q` from 0 to 1 | `numpy.quantile(a, q)` |
| `percentile(a, q)` | The same with `q` in percent, from 0 to 100 | `numpy.percentile(a, q)` |
| `percentile(a, [16.0, 50.0, 84.0])` | Several percentiles in one array, from a list or an array of `q` | `numpy.percentile(a, [16, 50, 84])` |
| `percentile(m, q, axis=k)`, `quantile(m, q, axis=k)` | The same of each column of a matrix for `k = 0`, of each row for `k = 1`; a list of `q` gives a row for each | `numpy.percentile(m, q, axis=k)` |
| `quantile(a, [0.25, 0.5, 0.75])` | Several quantiles in one array | `numpy.quantile(a, [0.25, 0.5, 0.75])` |
| `nansum`, `nanmean`, `nanstd`, `nanmin`, `nanmax`, `nanmedian`, `nanpercentile` | The statistics of [what is not NaN](#leaving-out-nans) | The same names |
| `average(a, weights)` | The mean of `a` weighted by `weights` | `numpy.average(a, weights=weights)` |
| `histogram2d(x, y, bins=10)` | The number of points in each cell of a grid, and the grid's edges in x and in y | `numpy.histogram2d(x, y, bins)` |
| `histogram(a, bins=10, range=None, *, density=False, weights=None)` | The counts of `a` in equal bins or between given edges, and the bins' edges | `numpy.histogram` |
| `cov(x, y)` | The 2 by 2 covariance matrix of `x` and `y` | `numpy.cov(x, y)` |
| `corrcoef(x, y)` | The 2 by 2 matrix of correlation coefficients of `x` and `y` | `numpy.corrcoef(x, y)` |
| `cov(m, rowvar=True)`, `corrcoef(m, rowvar=True)` | The same of every pair of rows of a matrix, or of its columns with `rowvar=False` | `numpy.cov(m)`, `numpy.corrcoef(m)` |

For a list, [Python's `statistics` module](python-modules.md#statistics) has `mean`, `median`,
`stdev` and the rest under Python's names.

Each takes rank-1 `Array[f64, 1]`s, `median` and the `nan` functions a matrix or a stack of images
too, and `percentile`, `quantile`, `cov` and `corrcoef` a matrix; and each gives the bits NumPy
gives for the same arrays: it rounds in the same places, not just to the same precision, so a test
can compare a result with NumPy's using `==`. The one exception is the last bit of `cov` and
`corrcoef`, where NumPy's order depends on the machine; see [`cov` and
`corrcoef`](#cov-and-corrcoef).

The module also has the [probability distributions](probability-distributions.md) of `scipy.stats`,
such as `norm` and `t`, and its [tests](statistical-tests.md), such as `ttest_ind` and `linregress`,
[measures of samples with outliers](sample-measures.md), such as `theilslopes`, and
`bootstrap` and `gaussian_kde` under [resampling and densities](statistical-resampling.md).

```python
from stats import median, percentile


def summary(times: Array[f64, 1]):
    """The middle and the slow tail of a set of run times, in seconds."""
    print(f"median {median(times):.3f} s, 95th percentile {percentile(times, 95.0):.3f} s")
```

## `median`

`median(a)` sorts nothing. Below 2,500 elements it copies `a` once and moves the middle element
into place, an expected 1.5n comparisons and one pass for the smallest element after it when it
needs two, so it costs about as much as three passes over the array. A longer array is not copied:
a sample gives two bounds with the middle between them, and two passes, on every core, count what
lies below and take out the few elements between. A million elements take 1.5 ms on one core and
0.9 ms on four. `a` itself is unchanged. For an even length
the result is `(x + y) / 2` of the two middle values, NumPy's formula, so the median of
`[1.0, 2.0, 3.0, 4.0]` is `2.5`. A middle of `-0.0` gives `0.0`, as in NumPy, which takes the mean
of the middle values, and a mean starts from `0.0`.

A NaN anywhere in `a` makes the median NaN, as in NumPy, since a NaN has no place in the sorted
order. An empty array's median is NaN too; NumPy also warns.

`median(m)` of an `Array[f64, 2]` is the median of all its elements, such as the pixels of an
image, and `median(m, axis=0)` and `median(m, axis=1)` give one for each column and each row
(roadmap 1.14.32). An axis may count from the end, and one a matrix does not have panics, where
NumPy raises `AxisError`. With an axis, one row or column is copied at a time.

```python
from stats import median


def main() -> None:
    image = Array([[3.0, 1.0, 2.0], [0.0, 5.0, 4.0]])
    print(median(image))          # 2.5
    print(median(image, axis=0))  # [1.5 3.  3. ]
    print(median(image, axis=1))  # [2. 4.]
```

`median(stack, axis=0)` of an `Array[f64, 3]`, one image after another, is the median of each pixel
over the images, which takes a cosmic ray or a satellite out of a set of exposures. It copies the
values of one row of pixels at a time and runs on every core: twenty images of a million pixels
take 0.05 s on four cores and 0.19 s on one, where NumPy takes 0.33 s.

```python
import fits
from stats import median


def main() -> Raises[None, OSError | ValueError]:
    frames = Array.zeros((5, 512, 512))
    for i in range(5):
        frames[i, :, :] = fits.getdata(f"bias_{i}.fits")
    bias = median(frames, axis=0)
    fits.writeto("bias.fits", bias, overwrite=True)
```

## `quantile` and `percentile`

`quantile(a, q)` uses NumPy's default method, "linear": it takes the element at the fractional
position `p = (n - 1) * q` of `a` sorted, and interpolates between the elements at `floor(p)` and
`floor(p) + 1`. With `t` the fraction of `p` past `floor(p)`, and `x` and `y` those two elements,
the result is `x + (y - x) * t` when `t < 0.5` and `y - (y - x) * (1 - t)` otherwise, the two
formulas NumPy uses so that the result never strays outside `[x, y]`. `quantile(a, 0.0)` is the
smallest element and `quantile(a, 1.0)` the largest. Where the data hold both `0.0` and
`-0.0`, a zero result can have the other sign from NumPy's, as for
[`min` and `max`](array-methods.md).

`percentile(a, q)` is `quantile(a, q / 100.0)`, with `q / 100.0` rounded first as NumPy rounds
it, so `percentile(a, 95.0)` has NumPy's bits.

A NaN anywhere in `a` makes the result NaN. A `q` outside its range, or an empty `a`, panics,
where NumPy raises an exception: both are mistakes in the program rather than in its data, as
`a.min()` of an empty array is.

```text
panic: assertion failed: percentile needs q from 0 to 100
```

Several percentiles at once, `percentile(a, [16.0, 50.0, 84.0])`, copy `a` once for all and give an
array with one element for each. `percentile(image, 99.5)` and `percentile(image, [1.0, 99.0])` take
the pixels of a matrix together. `quantile` takes a list too.

`percentile(m, q, axis=0)` and `quantile(m, q, axis=0)` work on each column of a matrix, and
`axis=1` on each row; a negative axis counts from the end. One `q` gives an array, and a list of
them a matrix with a row for each, as NumPy does, so it can be taken apart into names. A column or
a row that holds a NaN gives NaN, and the others are not affected. Large matrices run on every
core.

```python
from stats import percentile


def main():
    curves = Array([[1.0, 4.0], [2.0, 5.0], [3.0, 9.0], [4.0, 6.0], [5.0, 7.0]])  # one to a row
    low, high = percentile(curves, [25.0, 75.0], axis=0)
    print(low)  # [2. 5.]
    print(high)  # [4. 7.]
```

## Leaving out NaNs

A NaN marks a value that is missing: a pixel [sigma clipping](astrobaryon-stats.md) took out, a gap
in a light curve, a bad row. The functions above give NaN when one is there. These leave the NaNs out,
with NumPy's names and bits:

| Function | Result |
| --- | --- |
| `nansum(a)` | The sum, each NaN taken as 0 |
| `nanmean(a)` | The mean of the elements that are not NaN |
| `nanstd(a, ddof=0)` | Their standard deviation, dividing by their count less `ddof` |
| `nanmin(a)`, `nanmax(a)` | The smallest and the largest of them |
| `nanmedian(a)` | Their median |
| `nanpercentile(a, q)` | Their percentile `q`, of an array or a matrix |

All but `nanpercentile` take an array of one, two or three dimensions, and of two or three also
`axis=`, one axis, counted from the end when it is negative.

```python
from math import nan
from stats import nanmean, nanmedian


def main():
    frames = Array([[10.0, 11.0, nan], [12.0, nan, nan]])
    print(nanmean(frames))            # 11.0
    print(nanmean(frames, axis=0))    # [11. 11. nan]
    print(nanmedian(frames, axis=1))  # [10.5 12. ]
```

Where nothing is left the result is NaN, and 0 for `nansum`; NumPy also writes a warning. The sums
add the elements in NumPy's order, with 0 in the place of each NaN. `nanmin` and `nanmax` of an
empty array panic, where NumPy raises `ValueError`.

Along an axis, `nansum`, `nanmean`, `nanstd`, `nanmin` and `nanmax` of 200,000 elements or more use
every core, and take no more room than a few rows for each core. The mean of 15 images of 1024 by
1024 pixels, some of them NaN, takes 7 ms on four cores and 23 ms on one, where NumPy takes 77.
`nanmin` and `nanmax` read four numbers of a line at a time: a million of them take 0.8 ms on one
core. A table of fewer than 16 columns is read down its columns.

## `average`

`average(a, weights)` is `(a * weights).sum() / weights.sum()`, each sum added in NumPy's pairwise
order, so it has the bits of `numpy.average(a, weights=weights)`. Neither sum stores
`a * weights`. The arrays must have the same length, and the weights must not sum to zero; either
mistake panics. For the plain mean, use `a.mean()`.

```python
from stats import average


def center_of_mass(x: Array[f64, 1], m: Array[f64, 1]) -> f64:
    """The center of mass of point masses `m` at positions `x`."""
    return average(x, m)
```

## `histogram`

`histogram(a, bins=10)` returns a tuple `(counts, edges)`: `counts` is an `Array[int, 1]` of `bins`
counts, and `edges` an `Array[f64, 1]` of the `bins + 1` bin edges, evenly spaced from the
smallest element of `a` to the largest. Bin `k` counts the elements from `edges[k]` up to but not
including `edges[k + 1]`; the last bin also counts the largest element, so every element is
counted once.

The edges are NumPy's `linspace`: `edges[k]` is `k * step + first`, rounded twice, and the last
edge is exactly the largest element. An element's bin is computed by NumPy's arithmetic and then
checked against the edges, as NumPy checks it, so the counts and the edges equal NumPy's
exactly. When every element is equal, the range is widened by 0.5 on each side; an empty `a`
gets the range 0 to 1 and zero counts. A NaN or infinite element, or `bins` less than 1, panics,
where NumPy raises `ValueError`. So do bins narrower than the spacing of `f64` at the data, such
as 10 bins over `1e16` to `1e16 + 4`, where two edges would be equal: the panic says "Too many bins
for data range", NumPy's words. It makes three passes over `a`, on every core for 65,536 elements or
more: ten million take 0.07 s on one core and 0.02 on four, where NumPy takes 0.10. The sums of
weights are added in NumPy's order on any number of cores, so their digits are always the same.

```python
from stats import histogram


def show_distribution(energies: Array[f64, 1]):
    """One line per bin: its range and how many energies fall in it."""
    counts, edges = histogram(energies, 10)
    for k in range(10):
        print(f"{edges[k]:8.3f} to {edges[k + 1]:8.3f}: {counts[k]}")
```

The other arguments are NumPy's:

- `range=(first, last)` spreads the bins over that range. Elements outside it, NaN among them, are
  not counted.
- `bins=` takes the edges as an array, `Array([0.0, 1.0, 10.0])`, evenly spaced or not. The counts
  of elements outside them are left out, and `edges` is a copy. Edges that fall, or fewer than
  two, panic.
- `density=True`, written as a literal, divides each count by the number counted and its bin's
  width, so the bars' areas add to 1. The counts are then an `Array[f64, 1]`.
- `weights=` adds each element's weight in place of 1, and gives an `Array[f64, 1]` too. With
  equal bins the sums have NumPy's bits; with edges NumPy takes them from a running sum of all the
  weights, so its last digits can differ.

```python
from stats import histogram


def main() -> None:
    lifetimes = Array([0.3, 0.4, 1.2, 2.5, 7.0])
    density, edges = histogram(lifetimes, bins=4, range=(0.0, 4.0), density=True)
    print(density)  # [0.5  0.25 0.25 0.  ]
    counts, _ = histogram(lifetimes, bins=Array([0.0, 1.0, 10.0]))
    print(counts)  # [2 3]
```

Bins named by a rule, `bins="auto"`, are in
[`astrobaryon.stats`](astrobaryon-blocks.md) for the blocks, Knuth, Scott and Freedman rules; count
the bins yourself for the others.

## `histogram2d`

`histogram2d(x, y, bins=10)` counts the points `(x[i], y[i])` on a grid of `bins` by `bins` equal
cells, or of `bins[0]` in x by `bins[1]` in y when `bins` is a tuple. It returns `(H, xedges,
yedges)`: `H[i, j]` is the number of points in bin `i` of x and bin `j` of y, an `f64` as NumPy
gives it, and the edges are those `histogram` gives for `x` and for `y`. A point on an edge
belongs to the cell above it, except on the last edge. The counts and edges equal NumPy's
exactly. It panics when `x` and `y` differ in length, and as `histogram` does. It makes three
passes over the points. `byplot`'s [`hist2d`](plotting.md#points-counted-on-a-grid) draws the
counts.

```python
from stats import histogram2d


def main() -> None:
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y = Array([1.0, 3.0, 2.0, 5.0, 4.0])
    H, xedges, yedges = histogram2d(x, y, (2, 4))
    print(H)       # [[1. 0. 1. 0.]
                   #  [0. 1. 0. 2.]]
    print(xedges)  # [0. 2. 4.]
    print(yedges)  # [1. 2. 3. 4. 5.]
```

## `cov` and `corrcoef`

`cov(x, y)` is the 2 by 2 matrix with the sample variances of `x` and `y` on its diagonal and their
sample covariance off it, dividing by `n - 1`, as `numpy.cov(x, y)`. Each entry is the dot product
of the two arrays' deviations from their means, added in the pairwise order of
[`a.dot(b)`](array-methods.md#methods), times `1 / (n - 1)`, which is how NumPy scales. `corrcoef(x,
y)` divides each entry by the standard deviation of its row and then of its column, and limits the
result to -1 to 1, as `numpy.corrcoef(x, y)` does.

NumPy computes the dot products with BLAS, whose order of additions depends on the machine and
the library, so its last bit can differ from one computer to the next. Here the order is fixed,
so a result has the same bits everywhere and agrees with NumPy's to about 15 significant digits.
Arrays of different lengths panic; fewer than two elements give NaN or infinity, as NumPy's
do, and a constant array has no correlation, so `corrcoef` gives NaN.

```python
from stats import corrcoef


def correlation(x: Array[f64, 1], y: Array[f64, 1]) -> f64:
    """Pearson's correlation coefficient of two series of the same length."""
    return corrcoef(x, y)[0, 1]
```

Of one matrix, `cov(m)` and `corrcoef(m)` compare every pair of its rows, each a variable with an
observation in each column, and give a matrix with a row and a column for each variable. A table
usually has its variables in columns: `rowvar=False` says so. The row and the column of a variable
that is constant are NaN in `corrcoef`.

```python
from stats import corrcoef


def main():
    table = Array([[1.0, 2.0, 9.0], [2.0, 4.0, 7.0], [3.0, 6.0, 8.0]])  # a variable to a column
    print(corrcoef(table, rowvar=False)[0, :])  # [ 1.   1.  -0.5]
```

## Coming

The other quantile methods of NumPy, a tuple of axes, and arrays of other element types are not
built. `histogram2d`'s bins from edges, bins chosen by a rule such as `"auto"`, `range=`,
`weights=` and `density=`, and the `ddof=`, `bias=` and weights of `cov` are not built either.
