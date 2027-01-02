# NumPy's and pandas's beginner guides, line by line

Most people meet NumPy through its page "the absolute basics for beginners", and pandas through
"10 minutes to pandas". This page goes through both in their own order. On the left is what the
guide has you type, in the middle what you type here, and on the right what differs, when
anything does. Every line in the middle column is built and run in CI, and the numbers it prints
are the ones NumPy 2.5.5 and pandas 3.1.2 print.

Read [Coming from NumPy](numpy.md) and [A worked analysis with DataFrame](dataframes.md) for
whole programs side by side. This page is for looking a line up.

Four things change on almost every line, so the tables do not repeat them:

- Nothing is imported for arrays and frames. `np.` becomes `Array.`, and `pd.` disappears.
- The code goes inside `def main():`, and `print` shows a value. A bare `a` on a line shows
  nothing.
- A name keeps one type. `a = Array([1, 2, 3])` holds whole numbers for good, and `a[0] = 0.5` is
  an error when you compile.
- A slice is a view, as in NumPy, but it lasts for the line it is written on. To keep one, copy
  it: `b1 = m[0, :].copy()`.

A whole program with a line or two of each guide:

File `basics/main.byn`:

```python
def main():
    m = Array([[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]])
    b1 = m[0, :].copy()
    print(m[m < 5], m.max(axis=0), b1)
    df = DataFrame({"A": [1.0, 2.0, 3.0], "E": ["one", "two", "two"]})
    print(df[df["E"].isin(["two", "four"])])
    print(df.groupby("E").mean())
```

```text
$ baryon run basics
[1 2 3 4] [ 9 10 11 12] [1 2 3 4]
     A    E
0  2.0  two
1  3.0  two
     E    A
0  one  1.0
1  two  2.5
```

## NumPy: the absolute basics for beginners

The arrays in the middle column are `a`, of six whole numbers, and `m`, of three rows and four
columns.

### Array fundamentals and attributes

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `a = np.array([1, 2, 3, 4, 5, 6])` | `a = Array([1, 2, 3, 4, 5, 6])` | |
| `a[0]`, `a[0] = 10`, `a[:3]` | `a[0]`, `a[0] = 10`, `a[:3]` | |
| `b = a[3:]`, then `b[0] = 40` | `a[3:][0] = 40` | Both change `a` |
| `a = np.array([[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]])` | `m = Array([[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]])` | |
| `a[1, 3]` | `m[1, 3]` | |
| `a.ndim`, `a.shape`, `a.size` | `m.ndim`, `m.shape`, `m.size` | |
| `a.dtype` | | The type is part of the array's: `Array[i64, 2]`. An error message or the editor shows it |

### Making arrays, sorting and joining

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `np.zeros(2)`, `np.ones(2)` | `Array.zeros(2)`, `Array.ones(2)` | |
| `np.empty(2)` | `Array.zeros(2)` | No array starts with leftover memory in it |
| `np.arange(4)`, `np.arange(2, 9, 2)` | `Array.arange(4)`, `Array.arange(2, 9, 2)` | |
| `np.linspace(0, 10, num=5)` | `Array.linspace(0, 10, num=5)` | |
| `np.ones(2, dtype=np.int64)` | `Array.ones(2, dtype=i64)` | |
| `np.sort(arr)` | `Array.sort(arr)` | |
| `np.argsort(arr)`, `np.searchsorted(arr, 3)` | `arr.argsort()`, `Array.searchsorted(Array.sort(arr), 3)` | |
| `np.concatenate((a, b))` | `Array.concatenate((a, b))` | |

### Reshaping and adding an axis

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `a.reshape(3, 2)` | `c.reshape(3, 2)` | A view for one line; `.copy()` keeps it |
| `np.reshape(a, shape=(1, 6), order="C")` | `c.reshape((1, 6))` | The order is always `"C"`, row by row |
| `a[np.newaxis, :]`, `a[:, np.newaxis]` | `c[None, :]`, `c[:, None]` | |
| `np.expand_dims(a, axis=1)` | `c[:, None]` | |

### Choosing elements

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `data[1]`, `data[0:2]`, `data[-2:]` | `c[1]`, `c[0:2]`, `c[-2:]` | |
| `a[a < 5]`, `a[a % 2 == 0]` | `m[m < 5]`, `m[m % 2 == 0]` | |
| `a[(a > 2) & (a < 11)]` | `m[(m > 2) & (m < 11)]` | |
| `b = np.nonzero(a < 5)` | `rows, columns = (m < 5).nonzero()` | |
| `list(zip(b[0], b[1]))` | `for i, j in zip(rows, columns):` | |
| `a[b]` | `m[m < 5]` | Two arrays of positions do not choose elements yet; the mask does |

### Arrays from existing data

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `arr1 = a[3:8]` | `arr1 = a[3:].copy()` | A slice you keep is a copy |
| `np.vstack((a1, a2))`, `np.hstack((a1, a2))` | `Array.vstack((a1, a2))`, `Array.hstack((a1, a2))` | |
| `np.hsplit(x, 3)` | `Array.hsplit(x, 3)` | A list of new arrays |
| `b1 = a[0, :]`, then `b1[0] = 99` | `m[0][0] = 99` | Both change the array |
| `b2 = a.copy()` | `b2 = m.copy()` | |

### Arithmetic, broadcasting and totals

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `data + ones`, `data - ones`, `data * data`, `data / data` | `data + ones`, `data - ones`, `data * data`, `data / data` | |
| `data * 1.6` | `data * 1.6` | |
| `a.sum()`, `b.sum(axis=0)`, `b.sum(axis=1)` | `a1.sum()`, `a1.sum(axis=0)`, `a1.sum(axis=1)` | |
| `a.max()`, `a.min()`, `a.min(axis=0)` | `m.max()`, `m.min()`, `m.min(axis=0)` | |
| `data[1:3]` on a matrix | `m[1:3]` | |
| `data[0:2, 0]` | `m[0:2, 0]` | |
| `np.ones((4, 3, 2))` | `Array.ones((4, 3, 2))` | |

### Random numbers and unique values

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `rng = np.random.default_rng()` | `rng = default_rng(1)` | From `random`, and always given a seed, so a run can be repeated |
| `rng.random(3)` | `rng.random(3)` | The same numbers as NumPy's for the same seed |
| `np.unique(a)` | `Array.unique(d)` | |
| `np.unique(a, return_index=True)` | `Array.unique(d, return_index=True)` | `True` is written out, not held in a variable |
| `np.unique(a, return_counts=True)` | `Array.unique(d, return_counts=True)` | |

### Transposing, reversing and flattening

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `arr.T`, `arr.transpose()` | `m.T`, `m.transpose()` | An array of three dimensions takes an order too, `c.transpose(1, 2, 0)` |
| `np.flip(arr)`, `np.flip(arr, axis=0)` | `Array.flip(d)`, `Array.flip(m, axis=0)` | |
| `arr_2d[1] = np.flip(arr_2d[1])` | `m[1, :] = m[1, ::-1]` | |
| `x.flatten()` | `m.flatten()` | |
| `x.ravel()` | `m.reshape(m.size)` | A view for one line, as `ravel` gives |
| `help(max)`, `max?` | | The [reference](../reference/README.md) and the [VS Code extension](vscode.md) have each function's text |

### Formulas, files and plots

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `(1/n) * np.sum(np.square(predictions - labels))` | `(1 / n) * ((predictions - labels) ** 2).sum()` | |
| `np.save("filename", a)` | `Array.save("a.npy", a)` | Write the `.npy`; NumPy adds it |
| `b = np.load("filename.npy")` | `back: Array[i64, 1] = Array.load("a.npy")` | You say what the file holds |
| `np.savetxt("new_file.csv", csv_arr)` | `Array.savetxt("a.csv", a.astype(f64))` | Writes floats |
| `np.loadtxt("new_file.csv")` | `one: Array[f64, 1] = Array.loadtxt("a.csv")` | Without the type it is a table, one column wide here |
| `plt.plot(a)`, `plt.show()` | `ax.plot(Array.arange(6.0), a.astype(f64))`, `ax.show()` | After `import byplot as plt` and `ax = plt.axes()`; `ax.savefig("a.png")` writes a file instead |

A function that reads or writes a file says what can go wrong: `main` in the program that holds
these lines is `def main() -> Raises[None, OSError | ValueError]:`.

## 10 minutes to pandas

The frame in the middle column is `df`, with two columns of floats, `A` and `B`, and one of text,
`E`.

### Making and viewing a frame

| pandas | Baryon | What differs |
| --- | --- | --- |
| `s = pd.Series([1, 3, 5, np.nan, 6, 8])` | `s = Array([1.0, 3.0, 5.0, nan, 6.0, 8.0])` | A column is an array. `nan` comes from `math` |
| `pd.DataFrame({"A": 1.0, "D": np.array([3] * 4), "F": "foo"})` | `DataFrame({"A": 1.0, "D": Array([3] * 4), "F": "foo"})` | |
| `pd.date_range("20130101", periods=6)` | `Array([start + timedelta(days=i) for i in range(6)])` | `start` is `datetime(2013, 1, 1)`. A column holds dates; `date_range` itself is coming |
| `df.head()`, `df.tail(3)`, `df.columns` | `df.head()`, `df.tail(3)`, `df.columns` | |
| `df.index` | | A frame has no index; rows are numbered from 0 |
| `df.to_numpy()` | `Array.stack([df["A"], df["B"]], axis=1)` | You name the columns, which must have one type |
| `df.describe()` | `df.describe()` | The names of the rows are a column, `statistic` |
| `df.sort_values(by="B")` | `df.sort_values(by="B")` | Rows are numbered again from 0 |

### Selecting

| pandas | Baryon | What differs |
| --- | --- | --- |
| `df["A"]`, `df.A` | `df["A"]`, `df.A` | |
| `df[0:3]`, `df.iloc[1:3]` | `df[0:3]`, `df[1:3]` | |
| `df.loc[:, ["A", "B"]]` | `df[["A", "B"]]` | |
| `df.iloc[1:3, 0:2]` | `df[["A", "B"]][1:3]` | Columns go by name |
| `df.iloc[3]` | `df[3]` | For a frame whose schema is a struct; `df[3].E` is one value |
| `df.loc[dates[0], "A"]`, `df.iat[1, 1]` | `df["A"][0]` | Column, then row |
| `df[df["A"] > 0]` | `df[df["A"] > 2.0]` | |
| `df.loc[df["B"] > 0, "A"]` | `df["A"][df["B"] > 0]` | |
| `df[df > 0]` | | A mask is made from one column at a time |
| `df2[df2["E"].isin(["two", "four"])]` | `df[df["E"].isin(["two", "four"])]` | |

### Setting

| pandas | Baryon | What differs |
| --- | --- | --- |
| `df["F"] = s1` | `df.copy().assign(F=[1, 2, 3, 4])` | A new column makes a new frame, since the columns are part of its type |
| `df.at[dates[0], "A"] = 0` | `df["A"][0] = 0.0` | |
| `df.loc[:, "D"] = 5` | `df["A"][:] = 5.0` | |
| `df2[df2 > 0] = -df2` | `df["B"][df["B"] > 0] = -1.0` | One column at a time |

### Missing data

| pandas | Baryon | What differs |
| --- | --- | --- |
| `pd.isna(df1)` | `gaps["E"].isna()` | One column at a time |
| `df1.dropna(how="any")` | `gaps.dropna(how="any")` | |
| `df1.fillna(value=5)` | `gaps.copy().fillna(5.0)` | `fillna` takes the frame, so copy it to keep it |

### Operations

| pandas | Baryon | What differs |
| --- | --- | --- |
| `df.mean()` | `numbers.mean()` | A frame of one row. The number is `df["A"].mean()` |
| `df.mean(axis=1)` | `Array.stack([df["A"], df["B"]], axis=1).mean(axis=1)` | |
| `df.sub(s, axis="index")` | `df["B"] - s[:4]` | One column at a time |
| `df.agg(lambda x: np.mean(x) * 5.6)` | `df["A"].mean() * 5.6` | One column at a time |
| `df.transform(lambda x: x * 101.2)` | `df["A"] * 101.2` | One column at a time |
| `s.value_counts()` | `counted["n"].value_counts()` | It gives a frame, with the values beside their counts |
| `s.str.lower()` | `words.str.lower()` | |

### Joining and grouping

| pandas | Baryon | What differs |
| --- | --- | --- |
| `pd.concat([df[:3], df[3:7]])` | `concat([df[:2], df[2:]])` | |
| `pd.merge(left, right, on="key")` | `left.merge(right, on="key")` | |
| `df.groupby("A")[["C", "D"]].sum()` | `df.groupby("E")[["A", "B"]].sum()` | The keys stay columns, as with `as_index=False` |
| `df.groupby(["A", "B"]).sum()` | `df.groupby(["E", "A"]).sum()` | |
| `df.stack()` | `df.melt(id_vars="E", value_vars=["A", "B"])` | A row for each value, with the column's name in a column |
| `pd.pivot_table(...)` | `df.groupby(["E", "A"])["B"].mean()` | The same numbers, a row for each pair |
| `ts.resample("D").sum()` | `log.assign(day=log["when"].dt.normalize()).groupby("day")["value"].sum()` | `resample` itself is coming. A day with no rows gets none here, where pandas gives it 0 |
| `ts.tz_localize("UTC")` | | Coming |
| `df["grade"].astype("category")` | | Coming. A column of `str` groups and sorts as it is |

### Files, plots and a common mistake

| pandas | Baryon | What differs |
| --- | --- | --- |
| `df.to_csv("foo.csv")` | `df.to_csv("foo.csv")` | No index column is written |
| `pd.read_csv("foo.csv")` | `back: DataFrame[Row] = DataFrame.read_csv("foo.csv")` | `Row` is a struct that names each column and its type |
| `df.to_parquet("foo.parquet")` | `df.to_parquet("foo.parquet")` | |
| `pd.read_parquet("foo.parquet")` | `again: DataFrame[Row] = DataFrame.read_parquet("foo.parquet")` | |
| `df.to_excel("foo.xlsx")` | | Coming; Excel opens a CSV file |
| `df.plot()` | | Draw the columns with [`byplot`](../reference/plotting.md): `ax.plot(x, df["A"])` |
| `if pd.Series([False, True, False]):` | `if (s > 7.0).any():` | Both refuse an array as a condition, here when you compile |

If you type the name on the left by habit, the error usually says what to write instead: see
[Coming](numpy.md#5-coming).

## Where to go next

[Coming from NumPy](numpy.md) has the calls these guides leave out, and
[What works and what is coming](../reference/status.md) lists what is still missing.
