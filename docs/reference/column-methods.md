# Windows, ranks and steps of a column

pandas's methods that walk down a column, under pandas's names: running windows, the change from
the row before, ranks, quantiles and filled gaps, for a whole column or inside each group of a
frame ([roadmap](../../ROADMAP.md) 3.13.46). A column is an [array](arrays.md) of rank 1, so the
same methods work on any `Array` of numbers.

```python
from math import nan


def main() -> None:
    prices = DataFrame(
        {
            "shop": Array(["north", "south", "north", "south", "north"]),
            "sold": Array([3, 1, 2, 5, 4]),
            "price": Array([1.0, nan, 3.0, 4.0, 2.5]),
        }
    )
    print(prices["price"].ffill())
    print(prices["sold"].rolling(3).mean())
    print(prices["sold"].rolling(3, min_periods=1).sum())
    print(prices["price"].rank(ascending=False))
    wider = prices.assign(
        before=prices.groupby("shop")["sold"].shift(1),
        total=prices.groupby("shop")["sold"].transform("sum"),
        place=prices.groupby("shop")["price"].rank(),
    )
    print(wider.assign(share=wider["sold"] / wider["total"] * 100.0))
```

This prints:

```text
[1.  1.  3.  4.  2.5]
[       nan        nan 2.         2.66666667 3.66666667]
[ 3.  4.  6.  8. 11.]
[ 4. nan  2.  1.  3.]
    shop  sold  price  before  total  place      share
0  north     3    1.0     NaN      9    1.0  33.333333
1  south     1    NaN     NaN      6    NaN  16.666667
2  north     2    3.0     3.0      9    3.0  22.222222
3  south     5    4.0     1.0      6    1.0  83.333333
4  north     4    2.5     2.0      9    2.0  44.444444
```

## Missing values

These methods follow pandas, for which NaN is a missing value and is passed over. The input may
also be a column that may hold [`None`](missing-values.md), read as if each `None` were NaN, for all
of them but `abs` and `tolist`. For numbers the result never holds `None`: it is an array of `f64`
with NaN where there is nothing, also for a column of whole numbers, as in pandas, since `shift`
leaves the first row with no value.

`a.mean()` and the other [reductions of an array](array-methods.md#means-and-variances) are NumPy's
and give NaN when one element is NaN. `a.median()` and `a.quantile(q)`, which NumPy's arrays do not
have, are pandas's.

Text has no NaN, so `shift` of a column of `str` gives an array that may hold `None`, and `ffill` and
`bfill` of one that may hold `None` give another, which still holds `None` where no value comes
before, or after. `names.shift(1).fillna("")` is a plain array of `str`.

## The methods

| Method | Gives |
| --- | --- |
| `a.shift(periods=1)` | Each value moved down by `periods` rows, or up when it is negative |
| `a.diff(periods=1)` | Each value less the one `periods` rows before it |
| `a.pct_change(periods=1)` | Each value over the one `periods` rows before it, less 1 |
| `a.rank(method="average", ascending=True, pct=False)` | The place of each value, from 1 for the smallest; `method` says what equal values get: the mean of their places, `"min"`, `"max"`, `"first"`, or `"dense"` with no number left out |
| `a.median()`, `a.quantile(q=0.5)` | One `f64`: the value below which the fraction `q` of the others lies, on the line between two of them |
| `a.cummax()`, `a.cummin()` | The largest or smallest value so far, as numbers of the column's own type |
| `a.ffill()`, `a.bfill()` | Each missing value replaced by the last one above it, or the next one below it |
| `a.interpolate()` | Each missing value on the straight line between its neighbours; those after the last value take it |
| `a.between(left, right, inclusive="both")` | A mask: whether each value lies in the range; `"neither"`, `"left"` and `"right"` leave out ends. Also for an array of `str`, so for ISO dates |
| `a.abs()` | Each value without its sign, as numbers of the column's own type |
| `a.tolist()` | A `list` of the values; also for arrays of `str` and `bool` |

The words and flags, such as `"dense"` and `ascending=False`, are written out in the call. The
numbers may be computed when the program runs.

`a.idxmax()`, `a.idxmin()` and `a.corr(b)` are with the other
[short forms](dataframe-operations.md#pandass-short-forms).

## Windows

`a.rolling(window)` stands before `mean`, `sum`, `min`, `max`, `median`, `std`, `var` or `count`,
and each row gets that of the `window` rows that end with it.

- `min_periods` is how many values a window needs, or else its result is NaN. Left out, it is the
  whole window, so the first `window - 1` rows are NaN.
- `center=True` puts the row in the middle of its window.
- `std` and `var` take `ddof`, which is 1 as in pandas.
- An infinity counts as missing, as in pandas.
- A window of time, `rolling("7D")`, needs dates and is not built.
- A window of 0 rows, or a `min_periods` above the window, panics with pandas's message.

A sum here is added from the window's own values, where pandas adds the value that enters to a
running total and takes away the one that leaves, with a correction for what rounding lost. Their
last digits can differ.

## Weights that fall

`a.ewm(span=10)` stands before `mean`, `sum`, `var` or `std`, and each row gets that of all the rows up
to it, the newest counting most: each weight is the same fraction of the one after it. An average
of this kind follows a series sooner than a window of the same length, and needs no window to fill.

```python
def main() -> None:
    price = Array([10.0, 11.0, 13.0, 12.0])
    print(price.ewm(span=3).mean())
    print(price.ewm(alpha=0.5, adjust=False).mean())
    print(price.ewm(span=3).std())
```

This prints:

```text
[10.         10.66666667 12.         12.        ]
[10.    10.5   11.75  11.875]
[       nan 0.70710678 1.58113883 1.03509834]
```

- One of four numbers says how fast the weights fall, each by `alpha` from one row to the one before:
  `span` (`alpha = 2 / (span + 1)`), `com` (`1 / (1 + com)`), `halflife`, the rows after which a
  weight is half, or `alpha` itself. A number out of its range panics with pandas's message.
- `adjust=False` takes `1 - alpha` times the last result and `alpha` times the new value, and not the
  weighted mean of all the rows. `sum` does not take it, as in pandas.
- A missing value, or an infinity, gives the result before it and still ages the weights, or not
  with `ignore_na=True`. `min_periods` is how many values a row needs.
- `var` and `std` are those of a sample, and of the values alone with `bias=True`.
- `times=`, weights by date, is not built, nor are weights inside groups.

## Each value by a dict

`a.map({"male": 0, "female": 1})` gives what a dict holds for each element, for codes and their
names or prices:

```python
def main() -> None:
    df = DataFrame({"symbol": Array(["AB", "CD", "EF", "AB"]), "lots": Array([3, 1, 2, 5])})
    price = {"AB": 10.5, "CD": 4.0}
    print(df["symbol"].map(price).fillna(0.0))
    print(df.assign(price=df["symbol"].map(price)))
```

This prints:

```text
[10.5  4.   0.  10.5]
  symbol  lots  price
0     AB     3   10.5
1     CD     1    4.0
2     EF     2   <NA>
3     AB     5   10.5
```

- **An element that is no key gives `None`**, so the result is always an array that
  [may hold `None`](missing-values.md), here `Array[f64 | None, 1]`. pandas gives NaN, which makes
  whole numbers floats; a [left join](dataframe-operations.md) gives `None` here for the same
  reason. `fillna` puts a value there and gives a plain array.
- The array holds `str`, whole numbers or `bool`s, and the dict's keys have the same type. The dict's
  values are numbers, `bool`s or `str`. A `None` in the array stays `None`.
- `map` does not take a function: `Array([f(x) for x in a])` calls one for each element.
- **Cost:** one look for each element, in an array when the keys are whole numbers that lie close
  together and in a dict otherwise, and one pass for the values. A million rows with 45 keys take 7 ms
  for whole numbers and 60 for text, on a machine where pandas 3.1.2 takes 14 and 330; keys far
  apart take 33 ms, where pandas takes 14.

## Intervals

`cut(values, bins, labels=False)` gives the number of the interval that each value lies in, counted
from 0, and `qcut(values, q, labels=False)` does so for parts that hold as many values each. Both are
built-in names, as `concat` is:

```python
def main() -> None:
    people = DataFrame({"age": Array([3, 18, 40, 70, 25]), "fare": Array([7.0, 8.5, 71.0, 30.0, 8.0])})
    groups = cut(people["age"], [0, 17, 64, 120], labels=False)
    print(groups)
    named = people.assign(
        who=groups.map({0: "child", 1: "adult", 2: "senior"}),
        quarter=qcut(people["fare"], 4, labels=False),
    )
    print(named)
    print(named.groupby("who")["fare"].mean())
```

This prints:

```text
[0 1 1 2 1]
   age  fare     who  quarter
0    3   7.0   child        0
1   18   8.5   adult        1
2   40  71.0   adult        3
3   70  30.0  senior        2
4   25   8.0   adult        0
      who       fare
0   adult  29.166667
1   child   7.000000
2  senior  30.000000
```

- **`labels=False` must be written.** pandas's default gives a column of ordered categories, named
  after the intervals, which Baryon has no type for. `map` with a dict names the numbers, as above.
- **Names sort by their letters**, `adult` before `child` above, where pandas keeps the order of the
  intervals. To keep it, group by the numbers and name the groups afterwards:
  `means = groups.groupby("who")["fare"].mean()` of a column `who` of numbers, then
  `means.assign(who=means["who"].map({0: "child", 1: "adult", 2: "senior"}))`.
- **`bins`** is a list or an array of edges, or a number of intervals of one width between the
  smallest and the largest value. An interval holds its upper edge, and with `right=False` its lower
  one. `include_lowest=True` puts the first edge in the first interval.
- **`q`** is a number of parts, 4 for quarters, or the shares themselves, `[0, 0.1, 0.9, 1]`.
- **A value outside every interval gives `None`**, and so does a missing one: the result is an
  `Array[i64 | None, 1]`, where pandas gives NaN and floats. `groupby` leaves such rows out.
- Edges that go down panic, as pandas raises. So do two edges that are the same, unless
  `duplicates="drop"`, which `qcut` often needs for a column with many equal values.
- **The values are compared as `f64`**, so whole numbers past `2**53` can land on the other side
  of an edge that lies next to them.
- **A program that defines its own `cut` or `qcut`**, as a function or a variable, uses its own.
- **Cost:** a search among the edges for each value, on every core, and for `qcut` a copy and a sort
  of the column. A million values and 11 edges take 12 ms, and `qcut` into quarters 46, where pandas
  3.1.2 takes 48 and 71. `retbins`, `precision` and `ordered` are not built.

## Inside each group

After `df.groupby(keys)["column"]`, these give a column as long as the frame and in its order, for
[`df.assign`](dataframes.md):

- `transform("sum")`: each row gets its group's reduction. The names are those of
  [`agg`](dataframe-operations.md#grouping).
- `cumprod()`: the product of the group's values so far, with a missing value left out, as an `i64`
  for whole numbers.
- `cumsum()`, `cummax()`, `cummin()`, `shift()`, `diff()`, `pct_change()`, `rank()`, `ffill()` and
  `bfill()`: the method above, which never looks past the end of the group.
- `df.groupby(keys).cumcount()`: how many rows of its group stand above each row. It takes no
  column.

A row whose key is missing is in no group and gets NaN. So after a key that may be missing, a float
or a `T | None`, whole numbers come as `f64`.

### A function of each group

`transform` also takes a function, a `lambda` or the name of a `def`, for whatever has no name:

```python
def main() -> None:
    sales = DataFrame({"shop": Array([1, 2, 1, 1, 2]), "sold": Array([3, 1, 2, 5, 4])})
    sold = sales.groupby("shop")["sold"].transform(lambda s: s - s.mean())
    print(sold)
    print(sales.groupby("shop")["sold"].transform(lambda s: s.rolling(2).mean()))
    print(sales[sales.groupby("shop")["sold"].transform(lambda s: s == s.max())])
```

This prints:

```text
[-0.33333333 -1.5        -1.33333333  1.66666667  1.5       ]
[nan nan 2.5 3.5 2.5]
   shop  sold
0     1     5
1     2     4
```

- **The function borrows an array**, the values of one group in the order of their rows, and is called
  once for each group, in the order of the keys. It gives an array as long, whose elements go back to
  those rows, or one value, which each row of the group gets: numbers or `bool`s. An array of another
  length panics.
- **Running windows inside groups** are written this way. `groupby(...)["a"].rolling(3)` itself is not
  built: pandas gives its rows in the order of the groups, told apart by an index.
- **`s` is an array**, so its `mean` and the other reductions are NumPy's, NaN when one value is NaN,
  where pandas leaves NaN out: write `s.dropna().mean()`. `s.std()` and `s.var()` name `ddof`, as those
  of a [column](dataframes.md) do.
- **A column that may hold `None`** reaches the function as floats with NaN. After a key that may be
  missing, the function gives floats, so that a row of no group can have NaN.
- The function handles its own errors: one that can raise is refused.
- **Cost:** one call and two small arrays for each group, and one copy of the column. A million rows
  in 1,000 groups take 50 ms and in 100,000 groups 130, where pandas 3.1.2 takes 340 ms and 28 s.

### The best rows of each group

The chosen column holds numbers. For the rows with the largest value of each group, sort and take
the first rows, or keep the rows by their rank:

```python
def main() -> None:
    sales = DataFrame({"shop": Array([1, 2, 1, 1, 2]), "sold": Array([3, 1, 2, 5, 4])})
    place = sales.groupby("shop")["sold"].rank(method="first", ascending=False)
    print(sales[place <= 2.0])
```

This prints the two best sales of each shop:

```text
   shop  sold
0     1     3
1     2     1
2     1     5
3     2     4
```

## Cost

For a column of `n` rows, `shift`, `diff`, `pct_change`, `ffill`, `between`, the running extremes
and `ewm` are one pass. A window's sum, extreme, spread or count takes two to four passes whatever
its length, and a window's median a search in the sorted window for each row. `rank` sorts the
column. Inside groups the rows are first put in the order of their groups, on every core, and the
result is put back. `transform` by one key, or by several that it numbers first, needs no such
order: it reduces the groups and then gives each row the value of its group, one pass each.

On a million rows and four cores, in release builds, against pandas 3.1.2: `rank` takes 25 ms and
pandas 131, a mean over windows of 7 rows 5.8 and 11.7, `ewm(span=20).mean()` 8 and 14,
`interpolate` 2.2 and 23.5, and `transform("mean")` 4.8 and 18. pandas is faster at `shift` (0.8 ms,
1.3 here), at `diff` (1.1 and 2.2), and at `ffill` and `cumsum` inside groups (9 and 14 ms, 21 and
22 here), where it needs no order of the rows.

## Differences from pandas

- `shift`, `diff`, `pct_change`, `ffill`, `bfill` and `interpolate` give `f64` for a column of
  `f32` too, where pandas keeps `float32`.
- `shift(0)` inside groups leaves the rows of a missing key NaN; pandas keeps their values.
- `cumsum()` inside groups after an infinity stays that infinity; pandas gives NaN.
- `median()` and `quantile(q)` that fall on or between infinities can be an infinity where pandas
  gives NaN.
- `rolling` with `win_type`, `on` or `closed`, `rank(na_option=...)`, and `interpolate` by a
  curve are not built.
