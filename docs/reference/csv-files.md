# CSV files

[What works and what is coming](status.md#data-files) says which parts of this chapter the compiler
builds into programs yet.

A CSV file (comma-separated values) is a table as text: one row on each line, the cells split
by commas, and the first line naming the columns. Spreadsheets, databases and instruments all
write it. `DataFrame.read_csv(path)` reads one into a [`DataFrame`](dataframes.md) and
`df.to_csv(path)` writes a frame as one, with the names pandas has
([decision 0045](../decisions/0045-dataframe.md), roadmap 3.14.4).
A table of numbers alone, with no header, is read into an `Array` with
[`Array.loadtxt`](data-files.md#text-tables). Python's `csv` module, which gives each row as
text, is [below](#rows-as-text-the-csv-module).

## Reading a file

With `trades.csv` holding

```text
symbol,price,volume,venue
AAPL,189.5,100,XNAS
MSFT,,250,XNAS
"BRK,B",171.0,50,XNYS
```

this program reads three of its columns:

```python
class Trade(Struct):
    symbol: str
    price: f64 | None
    volume: i64


def main() -> Raises[None, OSError | ValueError]:
    trades: DataFrame[Trade] = DataFrame.read_csv("trades.csv")
    print(trades)
    print(trades.price.mean(), trades.volume.sum())
    priced = trades.dropna()
    print((priced.price * priced.volume).sum())
```

```text
  symbol  price  volume
0   AAPL  189.5     100
1   MSFT   <NA>     250
2  BRK,B  171.0      50
180.25 400
27500.0
```

- **The schema comes from the program.** A compiled program cannot learn a file's columns
  when it runs, so the frame's type is written down: a struct with one field for each column
  wanted, and an annotation, a parameter or a return type that names `DataFrame[Trade]`.
  Without one, `DataFrame.read_csv(path)` is a compile error that says so.
  `Array.loadtxt` takes its rank from the context the same way.
- **Columns are matched by name.** Each field is read from the column whose header is the
  field's name, wherever it stands in the file. A column the schema does not name, `venue`
  above, is skipped. When a name is in the header twice, the first column is read.
- **A field's type says how its cells are read.** The reader has the floats `f64` and `f32`,
  every whole number type from `i8` to `u64`, `bool` and `str`, and each of them with
  `| None`. It also has [`datetime`](dataframes.md#columns-of-dates), without `| None` yet.

  | Field | A cell holds |
  | --- | --- |
  | `f64` | a number as Python's `float` reads it, `1.5`, `2.5e3`, `inf`, `-inf` or `nan`, with spaces around it allowed |
  | `f32` | the same, rounded to the nearest `f32` |
  | `i64` | a whole number with an optional sign, `100`, `-3` or `+4`, with spaces around it allowed |
  | `i8`, `i16`, `i32`, `u8`, `u16`, `u32`, `u64` | the same, within the type's range: `-128` to `127` for an `i8`, `0` to `18446744073709551615` for a `u64` |
  | `bool` | `True` or `False`, in that case, all lower case or all upper case |
  | `str` | any text, kept as it is |
  | `datetime` | a date as `datetime.fromisoformat` reads it, `2026-01-15`, `2026-01-15 14:00:30.25` or `2026-01-15T14:00Z`, with spaces around it allowed |

- **An empty cell is `None`** in a column whose field is a `T | None`, a
  [missing value](missing-values-in-frames.md). In a column of `f64` it is NaN, as pandas
  reads it. In a column of `str` it is the empty text. In a column of whole numbers or of
  `bool` it is an error, since those have no value for it.
  A row that ends before its last column has empty cells there.

The file is read as pandas reads one with its defaults:

- Cells are split by commas. A cell in double quotes may hold commas and line ends, and a
  double quote written twice, `""`, is one double quote. The quotes are not part of the text.
  A quote never closed before the end of the file raises `ValueError` with pandas' words and
  row, the record's line counted from 0 with blank lines in: `data.csv: EOF inside string
  starting at row 2`.
- A line ends with `"\n"`, `"\r\n"` or `"\r"`. A blank line is skipped, and so is a line of
  only spaces and tabs, unless one of them is the separator: with `sep="\t"` a line of tabs
  is a row of empty cells, as in pandas.
- The file is UTF-8. A byte-order mark at its start is skipped.

## Writing a file

`df.to_csv(path)` writes a frame as a CSV file and gives nothing back. A file that is there
already is replaced.

```python
def main() -> Raises[None, OSError]:
    trades = DataFrame({
        "symbol": Array(["AAPL", "MSFT", "BRK,B"]),
        "price": Array([189.5, None, 171.0]),
        "volume": Array([100, 250, 50]),
    })
    trades.to_csv("trades.csv")
```

```text
symbol,price,volume
AAPL,189.5,100
MSFT,,250
"BRK,B",171.0,50
```

The bytes are the ones `pandas.DataFrame.to_csv(path, index=False)` writes for the same
columns. A frame has no row index ([decision 0045](../decisions/0045-dataframe.md)), so no
index column is written.

- **The first line names the columns**, in the frame's order, and each row follows on a line
  of its own, ended by `"\n"`. A frame of no rows writes the header alone.
- **A cell is written as `print` writes the value.** An `f64` is the shortest text that reads
  back as the same number, `189.5`, `100.0` or `1e-07`. A whole number of any width is its
  digits, and a `bool` is `True` or `False`.
- **`None` and NaN are empty cells.** `read_csv` reads the empty cell back as `None` into a
  column that may hold it and as NaN into a column of `f64`.
- **Text is quoted only where it must be**: a cell that holds a comma, a double quote or a
  line end goes in double quotes, with each double quote inside written twice. A column's
  name is quoted the same way.
- **A frame of one column writes an empty cell as `""`**, since a blank line is skipped when
  the file is read.

The writer has columns of `f64` and `f32`, of every whole number type, of `bool` and of
`str`, and each of them with `| None`. A column of another type, such as complex numbers, is
a compile error that names it.

A column of `datetime` is written as `print` shows it: every row as `2026-01-15`, or with the time
when one of them is not midnight. A column of `timedelta` is not written: divide it by a unit,
`df.assign(hours=df.gap / timedelta(hours=1))`.

An `f32` is written as NumPy writes one, which is what pandas writes: the fewest digits that
read back as the same `f32`, in scientific form from a million up, `1.2345675e+06`, where
`print` keeps `1234567.5`.

Two values do not come back as they were when the file is read again. An empty text in a
column of `str | None` is written as an empty cell, which reads back as `None`. NaN in a
column of `f64 | None` is written as an empty cell too, which reads back as `None`.

## Keywords

Both functions take the path first. These keywords are built so far:

| Keyword | Of | Meaning | Default |
| --- | --- | --- | --- |
| `sep=` | both | The character between the cells of a row | `","` |
| `na_values=` | `read_csv` | More cells to read as missing: a `str` or a `list[str]` | none |
| `skiprows=` | `read_csv` | How many lines to pass over before the header: an `int` | `0` |
| `nrows=` | `read_csv` | How many rows to read at most: an `int` | every row |
| `comment=` | `read_csv` | The character that starts a comment, which runs to the end of its line | none |
| `thousands=` | `read_csv` | The character between the thousands of a number, as in `1,234` | none |
| `decimal=` | `read_csv` | The decimal mark of a number | `"."` |
| `columns=` | `read_csv` | The file's name for a field: a dict, `{"date": "date.utc"}` | each field's own name |
| `na_rep=` | `to_csv` | The text written for a missing value: a `str` | `""` |
| `header=` | `to_csv` | Whether the header row is written: a `bool` | `True` |
| `columns=` | `to_csv` | The columns to write, in this order: a list of names, written out | every column |
| `index=False` | `to_csv` | Nothing: a frame has no index to write. `index=True` is a compile error | `False` |

```python
def main() -> Raises[None, OSError | ValueError]:
    trades: DataFrame[Trade] = DataFrame.read_csv("trades.txt", sep=";", na_values=["NA", "-999"])
    trades.to_csv("trades.tsv", sep="\t", na_rep="NA")
    trades.to_csv("prices.csv", columns=["price", "symbol"], header=False)
```

- **`sep` is one character, written out.** It is a string literal of one ASCII character,
  such as `";"`, `"|"` or `"\t"`, a tab. A variable, a text of several characters, a quote
  and a backslash are compile errors. pandas also takes a text of several characters, which
  it reads as a pattern.
- **Quotes follow the separator.** A cell is quoted when it is read with the separator
  inside it, and `to_csv` quotes a cell that holds the separator, a quote or a line end. So
  a comma is plain text in a file split by `;`, and the file is the one pandas writes with
  the same `sep`.
- **The wrong separator is an error when the file is read.** A file split by `;` read with
  no `sep` has one column, whose name is the whole first line, so the first field has no
  column and `read_csv` raises `ValueError`.
- **`na_values` adds spellings of a missing cell.** Only an empty cell is missing without
  it. A cell that is exactly one of the texts given, in quotes or not, is read as an empty
  cell is read in its column: `None` where the field has `| None`, NaN in a column of
  floats, empty text in a column of `str`, and a `ValueError` in a column of whole numbers
  or `bool`s with no `None`. The value is any `str` or `list[str]`, so a program can work
  the list out.
- **The text is compared, not the number yet.** `na_values=["-999"]` leaves a cell written
  `-999.0` or ` -999` as it is, where pandas reads a column of numbers by value and takes
  both as missing. Until numbers are matched by value, give each spelling the file uses:
  `na_values=["-999", "-999.0"]`. pandas also takes a dict that names spellings for each
  column, which is a compile error here.
- **`na_rep` is written for every missing value**: a `None` of any column and a NaN of a
  column of floats, as in pandas. It is quoted as any text is, when it holds the separator,
  a quote or a line end. An empty text in a column of `str | None` is not missing and stays
  an empty cell.

- **`skiprows` counts lines from the top of the file.** The header is the first line that
  is not blank after them. Every line counts, a blank one too, and a quoted cell that
  holds a line end does not end its line, as in pandas. A quote inside a cell, as in
  `24" monitor`, is a character like any other. A negative count skips nothing.
  pandas also takes a list of line numbers and a function, which are compile errors here.
- **`nrows` stops the reading.** At most that many rows after the header are read, and the
  rest of the file is not looked at, so a row that would be an error there is none. `0`
  gives a frame of no rows, a count past the end reads what there is, and a negative one
  raises `ValueError`. Reading the first rows of a large file still loads the whole file
  into memory first.

- **`columns` of `read_csv` names a column whose name cannot be a field's.** A field is a
  Baryon name, so a column headed `date.utc`, `B-V` or `Total (kg)` needs one of its own:
  `columns={"date": "date.utc"}` reads the column `date.utc` into the field `date`. Each key
  is a field of the struct, written out; each value is any `str`, so a program can work a
  file's name out. A field that is not in the dict is read from the column of its own name.
  `Table.read` of [AstroPy's tables](astrobaryon-table.md) takes the same `columns=`. pandas has no such
  argument: there a program reads the file, then calls `rename`.

```python
class Reading(Struct):
    city: str
    date: str
    value: f64


def main() -> Raises[None, OSError | ValueError]:
    air: DataFrame[Reading] = DataFrame.read_csv("air.csv", columns={"date": "date.utc"})
    print(air.head())
```

- **`header=False` writes the rows alone.** `header` is any `bool`. pandas also takes a list
  of other names to write as the header, which is a compile error here; `rename` the
  columns first. `header=` of `read_csv`, for a file with no header row, is not built.
- **`columns` names the columns to write, in order.** It is a list of string literals, each
  a column of the frame and none twice, since the file's columns are settled when the
  program is compiled. A list the program works out, one name with no list and an empty
  list are compile errors. pandas writes a column named twice two times.

Any other keyword is a compile error that names it, never ignored. `usecols=`, `index=`,
and `header=` and `names=` of `read_csv` are among them, by the chief designer's choice:
the schema chooses the columns read, and a frame has no index to write.

### Comments and the marks of numbers

Instruments write notes into their files, and much of the world writes 18437.5 as `18.437,50`.
With `sales.csv` holding

```text
# exported 2026-12-01
shop;units;income
Köln;1.250;18.437,50
Jena;980;12.004,25  # estimated
Ulm;1.004;
```

three keywords say what the file's characters mean:

```python
class Sale(Struct):
    shop: str
    units: i64
    income: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    sales: DataFrame[Sale] = DataFrame.read_csv(
        "sales.csv", sep=";", comment="#", thousands=".", decimal=","
    )
    print(sales)
    print(sales.income.sum())
```

```text
   shop  units    income
0  Köln   1250   18437.5
1  Jena    980  12004.25
2   Ulm   1004      <NA>
30441.75
```

- **`comment` ends a line.** Everything from the character to the end of its line is left out. A
  line that holds nothing else is skipped as a blank one is, before the header too. The character
  is text inside a cell in quotes, and right after a closing quote, `"a"#b`, as in pandas.
  `skiprows` counts lines before any comment is taken out.
- **`thousands` and `decimal` are for columns of numbers.** A column of `str` keeps its cells as
  the file has them.
- **A separator stands between two digits, before the decimal mark.** `1,,2`, `1,234,` and
  `0.123,4` with `thousands=","` raise `ValueError` with the cell as the file has it, and so does
  `1.5` with `decimal=","` alone. How many digits stand between two separators is not checked, as
  in pandas: `1,2,3` is 123.
- **Each is one mark of punctuation, written out**, or a space for `thousands`. A quote, a
  backslash, a sign, a letter and a digit are compile errors. So are two of the three that are the
  same character, and a `comment` that is also the `sep`. A file that writes `1.234` for a
  thousand therefore needs `decimal=","` beside `thousands="."`.

## Errors

`DataFrame.read_csv` can fail in two ways, and the function that calls it handles both or
lists them in its `Raises`, as with any [error](errors.md). `to_csv` can fail with `OSError`
alone, when the file cannot be made or written.

- `OSError` when the file cannot be opened or read.
- `ValueError` when the file does not fit the schema. Its `message` names the file, or the
  column and the data row, counting the first row after the header as 1:

  | The file | `message` |
  | --- | --- |
  | has no column a field names | `trades.csv: the header has no column 'volume'; it has symbol, price` |
  | holds a cell that is not a value of its field's type | `column 'volume', row 2: could not read '1e3' as i64` |
  | holds a word that pandas reads as missing, such as `NA` or `null` | ``column 'volume', row 2: could not read 'NA' as i64; `na_values=["NA"]` reads it as missing`` |
  | holds a number outside the range of its field's type | `column 'lots', row 2: could not read '70000' as i16` |
  | has an empty cell where the field has no `None` | `column 'volume', row 2: the cell is empty, and the column's type has no None` |
  | has a row with more cells than the header | `trades.csv: expected 4 fields in row 2, saw 5` |
  | is empty | `trades.csv: no columns to read, the file is empty` |
  | has `skiprows` lines or fewer | `trades.csv: no columns to read after skipping 9 lines` |
  | is read with a negative `nrows` | `trades.csv: nrows is -1, and it cannot be less than 0` |
  | is not UTF-8 | the message `decode` gives for the bytes |

## Cost

A large file is not held in memory but read in pieces, once, on every core. The cells of a column of
text, `str` or `str | None`, of a column of numbers without `None`, `u64` aside, and of a column of
dates become the column's values as they are found, for all such columns at once. The dates must be
written `2026-12-24`, `2026-12-24 05:06:07` or `2026-12-24T05:06:07`, with a part of a second or
not. A file whose first row has one in another form, such as one with a distance from UTC, has them
read with the cells of the other columns. Those, such as `bool` and numbers that may be `None`, are
kept as text until the whole file is read, with 16 bytes more for each cell. A file is read in
pieces when it has

- 4 MiB or more, and its named columns are all of the first kind;
- 32 MiB or more, and at least one named column is of the first kind.

Columns that the schema does not name cost no memory. On a machine with 4 cores, with the file in
the system's cache and pandas 3.1.2, which reads on every core too, beside it:

| Catalogue | `read_csv` | pandas |
| --- | --- | --- |
| 10 million rows of an `i64`, two `f64`, an `f32` and an `i32`, 433 MB | 0.32 s, 0.77 GB | 0.40 s, 1.3 GB |
| the same with a name in each row, 542 MB | 0.44 s, 1.1 GB | 0.43 s, 1.6 GB |
| 100 million rows without names, 4.4 GB | 3.7 s, 7.7 GB | 4.5 s, 12.2 GB |

What the cells hold decides which of the two is faster. In seconds, on 4 cores and on one of them:

| File | `read_csv` | pandas |
| --- | --- | --- |
| 10 million rows of an `i64` and two `f64` of up to 17 digits, 424 MB | 0.22, 0.79 | 0.21, 0.76 |
| 10 million rows of numbers of a few digits | 0.17, 0.53 | 0.24, 0.77 |
| a million orders of eight columns, three of them of `str`, 50 MB | 0.05, 0.16 | 0.05, 0.16 |
| 2.5 million rows, two of the four columns of `str` | 0.07, 0.23 | 0.07, 0.20 |
| 2.5 million rows with quotes around the cells | 0.05, 0.19 | 0.09, 0.29 |
| 2.5 million rows of numbers with empty cells, read as `nan` | 0.05, 0.15 | 0.06, 0.24 |
| 2.5 million rows with a column of dates | 0.08, 0.16 | 0.18, 0.18 |

Smaller files are held in memory until their columns are built, and so is a large one read with
`nrows=`, `na_values=`, `comment=`, `thousands=` or `decimal=`, one whose named columns are all of
the second kind, and one with an error. That takes 8 bytes for each cell of a column of the first
kind and 16 for each cell of one of the second, beside the file and the columns. The columns
`read_csv` gives are as large as the same columns built any other way.

A file of 128 KiB or more is read on every core, as a [`prange`](parallel-loops.md) loop runs, and
gives the same frame or the same error, naming the same row, as one read in order. For a file that
is held in memory, two things keep part of the work on one core:

- a file with a double quote written twice inside a quoted field, `"a ""b"" c"`, or with many
  quotes inside unquoted ones, `24" monitor`, has its rows found there, and so has one read with
  `nrows=`;
- a file that is not all ASCII is checked to be UTF-8 there.

`comment=` costs one more pass over the file, on one core. `thousands=` and `decimal=` copy the
cells of each column of numbers, on every core. A file of a million rows with all three takes
0.12 s on the same 4 cores and 0.24 s on one of them, where pandas takes 0.16 s. A file read
without them costs what it did before they were there.

`to_csv` makes the cells and the lines of 65,536 rows at a time, on every core, and writes them
before the next rows, so a large table needs little memory beside its own. A table of up to 4,096
rows is written on one core. A million rows of an `i64` and two `f64` take 0.19 s on 4 cores and
0.29 s on one of them, where pandas 3.1.2 takes 2.4 s, and the million orders of eight columns 0.45
s and 0.77 s, where pandas takes 2.2 s.

## Differences from pandas

- **The types are given, never guessed.** pandas reads every column and guesses each type
  from its cells. Here the schema says which columns are read and what each holds, so a file
  that does not fit is an error when it is read, not a column of another type later.
- **Only an empty cell is missing.** pandas also reads `NA`, `NaN`, `null`, `None` and a
  dozen spellings more as missing. Here they are text in a column of `str`, `nan` and `NaN`
  are the number in a column of `f64`, and anything else is an error, unless
  [`na_values=`](#keywords) names them.
- **A column of `str` keeps an empty cell as empty text.** pandas gives it NaN. Declare the
  field `str | None` to get `None`, as pandas's missing value is read here.
- **An `i64` cell is a whole number.** pandas reads `1.0` into an `int64` column; here it is
  an error, as is a `bool` cell written `1`, `0`, `yes` or `no`.
- **Dates need no `parse_dates=`.** The field's type, `datetime`, says that a column holds them, and
  the reader takes ISO 8601 dates only. Read any other form, such as `01/15/2026`, as `str` and
  convert each with [`datetime.strptime`](datetime.md).
- **A number too large for its column is an error.** Given `dtype="int16"`, pandas reads
  `70000` as 4464, the low 16 bits. Here it is a `ValueError` that names the cell.
- **The schema chooses the columns.** pandas has `usecols=` for reading some of them. Here a
  column the schema does not name is skipped, and one it names that the file lacks is an
  error.
- **A comment may have spaces before it.** A line such as `  # note` is skipped with
  `comment="#"`. pandas makes a row of it, whose first cell is the spaces.
- **A thousands separator has a digit on each side.** pandas reads `1,,2` and `1,234,` into a
  column of whole numbers as 12 and 1234. Here both are errors.
- **Some keywords only**, listed under [Keywords](#keywords). `header=` and `names=` of
  `read_csv`, `usecols=` and the rest are compile errors that name the keyword, never
  ignored. The same holds for `to_csv`: `float_format=` and the rest.
- **`to_csv` writes no index column.** pandas writes its row index as a first column unless
  `index=False` is given. A frame has no index here, so the file is the one pandas writes
  with `index=False`, which may be written here too.
- **`to_csv` needs a path.** In pandas, `df.to_csv()` with no path gives the text back.

## Coming

- The keywords of `pandas.read_csv` and of `to_csv` other than those under
  [Keywords](#keywords) (roadmap 3.14.4.2).
- Columns of complex numbers.

## Rows as text: the `csv` module

`import csv` gives the readers and writers of Python's module of the same name (roadmap 1.7.93), for
a program that wants the cells as they stand, or a file whose rows have no fixed columns. Where the
columns have types, `DataFrame.read_csv` is shorter and far faster.

```python
import csv


def main() -> Raises[None, OSError | ValueError | StopIteration]:
    with open("trades.csv") as f:
        rows = csv.reader(f)
        header = next(rows)
        print(header)
        for row in rows:
            print(row[0], float(row[1]) if row[1] != "" else 0.0)

    with open("trades.csv") as f:
        for trade in csv.DictReader(f):
            print(trade["symbol"], trade["venue"])
```

| Call | Gives on each pass |
| --- | --- |
| `csv.reader(f)` | The next row as a `list[str]`; a blank line is a row with no cells |
| `csv.DictReader(f)` | The next row that is not blank as a `dict[str, str]`, whose keys are the first row's cells |
| `csv.DictReader(f, fieldnames=["a", "b"])` | The same with the keys given, so the first row is a row like the others |

- `f` is an open file or a `list[str]` with one line in each item. The keywords are `delimiter=","`
  and `quotechar='"'`, one character each, and `skipinitialspace=False`. For tabs, write
  `delimiter="\t"`, and for columns lined up with spaces,
  `delimiter=" ", skipinitialspace=True`.
- Quotes are read as Python reads them. A cell in quotes may hold the delimiter, a line end, and a
  quote written twice; a quote inside a bare cell is a character like any other.
- Line ends are read as `"\n"`, inside quotes too. To keep those of a quoted cell as they are, open
  the file with `newline=""`, as Python programs do.
- `csv.reader` gives a `csv.Reader`, and `csv.writer` below a `csv.Writer`. A function that reads
  or writes with one takes it as `rows: InOut[csv.Reader]`, since each row moves it on. A reader is
  an [iterator](syntax.md#iterators): a `for` loop, a comprehension such
  as `rows = [row for row in csv.reader(f)]`, and `next(rows)` take its rows. `reader.line_num`
  counts the lines read so far, and `DictReader(f).fieldnames` holds the names.

**Cost.** The rest of the file is read into memory when the reader is made. Then each row costs one
`split` of its line, or a few when it has quotes. A file of a million rows and 44 MB takes about as
long as Python's reader takes, half a second.

**Differences from Python.**

- The file is read when the reader is made, not row by row, so `f` is at its end afterwards and the
  reader may be used after the `with` block. An error in reading is an `OSError` of the call.
- A `DictReader` row with fewer cells than names has no entry for the names left over, where Python
  stores `None`: `row.get(name)` is `None` in both, and `row[name]` panics here. The cells after the
  last name are left out, where Python keeps them under the key `None`.
- `DictReader` of an empty file has no names, `[]`, where Python has `None`.
- Dialects are not built, for the readers or the [writers](#writing-rows).

### Writing rows

`csv.writer` writes rows to a file, and `csv.DictWriter` writes dicts whose keys name the columns
(roadmap 1.7.110). The bytes are the ones Python's module writes. For a table with typed columns,
`df.to_csv(path)` is shorter.

```python
import csv


def main() -> Raises[None, OSError | ValueError]:
    names = ["Vega", "Alpha Centauri, A"]
    masses = [2.1, 1.1]
    with open("stars.csv", "w", newline="") as f:
        rows = csv.writer(f)
        rows.writerow(["name", "mass"])
        for name, mass in zip(names, masses):
            rows.writerow([name, mass])
        rows.writerows([("Sun", 1), ("Sirius", None)])

    with open("notes.csv", "w", newline="") as f:
        notes = csv.DictWriter(f, fieldnames=["name", "mass", "note"], restval="-")
        notes.writeheader()
        notes.writerow({"name": "Vega", "mass": 2.1})
```

```text
name,mass
Vega,2.1
"Alpha Centauri, A",1.1
Sun,1
Sirius,
```

```text
name,mass,note
Vega,2.1,-
```

| Call | Writes |
| --- | --- |
| `writer.writerow(row)` | One line; it gives the number of characters written |
| `writer.writerows(rows)` | One line for each row |
| `dict_writer.writeheader()` | The names |
| `dict_writer.writerow(row)` | The row's cells in the order of the names, and `restval`, `""` unless given, for a name the row lacks. A key that is not a name raises `ValueError` |
| `dict_writer.writerows(rows)` | One line for each `dict` |

- **A row may mix types.** A list, a tuple or a dict written in the call takes text, numbers, `bool`
  and `None`, an empty cell, though a list anywhere else has one type of item. A cell is written as
  `str` writes the value. The variables in a row are only read, so they stay usable.
- **Other rows** are a list, a tuple or an array of one dimension that holds such cells, or what
  `zip`, `range` or a `dict`'s `keys()`, `values()` or `items()` gives. `writerows` takes a list,
  a tuple or a comprehension of rows, and the same calls. `DictWriter` takes a `dict[str, str]`
  when the row is not written in the call.
- **Text is quoted only where it must be**: a cell that holds the delimiter, a quote or a line end,
  and a row of one empty cell. `quoting=csv.QUOTE_ALL` puts quotes around every cell.
- The keywords are `delimiter=","` and `quotechar='"'`, one character each,
  `lineterminator="\r\n"` and `quoting=csv.QUOTE_MINIMAL`.
- **The file stays the program's.** It may write to the file between two rows, and closes it. A row
  written after that raises `OSError`. `csv.writer(sys.stdout)` prints rows.
- Python programs open the file with `newline=""`, and may do so here. It changes nothing in
  [writing](files-and-processes.md#text-files), where a line end is always written as it is.

**Cost.** Each row is put together as one text, then goes into the file's buffer. A million rows of
two numbers and a word take 0.5 s in a release build, where Python 3.13 takes 0.7 s. `writerows`
makes the text of every row that is not a `list[str]` before it writes the first, so for rows
that nearly fill the memory, call `writerow` in a loop.

**Not built:** dialects, `escapechar=`, `doublequote=`, `extrasaction=` and the other values of
`quoting=`; the error names the keyword.
