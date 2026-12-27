# Coming from AstroPy's tables

[AstroPy's guide to data tables](https://docs.astropy.org/en/stable/table/index.html) teaches
`Table` and `QTable`. This page follows it section by section and says what to write in Baryon for
each thing it does, what works in another way, and what is not here. The
[reference for tables](../reference/astrobaryon-table.md) covers files, units, times and positions
in full.

A table in Baryon is a [`DataFrame`](../reference/dataframes.md) with pandas's names for what it
does. Its columns are part of its type, so the compiler finds a misspelled column or a wrong unit
before the program runs. That is also the source of most differences below: a program cannot add a
column to a table it already has, and makes a new table that has it.

## A night's log, start to finish

File `log/main.byn`:

```python
from astrobaryon import units as u


class Optical(Struct):
    name: str
    b: Quantity[u.mag]
    v: Quantity[u.mag]


class Xray(Struct):
    name: str
    flux: Quantity[u.erg / u.s / u.cm**2]


def main():
    # Table(rows=[...]) and vstack: two nights of one kind of table.
    first = DataFrame([
        Optical("M31", 17.02 * u.mag, 16.01 * u.mag),
        Optical("M82", 16.21 * u.mag, 15.22 * u.mag),
    ])
    second = DataFrame([
        Optical("M31", 17.18 * u.mag, 16.13 * u.mag),
        Optical("M101", 15.09 * u.mag, 15.48 * u.mag),
    ])
    log = concat([first, second])

    # t.group_by("name").groups.aggregate(np.mean), and t.round(2)
    means = log.groupby("name").mean().round(2)
    print(means)

    # t["color"] = t["b"] - t["v"], and t[t["color"] > 0]
    colors = log.assign(color=log.b - log.v)
    print(colors[colors.color > 0.0 * u.mag])

    # join(means, xray, join_type="left"): NaN where a galaxy has no flux.
    xray = DataFrame([Xray("M82", 2.5e-11 * u.erg / u.s / u.cm**2)])
    print(means.merge(xray, on="name", how="left"))

    # t[t.argsort("v")[:2]], t.pformat_all() and (t1 == t2).all()
    brightest = means.take(means.v.value.argsort()).head(2)
    print(brightest.to_string())
    print(brightest.equals(means.sort_values("v")[:2]))
```

```text
$ baryon run log
   name      b      v
           mag    mag
0  M101  15.09  15.48
1   M31  17.10  16.07
2   M82  16.21  15.22
  name      b      v  color
          mag    mag    mag
0  M31  17.02  16.01   1.01
1  M82  16.21  15.22   0.99
2  M31  17.18  16.13   1.05
   name      b      v           flux
           mag    mag  erg / (s cm2)
0  M101  15.09  15.48            NaN
1   M31  17.10  16.07            NaN
2   M82  16.21  15.22   2.500000e-11
   name      b      v
           mag    mag
0   M82  16.21  15.22
1  M101  15.09  15.48
True
```

## Constructing a table

| AstroPy | Baryon |
| --- | --- |
| `Table([a, b], names=("a", "b"))`, `Table({"a": a, "b": b})` | `DataFrame({"a": a, "b": b})`, each column an array |
| `QTable({"v": [2.0, 5.0] * u.m})` | `DataFrame({"v": Array([2.0, 5.0]) * u.m})` |
| `Table(rows=[(1, "x"), (4, "y")], names=...)` | `DataFrame([Row(1, "x"), Row(4, "y")])`, with `Row` a struct that names the columns and their types |
| `t = Table(names=..., dtype=...)`, then `t.add_row(...)` | Append to a `rows: list[Row]`, then `DataFrame(rows)`: one copy in all, where `add_row` copies the table each time |
| `Table(array_2d, names=("a", "b"))` | `DataFrame({"a": x[:, 0].copy(), "b": x[:, 1].copy()})` |
| `Table(np.zeros(n, dtype=dtype))` | `DataFrame({"a": Array.zeros(n), "b": Array.zeros(n)})` |
| `t[:0].copy()` | `t[:0]` |

## Accessing a table

| AstroPy | Baryon |
| --- | --- |
| `t["a"]`, `t["a"][1]` | `t.a` or `t["a"]`, `t.a[1]` |
| `t[1]`, `t[1]["a"]`, `for row in t` | `t[1]`, `t[1].a`, `for row in t.itertuples()` |
| `t["a", "c"]` | `t[["a", "c"]]` |
| `t[2:5]`, `t[::-1]`, `t[mask]` | The same. A slice is a new table, not a view |
| `t[[1, 3, 4]]`, `t[order]` | `t.take([1, 3, 4])`, `t.take(order)` |
| `len(t)`, `t.colnames` | `len(t)`, `t.columns` |
| `t.info("stats")` | `t.describe()`, of columns without units |
| `(t1 == t2).all()`, `t1.values_equal(t2)` | `t1.equals(t2)`, one answer for the whole table. By row, compare the columns: `t1.a == t2.a` |
| `print(t)` | The same, with the units under the names. More than 60 rows are cut to 10 |
| `t.pprint_all()`, `t.pformat_all()` | `print(t.to_string())`, `t.to_string()` |
| `t.pprint(max_lines=8)` | `print(t.head(8))` |

## Modifying a table

| AstroPy | Baryon |
| --- | --- |
| `t["a"][:] = values`, `t["a"][2] = 30`, `t["c"][0:3] = 100` | `t.a[:] = values`, `t.a[2] = 30`, `t.c[0:3] = 100` |
| `t["a"][[1, 2]] = [3.0, 5.0]`, `t["a"][t["a"] > 3] = 3.0` | `t.a[Array([1, 2])] = Array([3.0, 5.0])`, `t.a[t.a > 3.0] = 3.0` |
| `t[1] = (8, 9)` | `t.a[1] = 8` and `t.b[1] = 9` |
| `t["d"] = values`, `t["d"] = 6`, `t.add_columns(...)` | `t2 = t.assign(d=values)`, `t.assign(d=6)`, with several names in one call. `assign`, `drop` and `rename` take `t` itself, with no copy of its columns: write `t.copy().assign(...)` to keep both |
| `t1 \|= t2`, `t1 \| t2` | `t1.assign(b=t2.b.copy(), c=t2.c.copy())` |
| `t.remove_column("a")`, `t.keep_columns(["b"])` | `t.drop(columns="a")`, `t[["b"]]` |
| `t["a"] = t["a"].astype(float)` | `t.assign(a=t.a.astype(f64))` |
| `t.rename_column("a", "b")` | `t.rename(columns={"a": "b"})` |
| `t.add_row(row)` | `concat([t, DataFrame([row])])`, or a list of rows as above |
| `t.remove_row(0)`, `t.remove_rows([1, 2])` | `t[1:]`, `t[(rows != 1) & (rows != 2)]` with `rows = Array.arange(len(t))` |
| `t.sort("a")`, `t.reverse()`, `t.round(2)` | `t.sort_values("a")`, `t[::-1]`, `t.round(2)`, each a new table |

## Table operations

| AstroPy | Baryon |
| --- | --- |
| `t.group_by("name").groups.aggregate(np.mean)` | `t.groupby("name").mean()`, or `t.groupby("name").agg(b=("b", "mean"), n=("b", "count"))` |
| `for group in t.group_by("name").groups` | `for name, group in t.groupby("name"):` |
| `t.group_by("name").groups[i]` | `t[t.name == "M101"]` |
| Binning with `t.group_by(np.trunc(t["phase"] / 0.1))` | `t.assign(bin=math.trunc(t.phase / 0.1)).groupby("bin").mean()` |
| `vstack([a, b])` | `concat([a, b])` for one kind of table, `concat([a, b], join="outer")` or `join="inner"` for others |
| `hstack([a, b])` | `concat([a, b], axis=1)`, with columns of one name renamed first |
| `join(a, b, keys="name", join_type="left")` | `a.merge(b, on="name", how="left")` |
| `join(a, b, keys_left="id", keys_right="key")` | `a.merge(b, left_on="id", right_on="key")` |
| `setdiff(a, b, keys="name")` | `a.merge(b[["name"]], on="name", how="left_anti")`, in the order of `a`, and then `.drop_duplicates(subset="name")` when a name repeats |
| `unique(t, keys="name")` | `t.drop_duplicates(subset="name")` |

## Missing values

A column may hold missing values when its field says so, `count: i64 | None`. No other column can,
so a program never meets a mask it did not expect. A quantity that is missing is NaN.

| AstroPy | Baryon |
| --- | --- |
| `Table(..., masked=True)`, `MaskedColumn(a, mask=...)` | `Array([1, None, 3])` for a column of its own type |
| `t["a"].mask` | `t.a.isna()`, for a quantity too |
| `t["a"].mask[0] = True` | `t.a[0] = None` |
| `t["a"].filled(99)`, `t.filled(99)` | `t.a.fillna(99)`, `t.fillna({"a": 99})` |
| Dropping the rows with a masked value | `t.dropna()` |

## Times, positions and quantities in columns

`Time`, `SkyCoord` and quantity columns, AstroPy's "mixin" columns, are fields of the struct,
`seen: Time`, `place: SkyCoord` and `speed: Quantity[u.km / u.s]`. `t.seen.mjd`,
`t.place.galactic`, `t.speed.to(u.m / u.s)`, `t[t.seen > start]` and `t.sort_values("seen")` work as
in AstroPy ([times](../reference/astrobaryon-table.md#columns-of-times),
[positions](../reference/astrobaryon-table.md#columns-of-positions)).

## What is not here, and why

- **Indexing by a key**, `t.add_index("a")` and `t.loc[2]`: a frame numbers its rows and has no
  other index ([decision 0045](../decisions/0045-dataframe.md)). `t[t.a == 2]` finds the rows, in
  one pass over the column, and `merge` finds many keys at once.
- **Assigning a whole row**, `t[1] = row`, and adding a column in place: a row is a new struct when it
  is read, and a table's columns are its type.
- **Columns with several values in each row**, structured columns, and columns of any Python object:
  a column holds numbers, `bool`, text, times or positions.
- **A format, a description and `meta` on a table**: [`Table.info`](../reference/astrobaryon-table.md)
  reads a file's. Round with `t.round(2)`, or write one column's text with an f-string.
- **`pprint`'s other arguments** and hidden columns: choose the columns first, `t[["a", "b"]]`.
- **Joins by distance**, `join(..., join_funcs=...)`: match positions with
  [`match_to_catalog_sky`](../reference/sky-matching.md), then `take` the rows it names.
- **Groups filtered by a function**, `groups.filter(f)`: work out a number for each group with `agg`,
  choose the groups by it, and `merge` them back.
- **Subclasses of `Table`**, copies by reference and `masked=` tables: a struct names the columns, and
  a table owns them.

From AstroPy's guide to units, `u.Quantity(value, unit)`, `u.imperial` and `def_unit` inside a
function are written the same. [Units](../reference/astrobaryon-units.md) says what works.
