# Sorting, grouping and joining DataFrames

This page continues [DataFrames](dataframes.md), which describes the type, its columns and
its rows. The operations here read every row of a frame and build a new frame:
`sort_values` puts the rows in order, `groupby(...)` with `agg(...)` or a reduction such as
`sum()` reduces the rows that share a key to one row, `merge` pairs the rows of two frames,
`drop_duplicates` leaves out the rows that repeat, `value_counts` counts them, `describe`
sums up each column of numbers, `df.mean()` and the like reduce every column to one value,
`concat` stacks frames, and `melt` turns columns into rows. Each keeps
pandas's name and arguments ([decision 0045](../decisions/0045-dataframe.md)), and the
compiler works out the columns of each result.

The examples use a frame `trades` with the columns `symbol`, `price` and `volume`.

## Sorting

`df.sort_values(by)` gives a new frame with the same columns and the rows in the order of
one column, or of several:

| Expression | The order of the rows |
| --- | --- |
| `df.sort_values("price")` | Rising `price` |
| `df.sort_values("price", ascending=False)` | Falling `price` |
| `df.sort_values(["symbol", "price"])` | Rising `symbol`; rows with one `symbol` by rising `price` |
| `df.sort_values(["symbol", "price"], ascending=[True, False])` | The same, with `price` falling |

The columns can also be given by name, `df.sort_values(by="price")`. With
`trades` holding the prices 189.5, 410.0, 171.0 and 189.5:

```python
print(trades.sort_values("price"))
print(trades.sort_values(["price", "volume"], ascending=[False, True]))
```

```text
   price  volume
0  171.0      50
1  189.5     100
2  189.5     300
3  410.0     250
   price  volume
0  410.0     250
1  189.5     100
2  189.5     300
3  171.0      50
```

- **The sort is stable.** Rows equal in every column sorted by keep the order they had,
  whichever way the sort runs. pandas promises this only when asked, with `kind="stable"`;
  here it is always so ([decision 0045](../decisions/0045-dataframe.md)). `kind=` may be written
  with any of pandas's four names, and changes nothing.
- **NaN goes last**, rising or falling, as in pandas. In a `bool` column `False` comes
  before `True`.
- **`None` goes after everything**, rising or falling, in a
  [column that may hold `None`](missing-values.md#in-a-dataframe).
- **`na_position="first"` puts missing values first** instead, in every column sorted by
  and in both directions, as in pandas: `df.sort_values("price", na_position="first")`. The
  rows that hold `None` come before those that hold NaN, which pandas does not tell
  apart. It is `"first"` or `"last"`, written out.
- **A column of `str` is sorted by code point**, the order of Python's `<` on `str`, as in
  pandas: `"Zed"` comes before `"apple"`, and the empty text comes first. The text is
  turned into whole numbers in that order first: a few passes over the column, most of them on
  every core, find the distinct texts with a hash table, and only those are sorted. It makes two
  arrays of `n` integers and the table. What a group of texts begins with together, as file paths
  and addresses do, is read once, eight bytes at a time: a table of 100,000 paths sorts in 18 ms
  on one core.
- **The result is a new frame**, and the frame sorted stays as it was. To keep only the
  sorted rows, assign the result back: `trades = trades.sort_values("price")`.
- **Rows are numbered again from 0**, since a frame has no row index. pandas would print each
  row with the number it had before the sort, unless asked with `ignore_index=True`, which may be
  written here and changes nothing.
- **`ascending` is a `bool`**, which need not be known when compiling, or a list written
  out with one `bool` for each column. The columns are string literals, checked when
  compiling.
- **Cost:** for `n` rows, one sort for each column sorted by, four arrays of `n` numbers while
  sorting, and one copy of every column. A sort takes about `n` steps for a column of `f64`
  whose values are spread evenly between the smallest and the largest, and for a column of
  `i64`, `str` or `bool` whose values lie in a range not much wider than `n`. Any other
  column takes about `n log n` comparisons. Copying the columns takes half of a long sort or
  more. From 100,000 rows every core copies a part, and above 100,000 every core also sorts a
  part of a column of floats.
- **A complex column has no order**, so sorting by one is a compile error. pandas's other
  arguments, such as `key=` and `inplace=`, are not built.

## Grouping

`df.groupby(keys).agg(...)` gives a new frame with one row for each group: the rows of `df`
that have one value of the key column, or one combination of values of several. Each argument
of `agg` names a new column and says, as a pair, which column to read and how to make one
value of a group's values:

```python
by_symbol = trades.groupby("symbol").agg(
    total=("volume", "sum"),
    mean_price=("price", "mean"),
    trades=("price", "count"),
)
print(by_symbol)
print(by_symbol.sort_values("total", ascending=False).head(1))
```

With five trades of the symbols 7, 3, 7, 3 and 9, this prints:

```text
   symbol  total  mean_price  trades
0       3    300      407.75       2
1       7    400      190.25       2
2       9     75      171.00       1
   symbol  total  mean_price  trades
0       7    400      190.25       2
```

| Reduction | The value for a group | Its type |
| --- | --- | --- |
| `"sum"` | The sum of the values | `i64` for integers and `bool`, `u64` for unsigned integers; the column's type for floats |
| `"prod"` | The product of the values | The same as `"sum"` |
| `"min"`, `"max"` | The least and the greatest value | The column's type |
| `"first"`, `"last"` | The first and the last value, in the frame's order | The column's type |
| `"count"` | How many values there are | `i64` |
| `"size"` | How many rows the group has, a row whose value is NaN or `None` too | `i64` |
| `"nunique"` | How many different values there are | `i64` |
| `"mean"` | The mean | `f64` |
| `"median"` | The middle value, or the mean of the two middle values | `f64`; `f32` for an `f32` column |
| `"var"`, `"std"` | The sample variance and standard deviation, dividing by one less than the count | The same as `"median"` |

In place of a reduction's name, the pair may hold a function defined with `def`, which takes the values
of one group as an array and gives one number or one `bool`:

```python
def spread(values: Array[f64, 1]) -> f64:
    return values.max() - values.min()


def main() -> None:
    prices = DataFrame({"symbol": Array([7, 3, 7]), "price": Array([190.0, 410.0, 191.0])})
    print(prices.groupby("symbol").agg(mean=("price", "mean"), spread=("price", spread)))
```

This prints:

```text
   symbol   mean  spread
0       3  410.0     0.0
1       7  190.5     1.0
```

A `lambda` cannot stand in the pair, since one is written only as the argument of a call. For one
column, [`agg` takes a `lambda`](#reductions-of-one-column), with the same rules and cost.

- **The result's columns** are the key columns, in the order given to `groupby`, then the
  new columns, in the order given to `agg`. The keys are ordinary columns, since a frame has
  no row index; pandas makes them the index, and shows this frame after `reset_index()`.
- **The groups come out sorted by their keys**, rising, and rows keep their order inside a
  group, which is what `first` and `last` see. `df.groupby("symbol", sort=False)` gives the
  groups in the order their keys first appear in the frame instead, as in pandas; it finds
  the groups as without `sort=False`, and then puts the result's rows in that order, which
  costs one more sort of a number for each group and a copy of the reduced columns. A key
  of `str` is in the order of Python's `<`, by code point, and texts are one group only
  when exactly equal.
- **`0.0` and `-0.0` are one group**, as in pandas, since the two are equal. The group's
  key is the zero met first in the frame. pandas usually shows the same one, but the sign
  it shows is not promised, so a key may print as `0.0` in one and `-0.0` in the other
  (roadmap 1.9.189). The same holds for the rows of `value_counts`.
- **A column of `str` has seven of the reductions**: `count`, `size` and `nunique`, each
  an `i64`, and `first`, `last`, `min` and `max`, which give a `str`, the smallest and
  largest by `<`. The
  others are compile errors. pandas's `sum` of text, which joins the texts of a group, is
  not built. `min` and `max` put the column's texts in order first, at the cost given under
  [Sorting](#sorting).
- **NaN is left out, as in pandas.** A row whose key is NaN belongs to no group. A NaN
  value is skipped by every reduction but `size`, so `count` counts the values that are
  numbers and `nunique` the different numbers. A
  group with no numbers has the sum 0, the product 1, the count 0, and NaN for the rest; `var` and `std`
  of one value are NaN.
- **`None` is left out too**, in a [column that may hold `None`](missing-values.md#in-a-dataframe):
  a row whose key is `None` belongs to no group, and `agg` reduces the values that are there.
- **`as_index=False` is accepted and changes nothing**, since the keys are always columns
  here. `as_index=True` is a compile error: a frame has no index. Both flags are `True` or
  `False` written out. `dropna=False`, a group for the rows whose key is missing, is not
  built yet.
- **`groupby` and its reduction are written together.** The groups are not a value: `g =
  df.groupby("symbol")` is a compile error. A `for` loop can walk the groups:
  [looping over groups](dataframes.md#looping-over-groups). Group by several columns with
  a list, `df.groupby(["symbol", "day"])`.
- **Every name is a string literal**, checked when compiling: the keys, the columns read
  and the reductions. A key column cannot be read by `agg`, since the result holds it
  already, and a complex column can be neither a key nor a value.
- **The result is a new frame**, with no struct for its rows until it meets one, as for
  [`assign`](dataframes.md#choosing-and-changing-columns).
- **Cost:** for `n` rows, a few passes over each key column, which make the keys one column of whole
  numbers, then one pass over a column for each argument of `agg`, on every core. Only the different
  keys are sorted, not the rows, whatever the keys are and however many columns they take. Three
  things cost a sort of the `n` rows more: the `min`, `max`, `first` or `last` of a column of text,
  the `nunique` of a column of whole numbers, `bool`s or text that may hold `None`, and one key of
  whole numbers that lie far apart, such as long identifiers, when more than one row in 64 brings a
  new one and the rows are not in the order of the key. A column that is not `f64` or `i64` is
  converted to one of them first, which copies it, and one that may hold `None` is copied once more.
  A `prod` sorts the rows by the
  numbers of their keys. A `median`, a `quantile` or a `nunique` also copies its column, to put the values of each group side by side.
  The digits do not depend on how many cores there are.
- **The types are pandas'**, with one exception. The `median` of an `f32` column is always an `f32`
  here; pandas gives a `float64` when the mean of two middle values needs more digits.
- **The sum of an unsigned column is a `u64`**, as in pandas, right up to 2⁶⁴, about 1.8 × 10¹⁹.
  Past that a release build wraps round with no error, as pandas does, and a debug build stops the
  program. For numbers so large sum a column of floats, `column.astype(f64)`.
- **Sums of floats are correctly rounded**: they use `math.fsum`, which loses nothing to
  the order of the values. pandas's sums are compensated but not exact, so a last digit can
  differ; so can that of `var` and `std` of an `f32` column, which are worked out in `f64`
  here and then rounded.

### Reductions as methods

Each reduction of the table is a method of the grouping too, as in pandas. It reduces every
column that is not a key, or the columns chosen first with `["price"]`, with
`[["price", "volume"]]` or with `.volume`, and each new column keeps the name of the column
it reduces. `size()` gives the key columns and a column `size`. Each line is another way to
write an `agg`, with the same types, order and cost
([decision 0045](../decisions/0045-dataframe.md), amended 2026-11-19).

```python
print(trades.groupby("symbol").sum(numeric_only=True))
print(trades.groupby("symbol")["price"].mean())
print(trades.groupby(["venue", "symbol"])[["price", "volume"]].max())
print(trades.groupby("venue").volume.median())
print(trades.groupby("symbol").size())
```

With five trades of the symbols 7, 3, 7, 3 and 9, at the venues east, west, west, west and
east, this prints:

```text
   symbol  price  volume
0       3  815.5     300
1       7  380.5     400
2       9  171.0      75
   symbol   price
0       3  407.75
1       7  190.25
2       9  171.00
  venue  symbol  price  volume
0  east       7  189.5     100
1  east       9  171.0      75
2  west       3  410.0     250
3  west       7  191.0     300
  venue  volume
0  east    87.5
1  west   250.0
   symbol  size
0       3     2
1       7     2
2       9     1
```

`agg` takes two more forms. A dict reduces each column it names its own way and keeps the
columns' names, and one name is that method:

```python
trades.groupby("symbol").agg({"price": "mean", "volume": "sum"})
trades.groupby("symbol").agg("max")  # trades.groupby("symbol").max()
```

`agg(["sum", "mean"])` of a whole frame is a compile error: in pandas its result has two levels of
column names, which a frame here does not have. Name each new column, as the first form of `agg`
does, or choose one column, as below.

### Reductions of one column

`agg` of one chosen column takes a reduction's name, a list of them, whose columns have the
reductions' names, or a function for whatever has no name:

```python
def main() -> None:
    sales = DataFrame({"shop": Array([1, 2, 1, 1, 2]), "sold": Array([3, 1, 2, 5, 4])})
    print(sales.groupby("shop")["sold"].agg(["mean", "std", "max"]))
    print(sales.groupby("shop")["sold"].agg(lambda s: s.max() - s.min()))
```

This prints:

```text
   shop      mean       std  max
0     1  3.333333  1.527525    5
1     2  2.500000  2.121320    4
   shop  sold
0     1     3
1     2     3
```

- **The function borrows an array**, the values of one group in the order of their rows, and is called
  once for each group, in the order of the keys. It gives one number or one `bool`, and its column
  keeps the name of the one it read. `apply` with such a function is the same.
- **`s` is an array**, so its `mean` is NaN when one value is NaN, where pandas leaves NaN out: write
  `s.dropna().mean()`. `s.std()` and `s.var()` name `ddof`. A column that may hold `None` reaches the
  function as floats with NaN.
- A function that gives a value for each row belongs to [`transform`](column-methods.md#a-function-of-each-group).
  One that can raise is refused, and so is a list that holds a function.
- **Cost:** a name costs what its method does. A function costs a sort of the rows, and a call and a
  small array for each group: a million rows in
  1,000 groups take 29 ms and in 100,000 groups 80, where pandas 3.1.2 takes 120 ms and 5.5 s.

### What the result holds

- **A value for every row**, not one for each group, comes from `transform`, `shift`, `rank` and
  the other [methods inside each group](column-methods.md#inside-each-group).
- **The result is always a frame**, with the keys as columns. pandas gives this with
  `as_index=False`; without it pandas makes the keys the index, and
  `df.groupby("symbol")["price"].mean()` a Series.
- **A column of `str` has no sum, mean, spread or median**, so `trades.groupby("symbol").sum()`
  is a compile error here that names `venue`. Write `numeric_only=True`, with `True` written
  out, to leave the columns of `str` out, as in pandas, or choose the columns. `min`, `max`,
  `first`, `last`, `count` and `nunique` reduce text as they do in `agg`. pandas joins the
  texts for `sum`, and raises for `mean` when the line runs.
- **`quantile(q=0.5)`** is a method alone, since it takes a number. In
  `trades.groupby("symbol")["price"].quantile(0.9)` each symbol has the price below which nine
  tenths of its prices lie, on the line between two of them. It is an `f64` for every column of numbers, and one of `bool` is a compile
  error, as pandas raises. `q` is one number from 0 to 1; another stops the program with pandas's
  message. Several at once, and `interpolation=`, are not built.
- **`numeric_only=`** is taken by `sum`, `prod`, `mean`, `min`, `max`, `first`, `last`, `std`,
  `var`, `median` and `quantile`, the methods that take it in pandas. `count`, `nunique` and `size` take no
  arguments, and no method takes any other.
- **A key cannot be chosen yet.** `trades.groupby("symbol")["symbol"].max()` is a compile
  error for now, where pandas reduces the key as any column: the result already holds the
  key, and a frame has one column of each name. For the same reason `size()` of a frame
  with a key named `size` is a compile error.

### The first rows of each group

`head(n)` of a grouping keeps the first `n` rows of each group, and `tail(n)` the last ones: whole
rows, in the order the frame has them, not one row for each group. Sort first to choose which:

```python
largest = trades.sort_values("price", ascending=False).groupby("symbol").head(2)
```

`largest` has the two highest-priced rows of each symbol. `n` is 5 when left out, and a negative
`n` leaves out that many rows of each group: `head(-1)` is every row but the group's last. A row
whose key is missing is in no group. Cost: a sort of the rows by the
numbers that stand for their keys, then one pass over them.

## Reducing every column

A reduction called on the frame itself reduces each column over all the rows: `df.sum()`,
`df.mean()`, `df.min()`, `df.max()`, `df.count()`, `df.var()`, `df.std()`, `df.median()` and
`df.nunique()`. The result is a frame of one row whose columns keep their names:

```python
df = DataFrame({"a": Array([1.5, 2.5, 4.0]), "b": Array([1, 2, 6])})
print(df.mean())
print(df.max())
print(df.mean()["b"][0], df["b"].mean())
```

```text
          a    b
0  2.666667  3.0
     a  b
0  4.0  6
3.0 3.0
```

- **The numbers are pandas's, the shape is not.** pandas gives a `Series`, one value under
  another, with the names of the columns as its index. A frame here has no index, and a frame of
  one row lets each column keep its own type, with the types of a grouping, except that the
  mean of an `f32` column is an `f32`, as in pandas. So `df.mean()["b"]` is a column of one value, an
  `Array[f64, 1]`, where pandas gives the number. For the number, reduce the column:
  `df["b"].mean()`.
- **The rules are those of a [grouping](#reductions-as-methods)** with every row in one group.
  NaN and `None` are left out, and a column's unit is kept. A column of `str` has `min`, `max`,
  `count` and `nunique`; `df.mean()` of a frame with one is a compile error, as pandas raises
  `TypeError`, and `df.mean(numeric_only=True)` leaves it out. pandas joins the texts for `sum`,
  which is an error here too.
- **A frame with no rows** has sums and counts of 0 and a mean, spread and median of NaN, as in
  pandas. Its `min` and `max` have no value to give and panic, where pandas gives NaN.
- **To reduce each row**, pandas's `df.mean(axis=1)`, make a matrix of the columns:
  `Array.stack([df["a"], df["b"]], axis=1).mean(axis=1)`.
- **Cost:** a pass over each column, two for `var` and `std`, a copy of it for `median` and for a
  sum of floats that hold a NaN, and a sort of it for `nunique`; `count` of whole numbers reads
  nothing. On one core, 8 million rows of `i32` add up in 2 ms, where pandas takes 4.5, and
  their `std` takes 9, where pandas takes 40. A sum, mean, spread or median of a column that may
  hold `None` copies the values that are there, and from 262,144 rows on every core adds a part:
  the sum of 8 million `f64 | None` takes 30 ms on four cores and 57 on one, where pandas takes 28.

## Joining

`left.merge(right, on=keys)` joins two frames: the result has one row for each pair of a row
of `left` and a row of `right` whose key columns hold the same values. This is the inner
join, so a row with no partner in the other frame is left out.

```python
class Listing(Struct):
    symbol: i64
    lot: i64

listings: DataFrame[Listing] = DataFrame({
    "symbol": Array([3, 7, 8]),
    "lot": Array([10, 100, 1]),
})
print(trades.merge(listings, on="symbol"))
```

With four trades of the symbols 7, 3, 7 and 5, this prints:

```text
   symbol  price  volume  lot
0       7  189.5     100  100
1       3  410.0     250   10
2       7  191.0     300  100
```

- **`on=` names keys that have one name in both frames.** Join on several columns with a
  list, `on=["symbol", "day"]`. A key has one type in both frames; two types are a compile
  error.
- **`left_on=` and `right_on=` name a key that has two names**, the column in `left` and
  the column in `right`: `trades.merge(listings, left_on="symbol", right_on="ticker")`, or
  two lists of one length for several keys. They are given together and in place of
  `on=`. Both columns are kept, as in pandas, each among its own frame's columns, so the
  result here has `symbol` and `ticker`. A key written with the same name on both sides is
  one column, as with `on=`.
- **The result's columns** are those of `left`, in order, then those of `right`, without
  the keys that have one name. A column name the two frames share otherwise appears twice,
  as `price_x` from the left and `price_y` from the right, as in pandas.
- **`suffixes=("_bought", "_listed")` replaces `_x` and `_y`.** It is a tuple or a list of
  two string literals; `""` or `None` leaves that frame's name as it is. Two columns left
  with one name are a compile error, where pandas raises when the line runs.
- **The keys and the suffixes are literals**, since the result's type lists its columns.
- **The rows follow `left`**: its rows in order, and for one row of `left` its partners in
  the order of `right`. pandas documents the same order but does not always give it when
  rows have several partners; sort both results to compare them.
- **NaN joins NaN**, as in pandas, though the two are not equal.
- **`None` joins `None`** in a key that
  [may hold `None`](missing-values.md#in-a-dataframe), and no number.
- **A key of `str` joins texts that are exactly equal**: `"IBM"` and `"ibm"` are no
  partners. It costs one copy of the key's text from both frames, whose distinct texts are found
  with a hash table.
- **Both frames are read, not taken**, and the result is a new frame, with no struct for
  its rows until it meets one.
- **This is the inner join**, which `how="inner"` also names: a row with no partner is
  left out. [The other joins](#left-right-and-outer-joins) keep such rows.
- **pandas's other arguments**, such as `sort=`, are not built.
- **Cost:** for `n` rows in the two frames together and `k` pairs, about `n + k` steps, on every
  core for the lookups, and one copy of each column of the result. One key of numbers is looked
  up as it is, straight by value when the keys are whole numbers in a range not much wider than
  `n`, and through a hash of them otherwise. A key of numbers that may hold `None` is copied first,
  with a number that is no key in place of each `None`. A key of `str`, several keys and
  `how="outer"` first copy the key columns of the two frames end to end and make them one column of
  whole numbers in a few passes, and `how="outer"` sorts the different keys. The result is the same
  on any number of cores.

### Left, right and outer joins

`how="left"` keeps every row of `left`, `how="right"` every row of `right`, and
`how="outer"` every row of both. A row with no partner holds `None` in the other frame's
columns, so those columns [may hold `None`](missing-values.md#in-a-dataframe) in the
result's type:

```python
print(trades.merge(listings, on="symbol", how="left"))
print(trades.merge(listings, on="symbol", how="outer"))
```

With trades of the symbols 7, 3 and 5 and the listings above, this prints:

```text
   symbol   price   lot
0       7  189.50   100
1       3  410.00    10
2       5   12.25  <NA>
   symbol  price   lot
0       3  410.0    10
1       5  12.25  <NA>
2       7  189.5   100
3       8   <NA>     1
```

- **Which columns may hold `None`** is known when compiling, from `how`, which is why it
  is a string literal: the columns of `right` that are no keys in a left join, those of
  `left` in a right join, and both in an outer join. A left join's `lot` above is an
  `Array[i64 | None, 1]`, so the program checks an element, or calls
  [`fillna` or `dropna`](missing-values-in-frames.md#dropna-and-fillna-of-a-frame), before it uses
  the numbers. A key keeps its type: every row has one, from the frame that has the row.
- **The rows** of a left join follow `left`, as the inner join's do. Those of a right join
  follow `right`, and for one row of `right` its partners in the order of `left`. Those of
  an outer join follow the keys in sorted order, a `None` or a NaN key last, and for one key
  the rows of `left`, each with its partners in the order of `right`. This is pandas's
  order.
- **A column that already may hold `None`** keeps its type, and a `None` it held looks the
  same as one the join put there.
- **A column with a [unit](astrobaryon-table.md#columns-with-units)** has NaN in the rows without a
  partner and keeps its type, as a missing quantity read from a file is NaN. A column of times or of
  positions has no value for "missing", so a join that would leave gaps in one is a compile error.
- **Cost:** as the inner join, and one validity bitmap for each column that may hold `None`.

### Rows without a partner

`how="left_anti"` keeps the rows of `left` that have no partner in `right`, and `how="right_anti"` the
rows of `right` that have none in `left`, as in pandas 3 (roadmap 3.13.64). This gives the trades of a
symbol that is not listed:

```python
print(trades.merge(listings[["symbol"]], on="symbol", how="left_anti"))
```

```text
   symbol  price
0       5  12.25
```

The columns are those of the left and the right join, so every column that comes from the other frame
is all `None`. Give that frame's keys alone, `listings[["symbol"]]`, to keep only your own columns; this
also joins frames with columns of times or positions, which cannot hold `None`. A row that repeats stays
as often as it was: `drop_duplicates` after the join gives the difference of two sets, AstroPy's
`setdiff`. The rows keep their order.

### Every row with every row

`how="cross"` gives each row of the left frame with every row of the right one, as in pandas (roadmap
3.13.73). It takes no key, and is how a table of all combinations is made:

```python
def main() -> None:
    lenses = DataFrame({"focal": Array([200.0, 400.0])})
    cameras = DataFrame({"camera": ["A", "B"], "pixel": Array([3.8, 5.4])})
    pairs = lenses.merge(cameras, how="cross")
    print(pairs.assign(scale=206.265 * pairs.pixel / pairs.focal))
```

```text
   focal camera  pixel     scale
0  200.0      A    3.8  3.919035
1  200.0      B    5.4  5.569155
2  400.0      A    3.8  1.959517
3  400.0      B    5.4  2.784577
```

The rows follow the left frame, and for one row of it the right frame. A name that both frames have gets
the two `suffixes=`. **Cost:** the result has as many rows as the product of the two numbers of rows, so
two frames of 10,000 rows give 100 million.

### Where each row came from

`indicator=True` adds a last column, `_merge`, which says of each row whether both frames had it: `both`,
`left_only` or `right_only`, as in pandas (roadmap 3.13.66). `indicator="source"` names the column
`source`:

```python
listed = trades.merge(listings, on="symbol", how="outer", indicator=True)
print(listed)
print(len(listed[listed._merge == "right_only"]), "listed, never traded")
```

```text
   symbol  price   lot      _merge
0       3  410.0    10        both
1       5  12.25  <NA>   left_only
2       7  189.5   100        both
3       8   <NA>     1  right_only
1 listed, never traded
```

The column holds texts, where pandas's is a categorical, and works with every `how`. What `indicator=` is
given is a literal, since the result's type lists its columns.

### Keys that must not repeat

A key that repeats by mistake makes a join longer than the program expects. `validate=` makes that a
`ValueError`, with pandas's words (roadmap 3.13.74):

```python
def prices(trades: DataFrame[Trade], listings: DataFrame[Listing]) -> Raises[None, ValueError]:
    print(trades.merge(listings, on="symbol", validate="many_to_one"))
```

| `validate=` | In short | What must not repeat |
| --- | --- | --- |
| `"one_to_one"` | `"1:1"` | A key in either frame |
| `"one_to_many"` | `"1:m"` | A key in the left frame |
| `"many_to_one"` | `"m:1"` | A key in the right frame |
| `"many_to_many"` | `"m:m"` | Nothing |

With a listing twice the error is `Merge keys are not unique in right dataset; not a many-to-one merge`.
Keys that no row of the other frame has count too, and two NaN or two `None` are one key. The rule is a
string literal, since a call with one can fail and a call without cannot. **Cost:** the different keys of
the frame are counted before the join.

## Rows that repeat

`df.drop_duplicates()` gives a new frame without the rows that repeat: of the rows that
hold the same value in every column, the first is kept. `subset` names the columns to
compare, one or a list, and `keep` says which of the rows that repeat stays:

| `keep` | The rows kept |
| --- | --- |
| `"first"`, or left out | The first of each set of rows that repeat |
| `"last"` | The last of each set |
| `False` | Only the rows that do not repeat at all |

```python
print(trades.drop_duplicates(subset="symbol"))
```

With four trades of the symbols 7, 3, 7 and 5, this prints the first trade of each symbol:

```text
   symbol  price  volume
0       7  189.5     100
1       3  410.0     250
2       5   20.0      10
```

- **The rows kept stay in the frame's order**, and the result has the frame's type.
- **Two NaN are the same value here**, as in pandas, though the two are not equal. `0.0`
  and `-0.0` are the same value too.
- **Text is compared exactly**: `"IBM"` and `"ibm"` are two values. A column of `str` is
  put in order first, at the cost given under [Sorting](#sorting).
- **The frame is read, not taken.**
- **A complex column cannot be compared yet**: leave it out with `subset`.
- **`keep` is written out**, as `"first"`, `"last"` or `False`; anything else is a compile
  error, where pandas raises `ValueError`. pandas's `inplace=` is not built.
  `ignore_index=` may be written and changes nothing, since the rows are always numbered anew.
- **Cost:** for `n` rows, a few passes over each column compared, which number the different rows
  with a hash table, then one pass and one copy of the rows kept. Several columns, or one of numbers
  far apart, cost a sort of the rows when many rows are different: more than about a quarter in a
  frame of up to 400,000 rows, and a twelfth in a large one. Rows that are in order already need
  neither.

## Counting values

`df.value_counts("symbol")` gives a new frame with one row for each distinct value of the
column: the value, then `count`, the number of rows that hold it. A list of columns counts
the rows by those columns together, and no argument counts by every column.

```python
print(trades.value_counts("symbol"))
```

With four trades of the symbols 7, 3, 7 and 5, this prints:

```text
   symbol  count
0       7      2
1       3      1
2       5      1
```

- **The largest count comes first.** Values with the same count stay in the order they
  first appear in the frame, as in pandas.
- **The result is a frame**, where pandas gives a `Series` with the values as its index: a
  Baryon frame has no row index. Its columns are the ones named, in the order named, and
  `count`, an `i64`. Read them as `counts.symbol` and `counts.count`.
- **A row with a NaN in a column counted by is not counted**, as in pandas. Empty text is
  a value like any other.
- **No column counted by may be named `count`**, since the result would have two columns
  of that name. This is a compile error; `rename` the column first.
- **The frame is read, not taken.** A complex column cannot be counted by yet.
- **Four arguments change the count**, with pandas's names and meanings, each written out
  as `True` or `False`:

  | Argument | What it does |
  | --- | --- |
  | `ascending=True` | The smallest count comes first |
  | `sort=False` | No sort: the values stay in the order they first appear |
  | `normalize=True` | The last column is `proportion`, an `f64`: each count divided by the number of rows counted |
  | `dropna=False` | A NaN or a `None` is counted as a value like any other |

  With `normalize=True` no column counted by may be named `proportion`. With
  `dropna=False` a column that may hold `None` and holds a NaN too has a row for each,
  where pandas, which has one missing value, has one row
  ([Missing values in a DataFrame](missing-values-in-frames.md)).
- **Cost:** for `n` rows, what [`drop_duplicates`](#rows-that-repeat) costs for the columns
  counted by, then one pass and a sort of the distinct values by count.

## pandas's short forms

Forms that pandas programs use for what a sort, a count or a stack does ([roadmap](../../ROADMAP.md)
3.13.47):

```python
class Sale(Struct):
    shop: str
    sold: int
    price: f64


def main() -> None:
    days = [
        DataFrame([Sale("north", 3, 2.5), Sale("south", 9, 1.0)]),
        DataFrame([Sale("north", 5, 2.0), Sale("east", 9, 1.5)]),
    ]
    sales = concat(days, ignore_index=True)
    print(sales.nlargest(2, "sold"))
    print(sales.nsmallest(1, ["price", "sold"]))
    print(sales.duplicated("shop"))
    print(sales["shop"].value_counts())
    print(sales.groupby("shop").size().reset_index(name="days"))
    print(sales["sold"].idxmax(), sales["sold"].corr(sales["price"]))
    print((sales["price"] > 1.0).mean())
```

```text
    shop  sold  price
0  south     9    1.0
1   east     9    1.5
    shop  sold  price
0  south     9    1.0
[False False  True False]
    shop  count
0  north      2
1  south      1
2   east      1
    shop  days
0   east     1
1  north     2
2  south     1
1 -0.9467292624062575
0.75
```

| Form | Gives |
| --- | --- |
| `df.nlargest(n, "a")`, `df.nsmallest(n, "a")` | The `n` rows with the largest or smallest values of a column of numbers, in order; for a list of columns, those that follow break ties. Rows with equal values keep their order, and rows whose value is missing come last |
| `df.duplicated()`, `df.duplicated("a", keep="last")` | A mask: whether each row is one that [`drop_duplicates`](#rows-that-repeat) with the same arguments leaves out |
| `df["a"].value_counts()`, `df.a.value_counts()` | The frame [`df.value_counts("a")`](#counting-values) gives, with the same arguments |
| `df.reset_index(drop=True)` | A copy of the frame, whose rows are numbered from 0 already |
| `df.groupby("k").size().reset_index(name="n")` | The grouping's own frame, with its last column named `n`; without `name=` it changes nothing, since the keys are columns already |
| `a.idxmax()`, `a.idxmin()` | The row of the first largest or smallest value of a column, missing values passed over, as `argmax` and `argmin` of a column do. Panics on a column with no value |
| `a.corr(b)` | Pearson's correlation of two columns, from the rows where both have a value |
| `(a > 1.0).mean()` | The share of the rows where a mask is true |
| `concat(frames)` | The rows of every frame of a list the program made; see [Stacking frames](#stacking-frames) |

- **Differences from pandas:** the rows of `nlargest` are numbered anew. With a list of columns,
  pandas can give fewer than `n` rows when a value is missing, and here there are `n` while the
  frame has them. `keep=` of `nlargest`, `method=` of `corr`, and `reset_index()` that would make a
  column of row numbers are not built.
- **Cost:** `nlargest` and `nsmallest` sort the columns compared, then copy the `n` rows. `corr`
  takes two passes, and `idxmax` one.

## Describing columns

`df.describe()` gives a new frame of eight rows that sums up every column of numbers: how
many values it has, their mean and standard deviation, the smallest, the three quartiles and
the largest.

```python
print(trades.describe())
```

With the prices 189.5, 410.0, 191.0 and 20.0 and the volumes 100, 250, 50 and 10, this prints:

```text
  statistic       price  volume
0     count    4.000000     4.0
1      mean  202.625000   102.5
2       std  159.857945   105.0
3       min   20.000000    10.0
4       25%  147.125000    40.0
5       50%  190.250000    75.0
6       75%  245.750000   137.5
7       max  410.000000   250.0
```

- **The names are a column, `statistic`**, a column of `str`. pandas has them as the row
  index, which a Baryon frame does not have; Polars names the column the same way. Read
  one number as `summary.price[1]`, the mean.
- **Each column of whole or real numbers gives one `f64` column**, under its own name.
  Columns of `bool`, `str` and complex numbers are left out, as pandas leaves out what is
  not a number. A frame with no column of numbers is a compile error, and so is a column
  of numbers named `statistic`.
- **NaN is left out**, as in pandas. `std` divides by one less than the count, so one value
  has none and gives NaN. A column's own `std` asks which of the two you mean, `ddof=1` or
  `ddof=0` ([Columns](dataframes.md#columns)). A column with no values has the count 0 and
  NaN for the rest.
- **A quartile between two values is taken on the line between them**, as pandas and
  NumPy's `percentile` take it.
- **A column holding both `0.0` and `-0.0` may print a zero with the other sign** in
  `min`, `max` or a quartile. The two are equal, so which one a sort puts first, and which
  one `min` and `max` return ([the tie rule](array-methods.md#methods)), is a choice; Baryon and
  NumPy choose differently. The numbers are the same (roadmap 1.9.189).
- **The frame is read, not taken.**
- **`percentiles=` chooses the percentiles shown** in place of the three quartiles:
  `df.describe(percentiles=[0.1, 0.9])` has the rows `10%` and `90%`, and no `50%` unless
  it is listed. They are shown in rising order and named as pandas names them, `12.5%` for
  `0.125`; an empty list shows none. The list is written out, of numbers from 0 to 1, none
  twice: a mistake is a compile error, where pandas raises `ValueError`.
- **pandas's `include=` and `exclude=` are not built.** Choose columns first,
  `df[["price"]].describe()`.
- **A column with a [unit](astrobaryon-table.md#columns-with-units) is a compile error**: a count
  and a mean share a column of the result, and a count has no unit.
- **Cost:** for `n` rows, one copy and one sort of each column of numbers.

## Stacking frames

`concat([first, second])` gives a new frame with the rows of `first`, then those of
`second`. `concat` is a built-in name, as `DataFrame` is, and takes any number of frames,
written out in a list, or a list the program made: `concat([read(path) for path in paths])`.

```python
week = concat([monday, tuesday])
print(len(week) == len(monday) + len(tuesday))
```

This prints `True`.

- **The frames have one schema**: the same columns, in the same order, of the same types.
  Another schema is a compile error, where pandas would fill the columns a frame lacks
  with missing values, so that a misspelled column is found. Bring the frames into one form
  first, with `df[["a", "b"]]`, `rename` or `assign`, or ask for the
  [columns to be matched](#stacking-frames-with-other-columns).
- **The result has the type of the first frame**, so its rows are that frame's struct.
- **Every frame is read, not taken**, and can be used afterwards.
- **The rows are numbered anew**, as pandas's `ignore_index=True` does: a frame has no
  row index to keep. `ignore_index=` and `axis=0` may be written, and change nothing.
- **pandas's `keys=` is not built.** To say which frame a row came from, give each frame a column
  that says so first, with `assign`.
- **A list the program made** is read too, and panics when it holds no frame, where pandas raises
  `ValueError`. It takes no `join=` or `axis=1`, and a column of times or positions in it is a
  compile error.
- **Cost:** of frames written out, each after the first copies the rows stacked so far. Of a list
  the program made, every row is copied once, however many frames there are.

### Stacking frames with other columns

`join="outer"` keeps every column that any of the frames has, and `join="inner"` the columns that all
of them have. A column is found by its name, wherever it stands in its frame.

```python
class Optical(Struct):
    name: str
    b: f64
    v: f64


class Xray(Struct):
    name: str
    lx: f64


def main():
    optical = DataFrame([Optical("M31", 17.0, 16.0), Optical("M82", 16.2, 15.2)])
    xray = DataFrame([Xray("NGC3516", 42.1), Xray("M82", 45.0)])
    print(concat([optical, xray], join="outer"))
    print(concat([optical, xray], join="inner"))
```

```text
      name     b     v    lx
0      M31  17.0  16.0  <NA>
1      M82  16.2  15.2  <NA>
2  NGC3516  <NA>  <NA>  42.1
3      M82  <NA>  <NA>  45.0
      name
0      M31
1      M82
2  NGC3516
3      M82
```

- **What a frame lacks is `None`** in its rows, so such a column may hold `None`, `f64 | None`, and
  whole numbers stay whole, where pandas turns them into floats. A column with a
  [unit](astrobaryon-table.md#columns-with-units) has NaN there. A column of times or positions
  that a frame lacks is a compile error.
- **The columns stand in the order they first appear**, the first frame's first, as in pandas.
- **A column that two frames have must hold one type in both.** One of the two may hold `None` where
  the other does not.
- **The word is a string literal**, since the result's columns depend on it.
- **Cost:** as above, and one column made for each that a frame lacks.

### Frames side by side

`concat([first, second], axis=1)` gives a new frame with the columns of `first`, then those of
`second`: row `i` of the result is row `i` of each.

```python
print(concat([names, fluxes], axis=1))
```

The frames must have one number of rows, and the program panics when they do not. No two may share
a column's name, which is a compile error: `rename` one, or leave it out with `drop`. Rows are put
together by position alone. To match them by a key, use [`merge`](#joining). Cost: one copy of each
column.

## Turning columns into rows

A wide table has a column for each thing measured. `df.melt(...)` makes it long: a row for each
value, with a column that says which column the value came from.

```python
def main():
    air = DataFrame({"city": ["Paris", "London"], "no2": [20, 11], "o3": [0.5, 1.5]})
    long = air.melt(id_vars="city", value_vars=["no2", "o3"], var_name="gas", value_name="level")
    print(long)
```

```text
     city  gas  level
0   Paris  no2   20.0
1  London  no2   11.0
2   Paris   o3    0.5
3  London   o3    1.5
```

- **`id_vars`** names the columns to keep beside the values, one name or a list. With none, the
  result has only the two new columns.
- **`value_vars`** names the columns to turn into rows. Left out, it is every column that
  `id_vars` does not name.
- **`var_name` and `value_name`** name the two new columns, `variable` and `value` when left out.
- **The four are pandas's**, in its order, and each name is a string literal, since the result's
  columns are part of its type. `ignore_index=` and `col_level=` are compile errors: a frame has no
  index and one level of names.
- **The values share one type.** Columns of one type keep it. Numbers of different types become
  `f64` when one is a float and `i64` when all are whole, and the result may hold `None` when one of
  the columns may. Text beside numbers, or a `u64` beside another type, is a compile error that
  lists the columns, where pandas gives a column of objects.
- **Cost:** the new frame, whose value column is copied as `concat` copies it.

### Pivots

`pivot` and `pivot_table` go the other way: they make a column for each value found in a column. A
frame's columns are part of its type and known when compiling, and those values are not, so both are
compile errors. Group by both columns instead. The numbers are the same, with a row for each pair
rather than a cell:

```python
# air.pivot_table(values="value", index="location", columns="parameter", aggfunc="mean")
table = air.groupby(["location", "parameter"])["value"].mean()
```

The error writes this line from the arguments of the call. For `pivot(columns="location",
values="value")`, whose use is to draw a line for each location, loop over the groups:

```python
for location, group in air.groupby("location"):
    ax.plot(group["value"], label=location)
```
