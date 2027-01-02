# DataFrames

A `DataFrame` is a table: named columns of one length, each column an array. It is the type for
data that comes in rows of mixed types, such as trades, catalog entries or particles, and it
keeps pandas's names for what it does ([decision 0045](../decisions/0045-dataframe.md)).

Three things differ from pandas, and each is there to catch a mistake when compiling or to make
a loop fast:

- **The columns are part of the type.** A frame's type says which columns it has and what each
  holds, so a misspelled column name is a compile error, not a `KeyError` an hour into a run.
- **A column is an array.** `trades.price` is an `Array[f64, 1]`, with every array operation.
  There is no `Series` type to learn.
- **There is no row index.** Rows are numbered from 0, and nothing else.

```python
class Trade(Struct):
    price: f64
    volume: i64


def traded_value(trades: DataFrame[Trade]) -> f64:
    """The total value traded, in the currency of `price`."""
    return (trades.price * trades.volume).sum()


def main():
    trades: DataFrame[Trade] = DataFrame({
        "price": Array([189.5, 410.0, 171.0]),
        "volume": Array([100, 250, 50]),
    })
    print(len(trades), trades.shape, trades.columns)
    print(traded_value(trades))
    print(trades.price[trades.volume > 75])
```

```text
3 (3, 2) ['price', 'volume']
130000.0
[189.5 410. ]
```

This page describes what the compiler builds today. Decision 0045 lists the whole first version;
[What works and what is coming](status.md#dataframes) says which parts are still to come. Tables
mostly come from files: [CSV files](csv-files.md), [Parquet files](parquet-files.md) and
[FITS tables](fits-tables.md) each have a page, and
[Tables and files](../guide/tables-and-files.md) in the guide has a short program for each.

## The type

`DataFrame[S]` is a frame with one column for each field of the struct `S`, in the order `S`
declares them. A field `price: f64` is a column named `price` that holds `f64`s. The struct is
the *schema*: the list of column names and types.

```python
class Trade(Struct):
    price: f64
    volume: i64


def load() -> DataFrame[Trade]: ...
```

A column holds numbers of any number type, `bool`s, or `str`s. A column of `str` is a
[text array](text-arrays.md#in-a-dataframe).

Any of those columns may also hold `None`: a field `bid: f64 | None` is a column read as
an `Array[f64 | None, 1]`, and a field `name: str | None` is text with gaps.
[Missing values](missing-values.md#in-a-dataframe) says
what such a frame does, and how `dropna` and `fillna` give a frame with no gaps. A NaN in a
column of floats counts as missing to them, as in pandas.

A column of floats may have a [unit](units.md): a field `distance: Quantity[u.pc]` is a column
read as a `Quantity[Array[f64, 1], u.pc]`. [Tables with units](astrobaryon-table.md) says what each
operation does to the unit, and reads and writes such frames. A field `seen: Time` is a
[column of times](astrobaryon-table.md#columns-of-times), read as one `Time` of many, and a field
`place: SkyCoord` is a [column of positions](astrobaryon-table.md#columns-of-positions).

A field `when: datetime` is a [column of dates](#columns-of-dates), and `gap: timedelta` a column of
the spans between them.

Two frame types are the same when their columns have the same names and types in the same
order. The struct only names them: a frame built from the columns `price: f64` and
`volume: i64` can be passed where a `DataFrame[Trade]` is expected, whether or not it was
declared with `Trade`. The compiler also works out the type of a frame no struct names, and
writes it by its columns in messages: `DataFrame[price: f64, volume: i64]`.

A frame is stored as one array per column, each contiguous, in Arrow's layout. So a loop over one
column touches only that column's memory, which is what makes `DataFrame[Particle]` a good
container for a simulation: one array per field.

A frame can be a variable, a parameter, a return value, and an item of a list, tuple or
`T | None`. It cannot be a struct field yet.

## Building a frame

`DataFrame({"name": values, ...})` builds a frame from its columns, as pandas does. Each is an
array of rank 1, a list, or one value for every row, and they are in the order written.

```python
prices = Array([189.5, 410.0, 171.0])
volumes = Array([100, 250, 50])
trades = DataFrame({"price": prices, "volume": volumes})
```

- **The arrays move into the frame.** `prices` and `volumes` are not usable after the line
  above, as after any [move](values-and-references.md#moves). Nothing is copied, whatever the
  size. Write `prices.copy()` to keep the array too.
- **A list is read into a new column**, as `Array(values)` reads it: `{"price": [189.5, 410.0]}`.
  The list stays usable. `None` among its items gives a
  [column that may hold `None`](missing-values.md#in-a-dataframe). Cost: one pass over the list,
  and the array.
- **One number, `bool`, `str`, quantity or `Time` is repeated for every row**:
  `{"price": [189.5, 410.0], "venue": "NYSE"}`. One of the columns must be a list or an array,
  which says how many rows there are; without one the frame is a compile error, where pandas
  raises `ValueError`. Write one value as a list, `{"price": [189.5], "venue": "NYSE"}`.
- **Each name is a string literal.** The names become part of the frame's type, so the compiler
  must see them.
- **The columns must have one length.** Columns of two lengths panic when the frame is built,
  as arrays of two lengths panic in arithmetic.

Where the context names the type, as in `trades: DataFrame[Trade] = DataFrame({...})` or a
`return` from a function that returns `DataFrame[Trade]`, a literal column takes its element
type from the schema: `Array([1, 2])` or `[1, 2]` for the column `price: f64` holds `f64`s.

`DataFrame(rows)` builds a frame from a list of structs, one row for each, in order. The struct
is the frame's schema, so `DataFrame(rows)` with `rows: list[Trade]` is a `DataFrame[Trade]`.

```python
rows = [Trade(189.5, 100), Trade(410.0, 250), Trade(171.0, 50)]
trades = DataFrame(rows)
```

The list is read, not moved: each field is copied into its column in one pass over the list, and
`rows` is still usable afterwards. An empty list gives a frame of no rows; `DataFrame([])` needs
the context to name the type, as `empty: DataFrame[Trade] = DataFrame([])` does.

`DataFrame.read_csv(path)` reads a frame from a [CSV file](csv-files.md), its columns found by
the names of the schema's fields. The context names the type here too:
`trades: DataFrame[Trade] = DataFrame.read_csv("trades.csv")`.
`trades.to_csv("trades.csv")` writes a frame as such a file, with no index column.
`DataFrame.read_parquet(path)` reads a frame from a [Parquet file](parquet-files.md) the same
way, each field from the file's column of its name, and `trades.to_parquet(path)` writes one.
`Table.read(path)` and `Table.write(frame, path)` of
[`astrobaryon.table`](astrobaryon-table.md) keep the units of the columns that have them.
`fits.getdata(path, ext)` reads a frame from a [FITS binary table](fits-tables.md), astronomy's
catalogue format, where the context names a frame: `stars: DataFrame[Star] = fits.getdata(path)`.

## Columns

`df.name` and `df["name"]` both read the column `name`, as in pandas. Each is an array of rank 1
inside the frame: reading it copies nothing.

```python
mean = trades.price.mean()
largest = trades["volume"].max()
value = trades.price * trades.volume
expensive = trades.price[trades.price > 200.0]
for price in trades.price:
    print(price)
```

**`std()` and `var()` of a column say which kind they are.** pandas divides the squares by one less
than the count, `ddof=1`; NumPy and AstroPy's tables divide by the count, `ddof=0`. On a few values
the two are far apart, so a call that names neither is a compile error
([decision 0042](../decisions/0042-statistics.md), point 6):

```python
spread = trades.price.std(ddof=1)   # what pandas prints
spread = trades.price.std(ddof=0)   # what NumPy and AstroPy print
```

```text
error: `std` of a table's column needs `ddof=0` or `ddof=1`
 --> main.byn:3:11
  |
3 |     print(df.price.std())
  |           ^^^^^^^^^^^^^^ divided by n, or by n - 1?
  = note: pandas divides by n - 1: `df.price.std(ddof=1)`; NumPy and AstroPy divide by n: `df.price.std(ddof=0)`
```

The same holds for some of a column's values or a copy of them, `df.price[mask].std()` and
`df.price.dropna().std()`. An array computed from a column, `(df.high - df.low).std()`, or kept
under a name of its own first is an array like any other: its `ddof` is 0 when left out, as
[NumPy's is](array-methods.md#means-and-variances). What pandas computes for a whole frame or for
groups, `df.std()`, `df.groupby("symbol").price.std()`, the `"std"` of
[`agg`](dataframe-operations.md#grouping) and the `std` row of
[`describe`](dataframe-operations.md#describing-columns), divides by one less than the count, as
in pandas.

**A reduction of a column of plain numbers does not skip NaN.** Such a column is an array, so
`trades.price.mean()`, `sum()`, `min()`, `max()`, `var()` and `std()` give NaN when the column
holds one, as NumPy's do, where a pandas `Series` skips it. To leave the NaNs out, reduce the
frame or drop them first:

```python
from math import nan


class Star(Struct):
    name: str
    color: f64


def main():
    stars: DataFrame[Star] = DataFrame({
        "name": Array(["a", "b", "c"]),
        "color": Array([0.5, nan, 0.75]),
    })
    print(stars.color.mean())                         # nan
    print(stars.color.dropna().mean())                # 0.625
    print(stars[["color"]].mean())                    # skips it, as pandas does
```

This prints:

```text
nan
0.625
   color
0  0.625
```

A reduction of a frame, `describe` and the reductions of a
[`groupby`](dataframe-operations.md#grouping) skip NaN, as pandas's do. The reductions of a
column whose field is `f64 | None` skip its `None`s and its NaNs
([missing values](missing-values.md#reductions-skip-none)).

A name the frame does not have is a compile error that lists the names it has:

```text
error: `DataFrame[Trade]` has no column `cost`
  --> main.byn:20:9
   |
20 |     a = trades.cost
   |         ^^^^^^^^^^^ not a column
   = note: its columns are `price`, `volume`
```

`df["name"]` takes a string literal, for the same reason a new frame's names are literals.

**Changing a column.** A column is changed in place like any array, and a frame passed as
`InOut` is changed for the caller:

```python
def reprice(trades: InOut[DataFrame[Trade]], factor: f64):
    trades.price *= factor
    trades["volume"][0] = 7
```

The argument must be a frame of the same columns; the struct that names its rows may differ. A
frame is not an `InOut` argument of an optional frame, `InOut[DataFrame[Trade] | None]`: the
function could store `None` where the caller keeps a frame.

**Replacing a column.** `df["name"] = array` and `df.name = array` put a new array in place of the
column. The array moves in and the old column is freed. Its length must be the frame's number of
rows, or the assignment panics. A column passed as `InOut` is checked the same way when the call
returns. Its element type must be the column's: a frame's type never changes, so assignment cannot
add a column. Adding and removing columns give a new frame ([`assign` and
`drop`](#choosing-and-changing-columns)).

**A column cannot be moved out of its frame.** `kept = trades.price` is an error, since it would
leave the frame with a column missing. Copy the column to keep it on its own:
`kept = trades.price.copy()`.

## Rows

`df[i]` is row `i` as a value of the schema's struct: `trades[0]` is a `Trade`. Rows are numbered
from 0, and a negative literal counts from the end, so `trades[-1]` is the last row.

```python
first = trades[0]
print(first.price, first.volume)
print(trades[-1])
```

```text
189.5 100
Trade(price=171.0, volume=50)
```

- **A row is a copy.** The frame stores columns, not rows, so `df[i]` builds a new struct from
  element `i` of each column. Changing the struct does not change the frame, and a row cannot be
  assigned: write `df.price[i] = 200.0` to change one value.
- **A row number out of range panics**, as an array index does.
- **A field of `str` owns a copy of its text**, one allocation for each such field, so the
  row does not depend on the frame ([text columns](text-arrays.md#in-a-dataframe)).
- **Prefer columns in a hot loop.** `df[i]` reads every column to build one struct. A loop that
  needs two columns of a wide frame is faster reading `df.price[i]` and `df.volume[i]`, and
  faster still as whole-array arithmetic on the columns.
- **The frame needs a struct to give.** A frame whose columns the compiler worked out, such as
  `DataFrame({"price": prices})`, has no struct for a row, and `df[i]` on it is a compile error.
  Declare it with one, `trades: DataFrame[Trade] = DataFrame({...})`, to read its rows.

## Choosing rows

A mask, a slice, `head` and `tail` each give a new frame with the same columns and some of the
rows:

| Expression | The rows it keeps |
| --- | --- |
| `df[mask]` | The rows where `mask`, an `Array[bool, 1]`, is `True` |
| `df[i:j]`, `df[i:j:k]` | The rows a slice chooses, as Python's slice of a list does |
| `df.head(n)` | The first `n` rows; all but the last `-n` when `n` is negative |
| `df.tail(n)` | The last `n` rows; all but the first `-n` when `n` is negative |
| `df.take(rows)` | The rows at the positions `rows`, a `list[int]` or an `Array[int, 1]`, in that order |

`n` is 5 when left out, and can be given by name, `df.head(n=3)`.

```python
costly = trades[trades.price > 180.0]
busy = trades[(trades.price > 180.0) & (trades.volume >= 200)]
print(costly)
print(busy)
print(trades[::-1].head(2))
```

```text
   price  volume
0  189.5     100
1  410.0     250
   price  volume
0  410.0     250
   price  volume
0  171.0      50
1  410.0     250
```

- **A mask is built from columns.** A comparison of a column is an array of `bool`, and `&`,
  `|` and `~` combine such arrays; each comparison needs its own parentheses, as in pandas. A
  mask of another length than the frame panics.
- **`isin` keeps the rows whose value is in a list**, as in pandas:
  `trades[trades["volume"].isin([50, 250])]`, and `~` in front of the mask keeps the others.
  `values.isin(wanted)` works on any array of rank 1 of whole numbers, floats or `str`. `wanted`
  is a list or an array of the same type, such as another frame's column; a value of another
  type, which pandas never finds, is a compile error. NaN finds NaN, and a `None` is never found.
  Cost: a few values are compared one by one; more are looked up, one look for each row, so a
  list as long as the frame is fine.
- **The result is a new frame.** Its columns are copies of the rows chosen, at the cost of one
  pass over each column, so changing it does not change the frame it came from. To keep only
  some rows of a frame, assign the result back: `trades = trades[trades.volume > 0]`. The old
  columns are then freed [one by one](#what-a-new-frame-costs), each once its rows are chosen.
- **Rows are numbered again from 0**, since a frame has no row index
  ([decision 0045](../decisions/0045-dataframe.md)). pandas would print `busy` with the number
  1, the row's number in `trades`.
- **`take` gives rows in any order**, once or many times: `df.take([2, 0, 0])`, or
  `df.take(df.price.argsort())` for the rows by price. A position below 0 counts from the end, and
  one the frame does not have panics. It is pandas's `df.take` and `df.iloc[rows]`, and AstroPy's
  `t[rows]`.
- **A slice never panics for its bounds.** Bounds past either end stop at the end, as for a
  Python list, so `df[:100]` of a frame of 3 rows is all 3. A step of 0 panics.
- **Rows chosen cannot be assigned.** `df[mask] = ...` is a compile error; assign by column,
  `df.price[mask] = 0.0`.

## Looping over rows

`for row in df.itertuples():` runs once for each row, with `row` the schema's struct, as
`df[i]` gives it. A loop over the frame itself, `for row in df:`, is not built yet.

```python
for row in trades.itertuples():
    print(row.price, row.volume)

busy = [row for row in trades.itertuples() if row.volume >= 100]
```

```text
189.5 100
410.0 250
171.0 50
```

- **Each row is a new struct**, a copy of one element of each column, which the loop variable
  owns: the loop may keep it, as the comprehension above does, move it, or assign the variable
  another row. Changing it does not change the frame.
- **The frame is borrowed for the loop.** The body cannot change the frame it loops over; to
  change a column row by row, loop over the numbers, `for i in range(len(df)):`.
- **`itertuples` takes no arguments and belongs in a loop.** A frame has no row index to
  leave out, and its rows are already named by the struct. It works inside `enumerate` and
  `zip` and in a comprehension; `rows = df.itertuples()` on its own is a compile error.
- **Prefer columns for arithmetic.** A loop over rows reads every column for every row.
  `(df.price * df.volume).sum()` does the same work as one pass over two arrays, and is the
  form the compiler vectorizes.
- **The frame needs a struct to give**, as for `df[i]`.

## Looping over groups

`for key, group in df.groupby("symbol"):` runs once for each group of rows that share a key,
in the order of the keys ([grouping](dataframe-operations.md#grouping) has the rules for
keys). `key` is the group's key and `group` a new frame of the group's rows, with every
column of `df`, the key columns included:

```python
for symbol, rows in trades.groupby("symbol"):
    print(symbol, len(rows), rows.price.mean())
for key, rows in trades.groupby(["venue", "symbol"]):
    print(key, rows.volume.sum())
```

With five trades of the symbols 7, 3, 7, 3 and 9, at the venues east, west, west, west and
east, this prints:

```text
3 2 407.75
7 2 190.25
9 1 171.0
('east', 7) 100
('east', 9) 75
('west', 3) 300
('west', 7) 300
```

- **The key is one value for one key column, and a tuple for a list of them**, a list of one
  included: `for key, group in df.groupby(["symbol"]):` gives the tuple `(3,)`, as in
  pandas. A key column that may hold `None` gives a key of that type, though a row whose
  key is `None` is in no group.
- **The loop borrows each group.** `group` is a new frame that the loop frees before the
  next pass, so it is read inside the loop: passed to a function, reduced, grouped again.
  To keep one, keep `group.copy()`; to keep a key of `str`, `key.copy()`. A loop over a
  list of lists borrows its elements the same way.
- **The frame is borrowed for the loop**, as in a loop over rows.
- **`sort=False`** visits the groups in the order their keys first appear.
- **`df.groupby(...)` is still not a value.** `g = df.groupby("symbol")` is a compile error;
  the loop and the reductions are the forms it has.
- **Cost:** the sort that finds the groups, once, then one copy of each group's rows. A
  reduction, `df.groupby("symbol").sum()`, does the same work without the copies.

## Choosing and changing columns

A frame's type lists its columns, so a frame never gains, loses or renames a column in place.
Each of these gives a new frame, whose type the compiler works out:

| Expression | The frame it gives |
| --- | --- |
| `df[["a", "b"]]` | Copies of the columns named, in the order written |
| `df.assign(name=values)`, `df.assign(name=0.5)` | The frame with a column added at the end, or replaced where it stands when `name` is already a column. One value fills every row |
| `df.drop(columns=["a"])`, `df.drop(columns="a")`, `df.drop("a", axis=1)` | The frame without the columns named |
| `df.rename(columns={"old": "new"})`, `df.rename({"old": "new"}, axis=1)` | The frame with columns under new names |

```python
priced = trades.assign(notional=trades.price * trades.volume)
print(priced)
print(priced[["volume", "price"]])
value = priced.drop(columns=["volume"]).rename(columns={"notional": "value"})
print(value)
```

```text
   price  volume  notional
0  189.5     100   18950.0
1  410.0     250  102500.0
2  171.0      50    8550.0
   volume  price
0     100  189.5
1     250  410.0
2      50  171.0
   price     value
0  189.5   18950.0
1  410.0  102500.0
2  171.0    8550.0
```

- **`assign`, `drop` and `rename` take the frame.** Its columns move into the result, which
  costs nothing however many rows there are, and the old name is gone, as for any moved
  value: after the first line above, `trades` cannot be read. This is where Baryon differs
  from pandas, which copies. To keep the old frame too, take a copy: `trades.copy().assign(...)`.
  A frame borrowed from a caller cannot be taken, so a function that changes the columns of
  its parameter copies it, or takes it as `Owned[DataFrame[Trade]]`.
- **`df[["a", "b"]]` reads the frame and copies** the columns it names, at the cost of one
  pass over each, so the frame stays as it was. After a call or another choice nothing is copied
  twice: `trades[trades.volume > 0][["symbol", "price"]]` and
  `trades.sort_values("price")[["symbol", "price"]]` copy the rows of those two columns alone.
- **Column names are string literals**, checked when compiling: a name the frame does not
  have is a compile error in all four, also in `rename`, where pandas ignores it. Naming one
  column twice, leaving no columns, and giving two columns one name are compile errors too.
- **A new column is an array of rank 1 or a list** with the frame's number of rows, or `assign`
  panics. The array moves in, so a column of the same or another frame is copied first:
  `df.assign(backup=df.price.copy())`.
- **One value fills every row**, as in pandas: `df.assign(fee=0.25, venue="NYSE")`. The value
  is a number, a `bool` or a `str`, a literal or computed, and the column has its type, so
  `fee=1` gives a column of `i64`. A value that may be `None` is a compile error, and so is a
  column given twice in one `assign`, as a keyword given twice is in Python.
- **`axis=1` and `axis="columns"` name the columns**, as in pandas: `df.drop("a", axis=1)`
  is `df.drop(columns="a")`, and `df.rename({"old": "new"}, axis="columns")` is
  `df.rename(columns={"old": "new"})`. The first argument can also be written `labels=` in
  `drop` and `mapper=` in `rename`. The axis is written out. A `DataFrame` has no row index,
  so `axis=0`, `axis="index"` and a first argument with no `axis`, which name row labels in
  pandas, are compile errors.
- **The arguments of `assign` are computed before the frame is taken**, so they can read
  it, as `trades.price * trades.volume` does above. Each one sees the frame as it was: a
  column added earlier in the same call cannot be read by a later argument.
- **The result has no struct for its rows** until it meets one: its type is written
  `DataFrame[price: f64, volume: i64, notional: f64]` in messages. Assign it to a variable,
  pass it or return it as `DataFrame[Priced]`, where the struct `Priced` lists the same
  columns in the same order, and `df[i]` and `itertuples` give `Priced` values.

### What a new frame costs

Every method that gives a new frame leaves the old one as it was, which takes a copy of each column
that stays whole. The compiler leaves the copy out where nothing reads the old frame again:

```python
def cleaned(path: str) -> Raises[DataFrame[Trade], OSError | ValueError]:
    trades: DataFrame[Trade] = read_csv(path)
    trades = trades.fillna(0.0)              # every column moves on, and prices lose their NaNs
    trades = trades.round(2)                 # volume, whole numbers, moves on
    return trades[trades.volume > 0]         # each old column is freed once its rows are chosen
```

- **It counts for a frame that the function owns**: a variable, the result of a call or an
  `Owned[DataFrame[Trade]]` parameter. A name of its own does as well, `filled = trades.fillna(0.0)`,
  when `trades` is not read below.
- **A frame that a caller lends stays the caller's.** `def priced(trades: DataFrame[Trade])` copies
  the columns in `trades.copy().assign(...)`, also when the caller is done with them. Take
  `Owned[DataFrame[Trade]]` instead, and the columns move.
- **Memory:** choosing rows, rounding or filling a large frame needs room for the frame and about one
  more column, not for two frames. A sort needs its order of the rows too, 8 bytes for each.
- **The results are the same** either way.

## Sorting, grouping and joining

`sort_values`, `groupby(...).agg(...)`, `merge`, `drop_duplicates`, `value_counts`,
`describe` and `concat` build a new frame from all the rows of one frame or several. They
have their own page:
[Sorting, grouping and joining DataFrames](dataframe-operations.md). Running means, the change from
the row before, ranks and running sums, down a column or inside each group, are in
[Windows, ranks and steps of a column](column-methods.md).

## Columns of dates

A field `when: datetime` of the [`datetime` module](datetime.md) is a column of calendar dates and
times, and `gap: timedelta` one of the spans between them (roadmap 3.13.60). They print, compare and
sort as pandas' `datetime64` and `timedelta64` columns do:

```python
from datetime import datetime, timedelta


class Visit(Struct):
    who: str
    when: datetime


def main() -> Raises[None, OSError | ValueError]:
    with open("visits.csv", "w") as file:
        file.write("who,when\nAda,2026-03-01 09:30\nMax,2026-01-15 14:00\nAda,2026-01-15 08:00\n")
    visits: DataFrame[Visit] = DataFrame.read_csv("visits.csv")
    print(visits.sort_values("when"))
    print(visits[visits.when >= datetime(2026, 2, 1)])
    print(visits.when.min(), visits.when.max() - visits.when.min())
    print(visits.groupby("who").agg(first=("when", "min"), n=("when", "count")))
    since = visits.assign(gap=visits.when - visits.when.min())
    print(since[since.gap < timedelta(days=1)])
    print(since.gap / timedelta(hours=1))
```

```text
   who                when
0  Ada 2026-01-15 08:00:00
1  Max 2026-01-15 14:00:00
2  Ada 2026-03-01 09:30:00
   who                when
0  Ada 2026-03-01 09:30:00
2026-01-15 08:00:00 45 days, 1:30:00
   who               first  n
0  Ada 2026-01-15 08:00:00  2
1  Max 2026-01-15 14:00:00  1
   who                when             gap
0  Max 2026-01-15 14:00:00 0 days 06:00:00
1  Ada 2026-01-15 08:00:00 0 days 00:00:00
[1081.5    6.     0. ]
```

- **A column is an array.** `df.when` is an `Array[datetime, 1]`, so `df.when[0].year` reads one
  date and `for when in df.when:` walks them. A frame is built from a list of dates,
  `DataFrame({"when": [first, second]})`, or one date for every row.
- **Arithmetic** is between a column and one value or two columns of one length: dates minus dates
  give spans, dates plus or minus spans give dates, spans add and subtract, and a span over a span is
  a number, `df.gap / timedelta(hours=1)`. The six comparisons give an array of `bool`s.
- **`min`, `max`, `argmin`, `argmax` and `argsort`** work on both, and so do `sort_values`,
  `groupby` and `merge` by such a column, `drop_duplicates`, `value_counts`, `unique` and
  `nunique`. A grouping reduces one with `count`, `size`, `first`, `last`, `min`, `max` and
  `nunique`.
- **A part of each date** is read after `.dt`, as in pandas: `df.when.dt.month`
  ([The parts of a date](#the-parts-of-a-date)).
- **Every row prints to one precision**, as in pandas: the day alone when each time is midnight,
  otherwise seconds, or 3, 6 digits after them when a row needs them.
- **Dates with and without a distance from UTC** may stand in one column, but have no order.
  `sort_values`, `min`, `max`, `groupby`, `merge`, `drop_duplicates`, `nunique` and `-` then stop
  the program with Python's message, and `==` is `False`. When a file may mix them, check first: with
  `aware = [t.tzinfo is not None for t in df.when]`, they are of one kind when
  `any(aware) == all(aware)`. Two dates with different distances compare as the moments they are,
  and each keeps its own.
- **Not built:** `datetime | None`, so `merge` with `how="left"` is a compile error when it would leave
  a date missing; `describe`; the mean of dates; `to_parquet` and FITS tables; columns of `date` or
  `time`. [CSV files](csv-files.md) hold dates but not spans.
- **Cost:** a date takes 96 bytes and a span 24, where pandas takes 8. In a million rows, with
  `--release`, a filter takes about 0.03 s, `sort_values` 0.1 s and `min` 0.04 s.

### The parts of a date

`df.when.dt` stands before the name of a part, and gives a new array with that part of each element
(roadmap 3.13.68). To group by one, make it a column:

```python
from datetime import datetime


class Visit(Struct):
    who: str
    when: datetime


def main() -> Raises[None, ValueError]:
    visits: DataFrame[Visit] = DataFrame([
        Visit("Ada", datetime(2026, 1, 15, 8)), Visit("Max", datetime(2026, 1, 31, 14)),
        Visit("Ada", datetime(2026, 3, 2, 9, 30)),
    ])
    print(visits.when.dt.month, visits.when.dt.day_name())
    print(visits[visits.when.dt.hour < 12])
    by_month = visits.assign(month=visits.when.dt.month)
    print(by_month.groupby("month").agg(visits=("who", "count"), last=("when", "max")))
```

```text
[1 1 3] ['Thursday' 'Saturday' 'Monday']
   who                when
0  Ada 2026-01-15 08:00:00
1  Ada 2026-03-02 09:30:00
   month  visits                last
0      1       2 2026-01-31 14:00:00
1      3       1 2026-03-02 09:30:00
```

| After `.dt` | Gives |
| --- | --- |
| `year`, `month`, `day`, `hour`, `minute`, `second`, `microsecond` | That part, an `i64` |
| `weekday`, `dayofweek`, `day_of_week` | The day of the week, 0 for Monday |
| `dayofyear`, `day_of_year`; `quarter`; `days_in_month`, `daysinmonth` | The day of the year from 1, the quarter from 1, the length of the month |
| `is_leap_year`, `is_month_start`, `is_month_end`, `is_quarter_start`, `is_quarter_end`, `is_year_start`, `is_year_end` | A `bool` |
| `day_name()`, `month_name()` | `"Monday"`, `"January"`, in English |
| `strftime(date_format)` | Text in the letters of [`datetime.strftime`](datetime.md), such as `"%Y-%m"` for a year and its month |
| `normalize()` | The same days at midnight, to group by day |
| `days`, `seconds`, `microseconds`, `total_seconds()` of a column of `timedelta` | Its three parts, and the whole span in seconds |

A date with a distance from UTC gives what its own clock shows. The numbers are `i64`, where pandas
has `int32`. The rest of pandas' `.dt`, such as `floor`, `to_period` and `isocalendar`, is a compile
error that says what to write.

## `len`, `shape` and `columns`

| Expression | Result |
| --- | --- |
| `len(df)` | The number of rows, an `i64` |
| `df.shape` | `(rows, columns)`, a `tuple[i64, i64]` |
| `df.columns` | The column names in order, a new `list[str]` |

`shape` and `columns` are the frame's own attributes. A column with one of those names is still
reached as `df["shape"]`, as in pandas.

## `info`

`df.info()` prints what a frame holds, as pandas does: how many rows, and for each column its name,
how many values are there and its type. Look at it first after reading a file:

```python
class Passenger(Struct):
    name: str
    age: f64 | None
    cabin: str | None
    fare: f64

def main():
    passengers: DataFrame[Passenger] = DataFrame({
        "name": ["Braund", "Cumings", "Heikkinen"],
        "age": [22.0, 38.0, None],
        "cabin": [None, "C85", None],
        "fare": [7.25, 71.2833, 7.925],
    })
    passengers.info()
```

```text
DataFrame: 3 rows
Data columns (total 4 columns):
 #   Column  Non-Null Count  Dtype
---  ------  --------------  -----
 0   name    3 non-null      str
 1   age     2 non-null      f64 | None
 2   cabin   1 non-null      str | None
 3   fare    3 non-null      f64
dtypes: f64(1), f64 | None(1), str(1), str | None(1)
```

- **The types are Baryon's**, as the struct writes them, where pandas has `float64` and `object`.
- **`None` and NaN are both missing**, as in pandas, so a column's count leaves out both.
- **It takes no arguments** and returns nothing. pandas's lines for the index and for the memory
  are left out: a frame has no index, and a column of numbers takes the size of its type for each
  row.
- **Cost:** one pass over each column that may hold `None` or NaN.

## `copy`

`df.copy()` is a new frame with a copy of every column. It costs one pass over the frame's
memory. After a call or a choice of rows, `trades[trades.volume > 0].copy()`, it costs nothing more,
since nothing else holds that frame. Assigning a frame, `other = trades`, moves it instead and copies
nothing; `trades` is then no longer usable.

## `round` and `equals`

```python
stars = DataFrame({"flux": Array([1.234, 5.678]), "count": Array([3, 4])})
print(stars.round(1))
print(stars.equals(stars.copy()), stars.equals(stars.round(1)))
```

```text
   flux  count
0   1.2      3
1   5.7      4
True False
```

- **`df.round(decimals)`** gives a new frame with each number rounded as
  [`round` of an array](array-methods.md) rounds it, to whole numbers when `decimals` is left out. A
  column with a unit keeps it, a `None` stays, and text, `bool`s, times and positions are copied.
- **`df.equals(other)`** is `True` when the two frames have as many rows and the same values in
  them. A `None` equals a `None`, and a NaN a NaN. The two must have the same columns, which the
  compiler checks. A frame with a column of times or positions is not compared yet. Cost: one pass
  over each column.

## Printing

`print(df)` writes the table pandas prints for the same frame, and a frame in an f-string,
`f"{df}"`, becomes the same text:

```python
trades: DataFrame[Trade] = DataFrame({"price": prices, "volume": volumes})
print(trades)
```

```text
   price  volume
0   1.50      10
1   2.25     200
2  -3.00       3
```

The first column numbers the rows from 0. The rules are those of pandas 3 at its default
options:

- **Floats.** A column of floats shows up to 6 decimals, and as many as its longest value
  needs: 1.5 and 2.25 print as `1.50` and `2.25`. The column switches to powers of ten,
  `1.500000e+10`, when a value is under 0.000001 in size and not zero, or when one is over
  1,000,000 and the column would be over 12 characters wide. A `NaN` prints as `NaN`.
- **Missing values.** A `None` in a column that may hold one prints as `<NA>`, and that
  column's floats each have their own decimals: [missing values](missing-values.md#printing).
- **Text.** A tab or a line end inside a text or a column's name prints as `\t`, `\n` or `\r`, so
  every row stays on one line. A text of more than 49 characters, counted after that, prints
  its first 46 and `...`.
- **Long frames.** A frame of more than 60 rows prints its first 5 and last 5 rows, with a row
  of dots between them.
- **Wide frames.** Columns that do not fit in 80 characters are left out of the middle, with
  `...` in their place.
- **The size.** A frame cut either way ends with its size, such as `[100 rows x 2 columns]`.
- **No rows.** A frame with no rows prints `Empty DataFrame`, then its column names.
- **Everything.** `df.to_string()` is the text with every row, every column and every character,
  however long or wide that makes it: `print(df.to_string())`. For some of the rows, choose them
  first, `df.head(100).to_string()`. It takes no arguments. Cost: one text for each cell, all held at
  once.

```text
        a   b
0     0.0   0
1     1.5   1
2     3.0   2
3     4.5   3
4     6.0   4
..    ...  ..
95  142.5  95
96  144.0  96
97  145.5  97
98  147.0  98
99  148.5  99

[100 rows x 2 columns]
```

Printing formats only the rows it shows, so it costs the same for ten rows or ten million.

Three limits today:

- The width is always 80 characters. pandas measures the terminal's width when it prints to
  one.
- A column of complex numbers prints each value as `print` does, `(1+2j)`, where pandas
  prints `1.0+2.0j`.
- A frame inside a list or tuple prints as its columns, one array after another, and not as
  a table. Print each frame on its own.

The formatting is written in Baryon, in the standard library's `frames.byn`
([decision 0038](../decisions/0038-standard-library-in-baryon.md)).
