# DataFrame benchmark

Nine `DataFrame` operations on a table of 10 million rows, written in Baryon, in pandas and,
for the first six, in Polars. It is the measurement roadmap item 3.13.10 asks for; item
3.13.20 added the last three operations. The parallel and
fused versions of the column loops start from these numbers, as the faster sorts of item
3.13.12 did: performance work begins with a benchmark that shows the problem and ends with one
that shows the gain.

## Run it

You need a built `baryon`, Python 3 with NumPy, and pandas and Polars if you want their
columns. A library that is not installed shows as `absent`.

```sh
cargo build --release --package driver
python3 bench/dataframe/run.py --baryon target/release/baryon
```

| Option | Effect | Default |
| --- | --- | --- |
| `--rows <n>` | Rows in the table | 10000000 |
| `--runs <n>` | Runs of each operation; the fastest counts | 3 |
| `--baryon <path>` | The compiler to build the Baryon program with | `baryon` on the `PATH` |

The run fails if a library's checksum differs from Baryon's, or if the CSV file Baryon writes
is not byte for byte the file pandas writes. `write` and `read` use a temporary directory
that needs 0.5 GB for each library at 10 million rows.

## The table and the operations

Every library builds the same three columns from the row number `i`, with no random numbers,
so the checksums can be compared digit for digit:

| Column | Value |
| --- | --- |
| `key` | `(i * 7919) % 1000`, so 1000 different keys |
| `value` | `((i * 2654435761) % 1000003) / 1000003.0`, between 0 and 1 |
| `other` | `((i * 40503) % 999983) / 999983.0`, between 0 and 1 |

| Operation | What it does | Checksum |
| --- | --- | --- |
| `filter` | `table[table.value > 0.5]` | rows kept, sum of their `other` |
| `assign` | `table.assign(total=table.value * 2.0 + table.other)` | sum of `total` |
| `groupby` | `groupby("key")` with the sum of `value` and the mean of `other` | groups, sum of each result column |
| `sort` | `sort_values("value")`, stable | `other` in the first and last row |
| `merge` | inner `merge` on `key` with a table of 1000 rows, one for each key | rows, sum of `value * weight` |
| `missing` | `value` with every tenth row missing as `bid`: `gaps[gaps.bid > 0.5]` and `gaps.bid.mean()` | rows kept, sum of their `other`, the mean |
| `counts` | `groupby("key")` with the `size` of each group and the `nunique` of `other` | groups, sum of each result column |
| `write` | `table.to_csv(path)`, 424 MB at 10 million rows | rows, and the file compared with pandas's |
| `read` | `DataFrame.read_csv(path)` of that file | rows, sum of `value`, sum of `key` |

## Results

The newest run, 2026-12-31: Linux x86-64, a shared cloud machine with 4 cores and 15 GB of memory,
pandas 3.1.2 on NumPy 2.6.0, Polars 2.2.0, `baryon build --release`. Seconds, fastest of 3.

```text
operation     Baryon    pandas    Polars  checksum
filter         0.026     0.088     0.015  identical
assign         0.019     0.050     0.025  identical
groupby        0.024     0.144     0.094  identical
sort           0.242     1.092     0.363  identical
merge          0.084     0.162     0.054  identical
missing        0.044     0.113     0.018  identical
counts         0.059     1.411    absent  identical
write          1.811    19.296    absent  identical
read           0.352     0.214    absent  identical
```

The same held to one core with `taskset -c 1`, fastest of 2:

```text
operation     Baryon    pandas    Polars  checksum
filter         0.052     0.092     0.039  identical
assign         0.021     0.050     0.025  identical
groupby        0.090     0.148     0.346  identical
sort           0.692     1.065     0.672  identical
merge          0.108     0.158     0.171  identical
missing        0.095     0.110     0.034  identical
counts         0.181     1.462    absent  identical
write          3.301    19.465    absent  identical
read           1.098     0.784    absent  identical
```

Every operation of Baryon but `assign`, an expression on whole columns, is faster on four cores. The
runs below are older and say where each gain came from.

### The run of 2026-11-21

Linux x86-64, a shared cloud machine with 4 cores (Intel Xeon, 2.1 GHz) and 15 GB of memory,
2026-11-21: pandas 3.0.5 on NumPy 2.5.3, `baryon build --release`. Seconds, fastest of 3. Your
numbers will differ. Polars was not installed on this machine, so its column is `absent`; its
numbers for the first six operations are in the run of 2026-11-18, below.

```text
operation     Baryon    pandas    Polars  checksum
filter         0.094     0.121    absent  identical
assign         0.049     0.069    absent  identical
groupby        0.242     0.188    absent  identical
sort           0.911     1.137    absent  identical
merge          0.926     0.782    absent  identical
missing        0.215     0.150    absent  identical
counts         1.544     1.622    absent  identical
write         24.915    29.302    absent  identical
read           3.957     2.910    absent  identical
```

What they say:

- `filter`, `assign` and `missing` were single compiled loops over the columns. The first two
  were ahead of pandas on one core and `missing` was behind it; it and `filter` are faster since
  [they choose rows on every core](#rows-chosen-on-every-core-2026-12-23).
- `sort` is ahead of pandas. `sort_values` by a column of `f64` dealt the values into buckets and
  sorted each one here; since roadmap 1.14.45 it sorts them by their bits, in 0.72 of the time.
  Half of what is left is copying the three columns into their new order.
  Since roadmap 3.13.32 every core copies a part: with four cores a sort of a table of four
  columns took 0.32 s, from 0.58, where one core takes 0.93.
- `merge` was a little behind pandas, and is faster since
  [it looks keys up](#joins-that-look-keys-up-2026-12-23).
- `groupby` is 1.3 times behind pandas, and its sums are still correctly rounded, where
  pandas's are compensated but not exact. It was five times behind, 0.870 s against 0.177 s,
  on 2026-11-19, before roadmap 3.13.21. Three things changed, none of them a result: a sum
  is kept exactly as two floats while that is possible, which it is for numbers of like
  size; a sum or mean by one key of whole numbers reads the rows once as they are stored,
  where it reached each group's rows through the sorted positions and missed the cache for
  nearly every one; and the start of each group is found without reading every row. What
  is left is mostly the sort of the rows by key, which the result's key column still needs.
  Since then a grouping whose every reduction is a sum or a mean of numbers does not sort the
  rows (roadmap 3.13.28, below).
- `counts` is ahead of pandas. `nunique` numbers the column's values with a sort; `size`
  needs only the groups. How the time divides between them has not been measured.
- `write` is ahead of pandas and writes the same bytes, 20 million floats among them, each
  in its shortest text that reads back exactly.
- `read` is 1.4 times behind pandas. It was 2.6 times behind, 7.659 s against 2.909 s, on
  2026-11-19 before roadmap 3.14.4.3, which stopped copying each cell of a whole
  number and stopped `float` and `int` allocating for text without underscores, and 1.6
  times behind after it. Roadmap 3.14.4.4 then read a float written as a plain decimal
  whose digits fit 2 to the 53 where it lies, with no copy. The `read` row above is from
  2026-11-26, the same machine type on another day: 4.738 s before that change, 3.957 s
  after, against 2.910 s for pandas. About a third of this file's floats have more digits
  than the quick way takes, seventeen as a rule, and still take one copy each, made so
  that `float` can read the cell as text; a file of prices or measurements written with
  fewer digits gains more. The rest of the gap is that copy and the index of the cells
  the reader builds before the columns.
  Roadmap 3.14.4.5 then read the file on every core and took floats of up to eighteen digits
  where they lie: on 2026-12-23, on another machine with 4 cores, 2.37 s before and 0.59 s after,
  against 0.20 s for pandas 3.1.2, which reads on every core too, and 0.72 s for it on one.

### `groupby` without a sort, 2026-12-23

The `groupby` row above, before and after roadmap 3.13.28, with pandas 3.1.2 on NumPy 2.5.5, on
the same machine type, 10 million rows, in seconds, fastest of 3:

| | 1 core | 4 cores |
| --- | --- | --- |
| Baryon, before | 0.287 | 0.300 |
| Baryon, after | 0.152 | 0.035 |
| pandas | 0.163 | — |

Half the time went to sorting the rows by key, which a sum does not need, and all of it ran on one
core. Now one pass finds the first row of each key and one pass for each new column adds each row
to its key's sum, both in up to 64 parts in parallel. The parts follow from the rows and the keys,
not from the cores, and each sum is the exact sum of its values rounded once, so every machine
gives the same bits. Several keys, a key of floats and joins on them came later
([below](#several-keys-text-and-floats-without-a-sort-2026-12-24)).

### Several keys, text and floats without a sort, 2026-12-24

Roadmap 3.13.45, on a machine with 4 cores, against Baryon 0.5.0 and pandas 3.1.2 without and with
pyarrow 27. A million rows; the joined frame has one to four rows for each key. Milliseconds, the
fastest over three rounds taken in turns.

With 100 different keys in the first column:

| | 0.5.0, 1 core | Now, 1 core | Now, 4 cores | pandas | pandas, pyarrow |
| --- | --- | --- | --- | --- | --- |
| `sum` by two integers | 31.0 | 6.0 | 3.0 | 24.2 | 34.9 |
| `sum` by an integer and a text | 283 | 27.7 | 13.4 | 59.9 | 38.7 |
| `sum` by two texts | 401 | 41.9 | 19.3 | 92.4 | 49.5 |
| `sum` by a float | 55.6 | 10.2 | 8.4 | 11.1 | 16.5 |
| `sum` by a text | 219 | 21.7 | 10.0 | 45.9 | 18.4 |
| Inner `merge` on a text | 401 | 32.1 | 21.9 | 51.1 | 71.2 |
| Inner `merge` on two integers | 56.4 | 17.3 | 17.6 | 15.3 | 15.5 |
| Left `merge` on two integers | 79.0 | 19.2 | 16.4 | 9.1 | 12.1 |
| Inner `merge` on an integer and a text | 712 | 110 | 84.6 | 168 | 110 |
| Outer `merge` on an integer | 64.0 | 26.5 | 21.7 | 25.5 | 27.0 |
| Outer `merge` on a float | 96.5 | 38.8 | 31.4 | 23.9 | 25.3 |
| Outer `merge` on a text | 489 | 74.9 | 64.7 | 81.1 | 92.2 |

With 100,000:

| | 0.5.0, 1 core | Now, 1 core | Now, 4 cores | pandas | pandas, pyarrow |
| --- | --- | --- | --- | --- | --- |
| `sum` by two integers | 77.4 | 59.6 | 60.9 | 93.1 | 109 |
| `sum` by an integer and a text | 364 | 84.7 | 65.9 | 185 | 107 |
| `sum` by two texts | 713 | 144 | 120 | 232 | 126 |
| `sum` by a float | 51.1 | 46.6 | 41.1 | 41.4 | 55.8 |
| `sum` by a text | 346 | 66.5 | 41.0 | 128 | 64.9 |
| Inner `merge` on a text | 568 | 58.4 | 45.0 | 128 | 108 |
| Inner `merge` on two integers | 106 | 39.1 | 32.4 | 42.0 | 41.5 |
| Left `merge` on two integers | 155 | 35.2 | 26.3 | 34.6 | 33.6 |
| Inner `merge` on an integer and a text | 1045 | 232 | 158 | 369 | 206 |
| Outer `merge` on an integer | 84.0 | 58.6 | 36.4 | 64.4 | 53.7 |
| Outer `merge` on a float | 93.3 | 81.1 | 76.0 | 80.9 | 74.1 |
| Outer `merge` on a text | 708 | 122 | 102 | 272 | 198 |

The rows were sorted once for each key column, text by comparing it. Now a hash table numbers the
different keys, each row gets one number for its whole key, and the passes for one key of whole
numbers do the rest. pandas stays ahead in joins on two integers and in outer joins on floats with
few keys. A left join there shares the left frame's columns with its result until one is changed,
where Baryon copies them, and the numbers of a key of several columns are made on one core in part.

A single key of whole numbers far apart, such as long identifiers, goes the same way when at most
one row in 64 brings a new one: a `sum` over 100 of them takes 16 ms on one core, from 88, and 10 on
four, against 12 for pandas. With more it still sorts the rows: 69 ms, from 78, for 100,000 of them,
and 30 on four cores, against 59.

A hash table does not pay when many of the keys are different. A sample of 4,096 rows says so at
the start, from about one different key in 12 rows, and the rows are then sorted as before. A
million rows by the number of different values of the first key, before (`main` without roadmap
3.13.45) and now, in milliseconds, the fastest over two runs of the program:

| | 20,000 | 60,000 | 110,000 | 300,000 | 1,000,000 |
| --- | --- | --- | --- | --- | --- |
| `mean` by a float, 4 cores | 27, 15 | 28, 24 | 28, 33 | 38, 37 | 43, 53 |
| `mean` by a float, 1 core | 60, 21 | 57, 26 | 80, 88 | 91, 81 | 113, 122 |
| `mean` by a float with a `None` in 13 rows, 4 cores | 28, 17 | 30, 26 | 35, 34 | 41, 40 | 45, 50 |
| `sum` by two integers, 4 cores | 39, 25 | 47, 45 | 63, 50 | 66, 52 | 72, 55 |
| `drop_duplicates` of a float, 4 cores | 30, 12 | 28, 24 | 32, 32 | 40, 39 | 43, 46 |

In smaller tables the hash table still fits in the processor's cache, so it pays for more keys: up
to about one different key in four rows, or 30,000 of them (roadmap 3.13.56). Running sums and the
like sort the rows in any case and keep the limit of one in 12. `unique` of numbers needs no order
of the keys, so it uses the hash table up to one in four at every size. Tables with one different
float in five rows, before and now, in milliseconds, the fastest over four runs of the program:

| | 5,000 rows | 20,000 | 100,000 | 200,000 with 25,000 keys |
| --- | --- | --- | --- | --- |
| `mean`, 1 core | 0.12, 0.07 | 0.53, 0.41 | 4.2, 2.8 | 10.7, 5.0 |
| `mean`, 4 cores | 0.14, 0.07 | 0.60, 0.37 | 4.5, 3.0 | 7.4, 5.2 |
| `median`, 1 core | 0.12, 0.10 | 0.55, 0.53 | 4.4, 3.9 | 12.7, 6.9 |
| `median` by two integers, 1 core | 0.17, 0.11 | 0.87, 0.58 | 6.0, 4.4 | 19.6, 7.0 |
| `drop_duplicates`, 1 core | 0.09, 0.06 | 0.43, 0.29 | 2.9, 1.9 | 9.2, 3.6 |
| `unique`, 1 core | 0.08, 0.02 | 0.36, 0.17 | 2.3, 0.9 | 7.0, 2.2 |

At 50,000 rows with 10,000 keys a `median` and a `nunique` on one core take 0.3 ms longer, and on
four cores as long as before.

A sample of 256 rows or more says the same for tables from 1,000 rows on. For two keys with a float
among them it looks at the pairs, before either column is numbered. When many pairs are different the
rows are sorted once by both. A million rows by the number of different pairs of two floats, such as
the two coordinates of a star, before and now, in milliseconds, the fastest over three runs:

| | 15,625 | 62,500 | 125,000 | 250,000 | 1,000,000 |
| --- | --- | --- | --- | --- | --- |
| `drop_duplicates`, 4 cores | 58, 35 | 51, 59 | 55, 53 | 60, 51 | 71, 58 |
| `drop_duplicates`, 1 core | 120, 42 | 109, 75 | 127, 137 | 123, 92 | 140, 101 |
| `sum`, 4 cores | 59, 36 | 57, 67 | 60, 76 | 66, 78 | 77, 92 |
| `sum`, 1 core | 136, 46 | 137, 85 | 147, 167 | 152, 129 | 178, 160 |
| Inner `merge`, 4 cores | 157, 119 | 191, 193 | 195, 186 | 184, 160 | 163, 145 |
| Inner `merge`, 1 core | 294, 198 | 372, 300 | 362, 424 | 333, 361 | 318, 244 |

When most values of the first key stand in a few rows, as a star's coordinate does, the rows are
sorted by that key alone and the few rows of each value are then put in order by the other (roadmap
3.13.51). A million different pairs whose columns step evenly, `k * 7919 % 1000000` and
`k * 104729 % 1000000` times a constant, take 49 ms in `drop_duplicates`, against 54, 79 in `sum`,
against 66, and 97 in `merge`, against 118, on four cores.

Two cases stay slower. A `groupby` by a float with another key, of which many pairs are different,
takes up to 1.3 times as long on four cores: the rows are sorted, as before, and each row then gets
its pair's number, which some reductions read. The sort marks where each pair begins, so that
nothing compares the keys a second time. Tables of 1,000 to 50,000 rows with many different pairs
take up to 1.6 times as long, up to 0.8 ms more, for the sample and the numbers.

### Columns that may hold `None` without a sort, 2026-12-24

A million rows in a thousand groups, one element in 20 missing, in milliseconds, best of 12 runs.

| | One core, before | One core, after | Four cores, before | Four cores, after |
| --- | --- | --- | --- | --- |
| `sum` of `f64 \| None` | 32.1 | 10.3 | 14.4 | 2.7 |
| `max` of `f64 \| None` | 28.7 | 10.7 | 13.2 | 4.3 |
| `sum` of `i64 \| None` | 25.5 | 9.3 | 16.2 | 2.4 |
| `sum` by a key of `i64 \| None` | 29.4 | 10.8 | 12.2 | 3.3 |
| Inner `merge` on `i64 \| None`, 900 rows on the right | 61.7 | 32.4 | 60.0 | 14.5 |
| Left `merge` on it | 55.6 | 20.6 | 64.2 | 10.5 |

The rows were sorted only to leave out those with a `None`. Now a copy of the column marks them: NaN
among floats, which every reduction leaves out, and among keys a number that no row has.

### Every reduction but two without a sort, 2026-12-23

Other reductions of the same 10 million rows in 1,000 groups, before and after roadmap 3.13.31, on
the same machine type with the same pandas on one core, in seconds, fastest of 3. The last row makes
the `min` and `max` of one column and the `mean` and `count` of another:

| | Before, 1 core | After, 1 core | After, 4 cores | pandas |
| --- | --- | --- | --- | --- |
| `size` | 0.312 | 0.096 | 0.014 | 0.108 |
| `max` of floats | 0.306 | 0.091 | 0.017 | 0.126 |
| `sum` of whole numbers | 0.278 | 0.071 | 0.016 | 0.121 |
| `std` | 0.378 | 0.202 | 0.068 | 0.110 |
| four together | 0.596 | 0.232 | 0.050 | 0.247 |

Each took the time of the sort before; now each is one pass over the rows, in parts that are joined
in their order. `std` is still 1.8 times behind pandas on one core: its mean and its sum of squares
are exact sums rounded once, each a pass of its own, where pandas updates both in one pass and
rounds at every step. `median` and `nunique` followed in roadmap 3.13.33, below.

### `median` and `nunique` without a sort, 2026-12-23

The same 10 million rows in 1,000 groups before and after roadmap 3.13.33, on the same machine type,
with the same pandas on one core and Polars 2.2.0, in seconds, fastest of 3:

| | Before, 1 core | After, 1 core | pandas | Polars, 1 core | Before, 4 cores | After, 4 cores | Polars, 4 cores |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `median` | 0.466 | 0.249 | 0.303 | 0.176 | 0.233 | 0.075 | 0.052 |
| `nunique` of floats | 1.569 | 0.220 | 1.600 | 0.479 | 1.432 | 0.067 | 0.115 |
| `nunique` of whole numbers | 0.619 | 0.177 | 1.086 | | 0.642 | 0.057 | |

`nunique` sorted the whole column to number its values, on one core. Both now put the values of
each group side by side in two passes over the rows, and each group works on its own values on
every core: a median moves the smaller values to the front until the middle is found, and
different values are counted in a small table. A table of a million groups of two rows takes up
to 1.6 times as long for a `median` on one core, 0.27 s from 0.17, and as long as before on four.

### Joins that look keys up, 2026-12-23

Before and after roadmap 3.13.27, on a machine of the same type with pandas 3.1.2 and Polars
2.2.0: the time of the operation, less that of building the table.

```text
operation          Baryon before   Baryon after    pandas    Polars
merge, 4 cores             0.828          0.143     0.209     0.083
merge, 1 core              0.735          0.174
```

`merge` numbered the keys of both frames with a sort, listed the pairs from the sorted rows, and
took every column through them. It now looks each key of the left frame up in a table of the right
one, on every core, and copies the left frame's columns whole when each of its rows is in one pair,
as here. What is left is mostly the three new columns of 80 MB.

### Rows chosen on every core, 2026-12-23

Before and after roadmap 3.13.29 and 3.13.30, on the machine of the joins above: the time of the
operation, less that of building the table.

```text
operation          Baryon before   Baryon after    pandas    Polars
filter, 4 cores            0.080          0.032     0.115     0.020
filter, 1 core             0.077          0.075
missing, 4 cores           0.175          0.083     0.147     0.025
missing, 1 core            0.163          0.151
```

Both ran on one core, and most of their time went to copying the rows kept into new columns. The
mask is now counted in blocks of 65,536 rows, which tells each block its place in the new columns,
and the blocks are copied at once. What is left of `filter` is mostly the comparison
`table.value > 0.5`, 0.013 s: an operation on arrays that a program writes runs on one core.

The mask of this table repeats, and a processor learns to guess it. Where the rows kept follow no
pattern, as in most data, the old copy also lost about 8 ns for each wrong guess. The new one does
not branch on the mask, so the order of the rows makes no difference. In one process, with values
from a random generator and half the rows kept:

```text
10,000,000 rows, seconds             Before    After    After, 1 core
filter, two columns                   0.131    0.027            0.056
filter, one of them with gaps         0.202    0.045            0.088
mean of a column with gaps            0.062    0.031            0.057
a[mask] on an array, 1 core           0.071    0.035            0.035
```

Below 262,144 rows a frame's rows are chosen on one core as before.

### Keys of text numbered by their distinct texts, 2026-12-24

Before and after roadmap 3.13.37: a `groupby("name")["price"].mean()` and a `sort_values("name")` of
a table of a text and a float, on one core of the machine above, with pandas 3.1.2. Milliseconds,
fastest of 9, or of 12 runs of that for the tables of 20,000 rows and fewer.

```text
rows      distinct    groupby before   after  pandas    sort before   after  pandas
300,000        200              52.9     6.2      18             76      28     177
300,000      9,000              58.5    15.6                     95      62
300,000    150,000              74.5    74.9                     88      89
300,000    300,000              91.5    86.4     212             83      81     211
 20,000     20,000              2.70    2.82                   2.46    2.49
  2,000      1,001             0.149   0.154                  0.188   0.192
  1,000      1,000             0.093   0.096                  0.084   0.087
```

Before, every row's text took part in a merge sort, three quarters of the time of the `groupby`.
Now a dict numbers the distinct texts in one pass, and only they are sorted. The pass stops as soon
as more than one row in 32 has brought a new text, since the dict then costs more than it saves.
That lost pass is the 1 to 4 percent more that the small tables of different texts take.

### With Polars, 2026-11-18

The same machine type, with Polars 2.1.0, before `counts`, `write` and `read`
were added:

```text
operation     Baryon    pandas    Polars  checksum
filter         0.083     0.121     0.019  identical
assign         0.082     0.069     0.033  identical
groupby        1.106     0.238     0.101  identical
sort           1.142     1.355     0.471  identical
merge          1.056     0.979     0.086  identical
missing        0.247     0.139     0.026  identical
```

Polars is 2 to 12 times ahead of Baryon, with every core and hash tables. The Baryon and
pandas columns differ between the two days by what a shared machine gives from one run to
the next.

### Before roadmap item 3.13.12

The first measurement, on 2026-11-18, which the faster sorts started from:

```text
operation     Baryon    pandas    Polars  checksum
filter         0.137     0.121     0.019  identical
assign         0.052     0.065     0.035  identical
groupby        3.584     0.194     0.120  identical
sort           3.615     1.294     0.523  identical
merge          4.392     0.936     0.116  identical
missing        0.224     0.141     0.024  identical
```

Then all three sorted row positions with one merge sort that read the column through the
position array, which misses the processor's cache at every comparison once a column is larger
than it. Item 3.13.12 replaced it (`crates/driver/library/frame_order.byn`).

## How the time is measured

Baryon has no clock module yet, so the Baryon program runs one operation for each process, and
`run.py` times the whole process. A process that only builds the table (`setup`, or
`missing_setup` for the table with gaps) is timed the same way, and its fastest time is taken
off. `read` builds no table, so its time is the whole process. At 10 million rows building the
table takes about 0.2 seconds, so an operation under about 0.05 seconds is measured to no
better than a few hundredths of a second. `frames.py` times each pandas and Polars operation
alone with `time.perf_counter`, after the table is built.

Known asymmetries:

- Baryon and Polars use every core, Baryon not for `assign`. pandas runs on one, but for `read`.
- The pandas sort asks for `kind="stable"` and the Polars sort for `maintain_order=True`,
  because Baryon's `sort_values` is always stable.
- The pandas table with gaps uses the nullable `Float64` type, pandas's closest match to
  Baryon's `f64 | None`.

## Layout

| Path | Contents |
| --- | --- |
| `baryon/main.byn` | The Baryon program: `main.byn <operation> <rows>` prints the checksum |
| `frames.py` | The same operations in pandas, and the first six in Polars, timed |
| `run.py` | Builds and times the Baryon program, runs `frames.py`, prints the table |

`crates/driver/tests/build/frame_benchmark.rs` builds the Baryon program in CI and checks its
checksums against pandas's at 1000 rows, with the first lines of the file `write` makes.
