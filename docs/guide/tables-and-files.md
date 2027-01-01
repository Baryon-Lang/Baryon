# Tables and files

This page is for whoever has a file and wants a table. Six short programs read one, change it and
write it back: a list of sales, an export with other commas, a file that does not name its columns,
a folder of logs, Parquet, and the files of the sciences. Each makes its own input first, so it runs
as it is; yours starts at the line that reads. [Data, files and plots](data-files-and-plots.md)
shows the libraries behind them, and [A worked analysis with DataFrame](dataframes.md) one longer
job.

| You have | You write |
| --- | --- |
| A CSV file | `DataFrame.read_csv(path)`, `df.to_csv(path)` |
| A CSV file that does not name its columns | `csv.reader(file)`, then `DataFrame(rows)`; for numbers alone `Array.loadtxt(path, delimiter=",")` |
| A Parquet file | `DataFrame.read_parquet(path)`, `df.to_parquet(path)` |
| A table in a FITS file | `fits.getdata(path, 1)`, `fits.writeto(path, df)` |
| Arrays in an HDF5 or NetCDF file | `h5by.File(path)`, `Dataset(path)`, then `DataFrame({"name": array})` |

One rule holds for every one of them: **you write down the columns you want.** A small `class` names
each column and its type, and `sales: DataFrame[Sale]` says that this table has them. The program is
compiled before it sees the file, so it cannot ask the file. Columns you do not name are skipped,
and a file that does not fit raises an error that names the column and the row.

## Sales by month

File `sales/main.byn`:

```python
from datetime import datetime


class Sale(Struct):
    when: datetime
    shop: str
    amount: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    with open("sales.csv", "w") as file:
        file.write("shop,when,amount\n")
        file.write("North,2026-01-03 09:15,12.5\n")
        file.write("South,2026-01-20 14:30,\n")
        file.write("North,2026-02-01 10:00,7.0\n")
        file.write("South,2026-02-11 16:45,30.25\n")

    sales: DataFrame[Sale] = DataFrame.read_csv("sales.csv")
    print(sales)
    print(sales[sales.when >= datetime(2026, 2, 1)])

    dated = sales.assign(month=sales.when.dt.strftime("%Y-%m"))
    months = dated.groupby("month").agg(
        sales=("amount", "size"),
        known=("amount", "count"),
        total=("amount", "sum"),
    )
    print(months)
    months.to_csv("months.csv")
```

```text
$ baryon run sales
                 when   shop  amount
0 2026-01-03 09:15:00  North    12.5
1 2026-01-20 14:30:00  South    <NA>
2 2026-02-01 10:00:00  North     7.0
3 2026-02-11 16:45:00  South   30.25
                 when   shop  amount
0 2026-02-01 10:00:00  North     7.0
1 2026-02-11 16:45:00  South   30.25
     month  sales  known  total
0  2026-01      2      1  12.50
1  2026-02      2      2  37.25
```

- `amount: f64 | None` says that an amount may be missing. An empty cell is then `None`, printed as
  `<NA>`, and `sum` passes over it. `size` counts the rows, `count` the amounts that are there.
- `when: datetime` reads dates written year first, with or without a time. A row is chosen by
  comparing the column with a date.
- `.dt` stands before a part of each date. `strftime("%Y-%m")` gives the year and the month as text,
  which is what to group by; `.dt.month` alone would put the Januaries of two years together.
- `assign` takes over the table it is called on. Write `sales.copy().assign(...)` when you need
  `sales` afterwards.

[Columns of dates](../reference/dataframes.md#columns-of-dates) has the rest.

## An export with other commas

Much of the world writes `1.250,50` and puts the day first, and headings hold spaces:

File `export/main.byn`:

```python
from datetime import datetime


class Line(Struct):
    day: str
    price: f64


def main() -> Raises[None, OSError | ValueError]:
    with open("export.csv", "w") as file:
        file.write("Trade day;Price (EUR)\n15.01.2026;1.250,50\n03.02.2026;980,25\n")

    lines: DataFrame[Line] = DataFrame.read_csv(
        "export.csv",
        sep=";",
        decimal=",",
        thousands=".",
        columns={"day": "Trade day", "price": "Price (EUR)"},
    )
    trades = lines.assign(day=[datetime.strptime(day, "%d.%m.%Y") for day in lines.day])
    print(trades)
    print((trades.day.max() - trades.day.min()).days, "days")
```

```text
$ baryon run export
         day    price
0 2026-01-15  1250.50
1 2026-02-03   980.25
19 days
```

Three keywords say what the characters mean, and `columns=` which heading belongs to which field. A
date that does not start with the year is read as text and then turned into a date by `strptime`,
whose letters say how it is written: `%d.%m.%Y` here, `%m/%d/%Y` for `01/15/2026`.
[CSV files](../reference/csv-files.md#keywords) lists every keyword.

## No headings, and dates that are missing

`read_csv` finds the columns by the first line of the file. When there is no such line, `csv.reader`
gives the cells of each row as text, and a list of structs makes a table:

File `members/main.byn`:

```python
import csv
from datetime import datetime


class Member(Struct):
    name: str
    left: str | None


def main() -> Raises[None, OSError | ValueError]:
    with open("members.csv", "w") as file:
        file.write("Ada,2026-01-02\nBo,\nCy,2026-03-09\n")

    # No line of the file names its columns, so the program puts the rows together itself.
    rows: list[Member] = []
    with open("members.csv", newline="") as file:
        for row in csv.reader(file):
            left: str | None = None if row[1] == "" else row[1].copy()
            rows.append(Member(row[0].copy(), left))
    members = DataFrame(rows)
    print(members)

    # A date that may be missing stays text until the rows without one are gone.
    gone = members.dropna()
    print(gone.assign(left=[datetime.fromisoformat(day) for day in gone.left]))
```

```text
$ baryon run members
  name        left
0  Ada  2026-01-02
1   Bo        <NA>
2   Cy  2026-03-09
  name       left
0  Ada 2026-01-02
1   Cy 2026-03-09
```

- `row[0].copy()` is there because the row is gone at the next turn of the loop, and the table keeps
  its own text.
- A column cannot hold `datetime | None` yet. Keep such a date as `str | None`, and turn it into a
  date once the rows without one are left out.

A file without headings that holds only numbers is shorter to read:
`table: Array[f64, 2] = Array.loadtxt("numbers.csv", delimiter=",")`.

## Many files, one table

File `logs/main.byn`:

```python
from pathlib import Path


class Reading(Struct):
    hour: i64
    temperature: f64


class DayReading(Struct):
    hour: i64
    temperature: f64
    day: str


def main() -> Raises[None, OSError | ValueError]:
    logs = Path("logs")
    logs.mkdir(exist_ok=True)
    for day in range(1, 4):
        with open(logs / f"day{day}.csv", "w") as file:
            file.write(f"hour,temperature\n0,{day}.5\n12,{day + 10}.5\n")

    parts: list[DataFrame[DayReading]] = []
    for path in sorted(logs.glob("*.csv")):
        one: DataFrame[Reading] = DataFrame.read_csv(str(path))
        parts.append(one.assign(day=path.stem))
    readings = concat(parts)
    print(readings)
    print(readings.groupby("day").agg(warmest=("temperature", "max")))
```

```text
$ baryon run logs
   hour  temperature   day
0     0          1.5  day1
1    12         11.5  day1
2     0          2.5  day2
3    12         12.5  day2
4     0          3.5  day3
5    12         13.5  day3
    day  warmest
0  day1     11.5
1  day2     12.5
2  day3     13.5
```

- `concat` takes a list of tables with the same columns. Collect them first and join them once: each
  call copies all the rows.
- `path.stem` is the file's name without its folder and its ending, so each row remembers where it
  came from. The table has one more column then, and its own class, `DayReading`.
- `open` takes a `Path`. `read_csv` and the other readers of tables take text, so write `str(path)`.

## Parquet, and dates in it

Parquet keeps numbers as numbers, compressed, column by column. The file is smaller than a CSV file
and quicker to read, and pandas, Spark and Polars all know it. It holds dates too, but Baryon gives
them as counts for now and does not write them, so a program converts them:

File `orders/main.byn`:

```python
from datetime import datetime, timedelta


class Order(Struct):
    symbol: str
    at: datetime


class StoredOrder(Struct):
    symbol: str
    at: i64


def main() -> Raises[None, OSError | ValueError]:
    start = datetime(1970, 1, 1)
    step = timedelta(microseconds=1)
    orders: DataFrame[Order] = DataFrame([
        Order("AAPL", datetime(2026, 1, 2, 9, 30)),
        Order("MSFT", datetime(2026, 1, 2, 9, 31, 15)),
    ])

    # Written: each moment as a count of microseconds since 1970.
    counts = [(at - start) // step for at in orders.at]
    orders.assign(at=counts).to_parquet("orders.parquet")

    # Read back: the start, and that many microseconds.
    stored: DataFrame[StoredOrder] = DataFrame.read_parquet("orders.parquet")
    print(stored)
    print(stored.assign(at=[start + timedelta(microseconds=int(n)) for n in stored.at]))
```

```text
$ baryon run orders
  symbol                at
0   AAPL  1767346200000000
1   MSFT  1767346275000000
  symbol                  at
0   AAPL 2026-01-02 09:30:00
1   MSFT 2026-01-02 09:31:15
```

A date without a time comes as days, in a field `i32`: `start + timedelta(days=int(n))`. A moment
comes as the file's own count, in a field `i64`: microseconds from Polars and from pandas 3, often
nanoseconds from older files, for which `n // 1000` microseconds is right.
[Parquet files](../reference/parquet-files.md#dates-and-moments) says how to tell them apart.

## FITS and HDF5

File `science/main.byn`:

```python
import fits
import h5by


class Star(Struct):
    name: str
    magnitude: f64
    distance: f64


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    # A FITS table is read into a frame and written from one.
    stars: DataFrame[Star] = DataFrame({
        "name": ["Vega", "Rigel", "Sirius"],
        "magnitude": [0.03, 0.13, -1.46],
        "distance": [7.68, 264.0, 2.64],
    })
    fits.writeto("stars.fits", stars, overwrite=True)
    near: DataFrame[Star] = fits.getdata("stars.fits", 1)
    print(near[near.distance < 10.0].sort_values("magnitude"))

    # An HDF5 file holds arrays by name: a column is one, and arrays make a frame.
    with h5by.File("stars.h5", "w") as file:
        file.create_dataset("stars/magnitude", data=near.magnitude)
        file.create_dataset("stars/distance", data=near.distance)
        file["stars/distance"].attrs["units"] = "pc"
    with h5by.File("stars.h5", "r") as file:
        magnitude: Array[f64, 1] = file["stars/magnitude"][...]
        distance: Array[f64, 1] = file["stars/distance"][...]
        units: str = file["stars/distance"].attrs["units"]
        print(DataFrame({"magnitude": magnitude, "distance": distance}).describe(), units)
```

```text
$ baryon run science
     name  magnitude  distance
0  Sirius      -1.46      2.64
1    Vega       0.03      7.68
  statistic  magnitude    distance
0     count   3.000000    3.000000
1      mean  -0.433333   91.440000
2       std   0.890524  149.462589
3       min  -1.460000    2.640000
4       25%  -0.715000    5.160000
5       50%   0.030000    7.680000
6       75%   0.080000  135.840000
7       max   0.130000  264.000000 pc
```

- A FITS file holds a picture or a table in each of its parts. `fits.info("stars.fits")` lists them;
  the first table is usually part 1.
- An HDF5 file is like a folder of arrays. `file.keys()` lists what is in it. Each array has the
  type you give it, as `magnitude: Array[f64, 1]` does here.
- For columns with units, times or places in the sky, read
  [Tables with units](../reference/astrobaryon-table.md): `Table.read` takes the units from the
  file.

NetCDF works the same way, through `Dataset`; [Data, files and
plots](data-files-and-plots.md#3-climate-simulation-and-astronomy-files) has a program.

## When something goes wrong

| The message | What it means |
| --- | --- |
| `the header has no column 'price'; it has ...` | The field's name is not a heading. Give the heading in `columns=`, or another `sep=` when the whole line is shown as one name |
| `the cell is empty, and the column's type has no None` | Write the field as `T \| None`, or read the column as text |
| `` `sales` was moved `` | `assign`, `drop` or `concat` took the table over. Call it on `sales.copy()`, or go on with the new table |
| `` can fail with `OSError`, which is not handled here `` | A file may be missing. Add the errors the compiler names to `Raises[...]` |
| `` `main` can fail with `OSError` and `ValueError`, which it neither handles nor declares `` | The same for several lines at once. Copy the first line that the note shows |

## Where to go next

- [DataFrames](../reference/dataframes.md) and [Sorting, grouping and
  joining](../reference/dataframe-operations.md) list what a table can do.
- [Data files](../reference/data-files.md) starts with one table of every format, with what is read
  and what is written.
- [Plots](data-files-and-plots.md#4-plots) draws the columns.
