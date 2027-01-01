//! What the compiler says when a program uses a `NumPy` or pandas name that is written another
//! way here (roadmap 1.7.99), end to end: each program goes through the parser, the syntax
//! check, the resolver and the checker, and the rendered diagnostics are compared in full. The
//! code the notes show is built and run in `build/borrowed_names.rs`.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A function that is a method here, one in a module, one written with an operator, one that
/// needs a slice, and one nobody knows, which lists how arrays are made.
#[test]
fn numpy_functions_say_where_they_are() {
    let program = r"
def main() -> None:
    a = Array([1.0, 2.0])
    print(Array.sum(a), Array.exp(a), Array.square(a), Array.median(a))
    print(Array.empty(3), Array.flipud(a, 2), Array.velocity(a))
";
    assert_eq!(
        check_one(program),
        r"error: `Array` has no function `sum`
 --> main.byn:3:11
  |
3 |     print(Array.sum(a), Array.exp(a), Array.square(a), Array.median(a))
  |           ^^^^^^^^^^^^ not defined
  = note: it is a method here: `a.sum(...)`

error: `Array` has no function `exp`
 --> main.byn:3:25
  |
3 |     print(Array.sum(a), Array.exp(a), Array.square(a), Array.median(a))
  |                         ^^^^^^^^^^^^ not defined
  = note: it is in `math`: `from math import exp`, then `exp(...)`

error: `Array` has no function `square`
 --> main.byn:3:39
  |
3 |     print(Array.sum(a), Array.exp(a), Array.square(a), Array.median(a))
  |                                       ^^^^^^^^^^^^^^^ not defined
  = note: write `a ** 2`

error: `Array` has no function `median`
 --> main.byn:3:56
  |
3 |     print(Array.sum(a), Array.exp(a), Array.square(a), Array.median(a))
  |                                                        ^^^^^^^^^^^^^^^ not defined
  = note: it is in `stats`: `from stats import median`, then `median(...)`

error: `Array` has no function `empty`
 --> main.byn:4:11
  |
4 |     print(Array.empty(3), Array.flipud(a, 2), Array.velocity(a))
  |           ^^^^^^^^^^^^^^ not defined
  = note: every new array is filled: `Array.zeros(3)`, or `Array.zeros(a.shape)` for one of another's shape

error: `Array` has no function `flipud`
 --> main.byn:4:27
  |
4 |     print(Array.empty(3), Array.flipud(a, 2), Array.velocity(a))
  |                           ^^^^^^^^^^^^^^^^^^ not defined
  = note: write `m[::-1, :]`

error: `Array` has no function `velocity`
 --> main.byn:4:47
  |
4 |     print(Array.empty(3), Array.flipud(a, 2), Array.velocity(a))
  |                                               ^^^^^^^^^^^^^^^^^ not defined
  = note: arrays are created with `Array.zeros`, `Array.ones`, `Array.fill`, `Array(values)`, `Array.fromfile`, `Array.loadtxt` or `Array.load`"
    );
}

/// `Array.append` lengthens a line; `NumPy` makes a line of two matrices unless `axis` is given, so
/// for a matrix the note shows how to join them.
#[test]
fn a_matrix_is_joined_and_not_appended_to() {
    let program = r"
def main() -> None:
    m = Array.zeros((2, 2))
    print(Array.append(m, m))
";
    assert_eq!(
        check_one(program),
        r"error: `Array.append` takes a line, found `Array[f64, 2]`
 --> main.byn:3:11
  |
3 |     print(Array.append(m, m))
  |           ^^^^^^^^^^^^^^^^^^ more than one dimension
  = note: join matrices with `Array.concatenate([a, b])`, or with `axis=1` side by side"
    );
}

/// `dtype`, and methods of `NumPy`'s arrays and of pandas's columns.
#[test]
fn array_attributes_and_methods_say_what_to_write() {
    let program = r"
def main() -> None:
    a = Array([1.0, 2.0])
    print(a.dtype, a.ravel(), a.cov(a), a.size())
";
    assert_eq!(
        check_one(program),
        r"error: `Array[f64, 1]` has no attribute `dtype`
 --> main.byn:3:11
  |
3 |     print(a.dtype, a.ravel(), a.cov(a), a.size())
  |           ^^^^^^^ not defined
  = note: the element type is part of the array's type, which the compiler knows: it is in the name `Array[f64, 1]`; `a.astype(f32)` converts

error: `Array[f64, 1]` has no method `ravel` taking these arguments
 --> main.byn:3:20
  |
3 |     print(a.dtype, a.ravel(), a.cov(a), a.size())
  |                    ^^^^^^^^^ not defined
  = note: write `a.flatten()`, a copy of `a` as one row of numbers

error: `Array[f64, 1]` has no method `cov` taking these arguments
 --> main.byn:3:31
  |
3 |     print(a.dtype, a.ravel(), a.cov(a), a.size())
  |                               ^^^^^^^^ not defined
  = note: it is in `stats`: `from stats import cov`, then `cov(a, b)`

error: `Array[f64, 1]` has no method `size` taking these arguments
 --> main.byn:3:41
  |
3 |     print(a.dtype, a.ravel(), a.cov(a), a.size())
  |                                         ^^^^^^^^ not defined
  = note: it is a value, not a method: `a.size`"
    );
}

/// The elements at the positions `nonzero` gives, and whole numbers saved as text. The rank by
/// `len(a.shape)` is no error (roadmap 1.7.121.4).
#[test]
fn numpy_habits_get_their_own_notes() {
    let program = r#"
def main() -> None:
    m = Array([[1, 2], [3, 4]])
    print(len(m.shape))
    print(m[m.nonzero(), :])
    Array.savetxt("m.txt", m)
"#;
    assert_eq!(
        check_one(program),
        r#"error: an index must be an integer, found `tuple[Array[i64, 1], Array[i64, 1]]`
 --> main.byn:4:13
  |
4 |     print(m[m.nonzero(), :])
  |             ^^^^^^^^^^^ not an integer
  = note: choose the elements with the mask itself: `m[m < 5]`

error: `Array.savetxt` writes an `Array[f64, 1]` or `Array[f64, 2]`, found `Array[i64, 2]`
 --> main.byn:5:28
  |
5 |     Array.savetxt("m.txt", m)
  |                            ^ cannot be written as a table
  = note: convert the elements to `f64` first: `a.astype(f64)`"#
    );
}

/// The attributes that choose rows, the index a frame does not have, methods, and pandas's own
/// functions.
#[test]
fn pandas_names_say_what_to_write() {
    let program = r#"
def main() -> None:
    df = DataFrame({"a": Array([1.0, 2.0]), "b": Array(["x", "y"])})
    print(df.loc[df["a"] > 1.0], df.iloc[0], df.index, df.dtypes)
    print(df.to_dict(), df["b"].str.extract("x"), DataFrame.merge(df, df))
"#;
    assert_eq!(
        check_one(program),
        r#"error: `DataFrame[a: f64, b: str]` has no column `loc`
 --> main.byn:3:11
  |
3 |     print(df.loc[df["a"] > 1.0], df.iloc[0], df.index, df.dtypes)
  |           ^^^^^^ not a column
  = note: rows are chosen by a mask, `df[df["a"] > 1.0]`, columns by a list, `df[["a", "b"]]`, one column of some rows by both, `df["b"][df["a"] > 1.0]`, and one value by its column and row: `df["a"][0]`

error: `DataFrame[a: f64, b: str]` has no column `iloc`
 --> main.byn:3:34
  |
3 |     print(df.loc[df["a"] > 1.0], df.iloc[0], df.index, df.dtypes)
  |                                  ^^^^^^^ not a column
  = note: rows are chosen by a slice, `df[1:3]`, with some columns `df[["a", "b"]][1:3]`, and one value by its column and row: `df["a"][0]`

error: `DataFrame[a: f64, b: str]` has no column `index`
 --> main.byn:3:46
  |
3 |     print(df.loc[df["a"] > 1.0], df.iloc[0], df.index, df.dtypes)
  |                                              ^^^^^^^^ not a column
  = note: a frame has no index: rows are numbered from 0, and a column takes the index's place, as in `df.sort_values("date")` and `df[df["date"] == day]`

error: `DataFrame[a: f64, b: str]` has no column `dtypes`
 --> main.byn:3:56
  |
3 |     print(df.loc[df["a"] > 1.0], df.iloc[0], df.index, df.dtypes)
  |                                                        ^^^^^^^^^ not a column
  = note: each column's type is part of the frame's, which the compiler knows; `df.columns` lists the names

error: a `DataFrame` has no method `to_dict` yet
 --> main.byn:4:11
  |
4 |     print(df.to_dict(), df["b"].str.extract("x"), DataFrame.merge(df, df))
  |           ^^^^^^^^^^^^ not defined yet
  = note: read a column, `df["a"]`, or loop over the rows, `for row in df.itertuples():`, whose fields are the columns

error: `str.extract` of an array of text is not built yet
 --> main.byn:4:25
  |
4 |     print(df.to_dict(), df["b"].str.extract("x"), DataFrame.merge(df, df))
  |                         ^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
  = note: there are `lower`, `upper`, `title`, `capitalize`, `strip`, `lstrip`, `rstrip`, `replace`, `contains`, `startswith`, `endswith`, `len`, `count`, `find`, `get` and `split(...).str.get(i)`; for any other work, go through the elements: `Array([name[:3] for name in names])`

error: `DataFrame` has no function `merge`
 --> main.byn:4:51
  |
4 |     print(df.to_dict(), df["b"].str.extract("x"), DataFrame.merge(df, df))
  |                                                   ^^^^^^^^^^^^^^^^^^^^^^^ not defined
  = note: it is a method: `left.merge(right, on="key")`"#
    );
}

/// Arithmetic, a comparison and `in` on a frame, and one number for a whole column, which
/// pandas writes into every row.
#[test]
fn a_whole_frame_has_no_operators() {
    let program = r#"
def main() -> None:
    df = DataFrame({"a": Array([1.0, 2.0])})
    print(df * 2.0, df > 1.0, "a" in df)
    df["a"] = 5.0
"#;
    assert_eq!(
        check_one(program),
        r#"error: `*` does not work on a whole `DataFrame`
 --> main.byn:3:11
  |
3 |     print(df * 2.0, df > 1.0, "a" in df)
  |           ^^^^^^^^ a frame
  = note: work on a column: `df["a"] * 2.0`, `df[df["a"] > 1.0]` for some rows, or `df.assign(a=df["a"] * 2.0)` for a new frame

error: `>` does not work on a whole `DataFrame`
 --> main.byn:3:23
  |
3 |     print(df * 2.0, df > 1.0, "a" in df)
  |                       ^^^^^^ a frame
  = note: work on a column: `df["a"] * 2.0`, `df[df["a"] > 1.0]` for some rows, or `df.assign(a=df["a"] * 2.0)` for a new frame

error: `in` does not work on a whole `DataFrame`
 --> main.byn:3:34
  |
3 |     print(df * 2.0, df > 1.0, "a" in df)
  |                                  ^^^^^^ a frame
  = note: ask for a column's name with `"a" in df.columns`, or for a value in one column with `1.5 in df["a"]`

error: a column holds `Array[f64, 1]`, found `f64`
 --> main.byn:4:15
  |
4 |     df["a"] = 5.0
  |               ^^^ one value
  = note: to set every row, assign to a slice of the column: `df["a"][:] = 5.0`"#
    );
}

/// `np`, `pd` and `plt` read with nothing imported, and two of pandas's names without its
/// prefix.
#[test]
fn prefixes_without_an_import_are_explained() {
    let program = r#"
def main() -> None:
    print(np.zeros(3), pd.read_csv("x.csv"), plt.axes())
    print(Series([1.0]), read_csv("x.csv"))
"#;
    assert_eq!(
        check_one(program),
        r#"error: undefined name `np`
 --> main.byn:2:11
  |
2 |     print(np.zeros(3), pd.read_csv("x.csv"), plt.axes())
  |           ^^ not defined in this scope
  = note: arrays are built in, so `Array.` stands for `np.`: write `Array.zeros`, and the compiler says so if Baryon does that another way (guide, "Coming from NumPy")

error: undefined name `pd`
 --> main.byn:2:24
  |
2 |     print(np.zeros(3), pd.read_csv("x.csv"), plt.axes())
  |                        ^^ not defined in this scope
  = note: `DataFrame` is built in, with no prefix: `DataFrame.read_csv(path)` for `pd.read_csv(path)` (guide, "A worked analysis with DataFrame")

error: undefined name `plt`
 --> main.byn:2:46
  |
2 |     print(np.zeros(3), pd.read_csv("x.csv"), plt.axes())
  |                                              ^^^ not defined in this scope
  = note: import it first: `import byplot as plt`

error: undefined name `Series`
 --> main.byn:3:11
  |
3 |     print(Series([1.0]), read_csv("x.csv"))
  |           ^^^^^^ not defined in this scope
  = note: a column is an array: `Array([1.0, 2.0])`

error: undefined name `read_csv`
 --> main.byn:3:26
  |
3 |     print(Series([1.0]), read_csv("x.csv"))
  |                          ^^^^^^^^ not defined in this scope
  = note: write `DataFrame.read_csv(path)`"#
    );
}

/// What a pandas program does to a column first: dates, bins, the angle of two columns, a column
/// of floats mapped through a dict, and masks joined with `and`.
#[test]
fn pandas_columns_get_their_own_notes() {
    let program = r#"
def main() -> None:
    df = DataFrame({"a": Array([1.0, 2.0]), "b": Array(["x", "y"]), "n": Array([1, 2])})
    a = df["a"].copy()
    df["d"] = to_datetime(df["b"])
    print(cut(a, [0.0, 1.0]), Array.arctan2(a, a), a.cov(a), a.where(a > 1.0, 0.0))
    print(df["a"].map({"x": 1}), df[df.a > 1.0 and df.n < 2], df[df.a > 1.0 or df.n < 2])
"#;
    assert_eq!(
        check_one(program),
        r#"error: undefined name `to_datetime`
 --> main.byn:4:15
  |
4 |     df["d"] = to_datetime(df["b"])
  |               ^^^^^^^^^^^ not defined in this scope
  = note: a date is a `datetime` of the module `datetime`: `Array([datetime.fromisoformat(day) for day in days])`, or `when: datetime` in the struct that `read_csv` reads

error: `DataFrame[a: f64, b: str, n: i64]` has no column `d`
 --> main.byn:4:8
  |
4 |     df["d"] = to_datetime(df["b"])
  |        ^^^ not a column
  = note: its columns are `a`, `b`, `n`
  = note: a new column makes a new frame, and `df` moves into it: write `with_d = df.assign(d=to_datetime(df["b"]))` and go on with `with_d`

error: `cut` without `labels=False` is not built yet
 --> main.byn:5:11
  |
5 |     print(cut(a, [0.0, 1.0]), Array.arctan2(a, a), a.cov(a), a.where(a > 1.0, 0.0))
  |           ^^^^^^^^^^^^^^^^^^ its intervals have no names
  = note: `labels=False` gives the number of each value's interval, and `map` names them: `cut(df["age"], [0, 18, 120], labels=False).map({0: "child", 1: "adult"})`

error: `Array` has no function `arctan2`
 --> main.byn:5:31
  |
5 |     print(cut(a, [0.0, 1.0]), Array.arctan2(a, a), a.cov(a), a.where(a > 1.0, 0.0))
  |                               ^^^^^^^^^^^^^^^^^^^ not defined
  = note: it is `atan2` of `math`: `from math import atan2`, then `atan2(y, x)`

error: `Array[f64, 1]` has no method `cov` taking these arguments
 --> main.byn:5:52
  |
5 |     print(cut(a, [0.0, 1.0]), Array.arctan2(a, a), a.cov(a), a.where(a > 1.0, 0.0))
  |                                                    ^^^^^^^^ not defined
  = note: it is in `stats`: `from stats import cov`, then `cov(a, b)`

error: `Array[f64, 1]` has no method `where` taking these arguments
 --> main.byn:5:62
  |
5 |     print(cut(a, [0.0, 1.0]), Array.arctan2(a, a), a.cov(a), a.where(a > 1.0, 0.0))
  |                                                              ^^^^^^^^^^^^^^^^^^^^^ not defined
  = note: write `Array.where(a > 1.0, a, 0.0)`: `a` where the mask is true, `0.0` elsewhere

error: `Array[f64, 1]` has no method `map` taking these arguments
 --> main.byn:6:11
  |
6 |     print(df["a"].map({"x": 1}), df[df.a > 1.0 and df.n < 2], df[df.a > 1.0 or df.n < 2])
  |           ^^^^^^^^^^^^^^^^^^^^^ not defined
  = note: call the function on the array, `sqrt(a)`, or on each element: `Array([f(x) for x in a])`; `map` takes a dict for an array of whole numbers, `bool`s or `str`

error: `and` needs `bool` operands, found `Array[bool, 1]`
 --> main.byn:6:37
  |
6 |     print(df["a"].map({"x": 1}), df[df.a > 1.0 and df.n < 2], df[df.a > 1.0 or df.n < 2])
  |                                     ^^^^^^^^^^ not a `bool`
  = note: join masks with `&`, each in brackets: `(a > 1.0) & (a < 2.0)`

error: `and` needs `bool` operands, found `Array[bool, 1]`
 --> main.byn:6:52
  |
6 |     print(df["a"].map({"x": 1}), df[df.a > 1.0 and df.n < 2], df[df.a > 1.0 or df.n < 2])
  |                                                    ^^^^^^^^ not a `bool`
  = note: join masks with `&`, each in brackets: `(a > 1.0) & (a < 2.0)`

error: a `DataFrame` is indexed by a column's name, a row's number, a mask or a slice, found `bool`
 --> main.byn:6:37
  |
6 |     print(df["a"].map({"x": 1}), df[df.a > 1.0 and df.n < 2], df[df.a > 1.0 or df.n < 2])
  |                                     ^^^^^^^^^^^^^^^^^^^^^^^ does not choose a column or rows
  = note: write a column's name as a string literal, `df["price"]`, a row's number, `df[0]`, a mask, an `Array[bool, 1]` such as `df[df.price > 100.0]`, or a slice, `df[1:3]`

error: `or` needs `bool` operands, found `Array[bool, 1]`
 --> main.byn:6:66
  |
6 |     print(df["a"].map({"x": 1}), df[df.a > 1.0 and df.n < 2], df[df.a > 1.0 or df.n < 2])
  |                                                                  ^^^^^^^^^^ not a `bool`
  = note: join masks with `|`, each in brackets: `(a < 1.0) | (a > 2.0)`

error: `or` needs `bool` operands, found `Array[bool, 1]`
 --> main.byn:6:80
  |
6 |     print(df["a"].map({"x": 1}), df[df.a > 1.0 and df.n < 2], df[df.a > 1.0 or df.n < 2])
  |                                                                                ^^^^^^^^ not a `bool`
  = note: join masks with `|`, each in brackets: `(a < 1.0) | (a > 2.0)`

error: a `DataFrame` is indexed by a column's name, a row's number, a mask or a slice, found `bool`
 --> main.byn:6:66
  |
6 |     print(df["a"].map({"x": 1}), df[df.a > 1.0 and df.n < 2], df[df.a > 1.0 or df.n < 2])
  |                                                                  ^^^^^^^^^^^^^^^^^^^^^^ does not choose a column or rows
  = note: write a column's name as a string literal, `df["price"]`, a row's number, `df[0]`, a mask, an `Array[bool, 1]` such as `df[df.price > 100.0]`, or a slice, `df[1:3]`"#
    );
}

/// The methods of a grouping and of a whole frame that are not built.
#[test]
fn pandas_groups_get_their_own_notes() {
    let program = r#"
def main() -> None:
    df = DataFrame({"a": Array([1.0, 2.0]), "b": Array(["x", "y"]), "n": Array([1, 2])})
    print(df.groupby("b").apply(len), df.groupby("b")["a"].rolling(3).mean())
    print(df.groupby("b").agg({"a": ["sum", "mean"]}), df.isna(), df.sample(2))
"#;
    assert_eq!(
        check_one(program),
        r#"error: `apply` of the groups of a `DataFrame` is not built yet
 --> main.byn:3:27
  |
3 |     print(df.groupby("b").apply(len), df.groupby("b")["a"].rolling(3).mean())
  |                           ^^^^^ not a reduction
  = note: loop over the groups, `for key, rows in df.groupby("b"):`, with `rows` a frame of one group; a sum or a mean of a column needs no loop: `df.groupby("b")["a"].sum()`

error: `rolling` of the groups of a `DataFrame` is not built yet
 --> main.byn:3:60
  |
3 |     print(df.groupby("b").apply(len), df.groupby("b")["a"].rolling(3).mean())
  |                                                            ^^^^^^^ not a reduction
  = note: work on the values of each group by a function: `df.groupby("b")["a"].transform(lambda s: s.rolling(3).mean())`

error: a reduction of `agg` is written as a string literal
 --> main.byn:4:37
  |
4 |     print(df.groupby("b").agg({"a": ["sum", "mean"]}), df.isna(), df.sample(2))
  |                                     ^^^^^^^^^^^^^^^ not a string literal
  = note: for several, name each column of the result: `df.groupby("b").agg(low=("a", "min"), high=("a", "max"))`

error: a `DataFrame` has no method `isna` yet
 --> main.byn:4:56
  |
4 |     print(df.groupby("b").agg({"a": ["sum", "mean"]}), df.isna(), df.sample(2))
  |                                                        ^^^^^^^^^ not defined yet
  = note: `df.count()` gives how many values each column has; to ask one column, write `df["a"].isna()`: one of floats, or one that may hold `None`

error: a `DataFrame` has no method `sample` yet
 --> main.byn:4:67
  |
4 |     print(df.groupby("b").agg({"a": ["sum", "mean"]}), df.isna(), df.sample(2))
  |                                                                   ^^^^^^^^^^^^ not defined yet
  = note: take rows by their numbers, drawn with `random`: `df.take([4, 0, 2])`"#
    );
}
