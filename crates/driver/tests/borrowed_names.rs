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
    print(Array.empty(3), Array.hsplit(a, 2), Array.velocity(a))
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
4 |     print(Array.empty(3), Array.hsplit(a, 2), Array.velocity(a))
  |           ^^^^^^^^^^^^^^ not defined
  = note: every new array is filled: `Array.zeros(3)`, or `Array.zeros(a.shape)` for one of another's shape

error: `Array` has no function `hsplit`
 --> main.byn:4:27
  |
4 |     print(Array.empty(3), Array.hsplit(a, 2), Array.velocity(a))
  |                           ^^^^^^^^^^^^^^^^^^ not defined
  = note: take each part with a slice: `m[:, :2]` for columns and `m[:2, :]` for rows

error: `Array` has no function `velocity`
 --> main.byn:4:47
  |
4 |     print(Array.empty(3), Array.hsplit(a, 2), Array.velocity(a))
  |                                               ^^^^^^^^^^^^^^^^^ not defined
  = note: arrays are created with `Array.zeros`, `Array.ones`, `Array.fill`, `Array(values)`, `Array.fromfile`, `Array.loadtxt` or `Array.load`"
    );
}

/// `dtype`, and methods of `NumPy`'s arrays and of pandas's columns.
#[test]
fn array_attributes_and_methods_say_what_to_write() {
    let program = r"
def main() -> None:
    a = Array([1.0, 2.0])
    print(a.dtype, a.ravel(), a.tolist(), a.median())
";
    assert_eq!(
        check_one(program),
        r"error: `Array[f64, 1]` has no attribute `dtype`
 --> main.byn:3:11
  |
3 |     print(a.dtype, a.ravel(), a.tolist(), a.median())
  |           ^^^^^^^ not defined
  = note: the element type is part of the array's type, which the compiler knows: it is in the name `Array[f64, 1]`; `a.astype(f32)` converts

error: `Array[f64, 1]` has no method `ravel` taking these arguments
 --> main.byn:3:20
  |
3 |     print(a.dtype, a.ravel(), a.tolist(), a.median())
  |                    ^^^^^^^^^ not defined
  = note: write `a.flatten()`, a copy of `a` as one row of numbers

error: `Array[f64, 1]` has no method `tolist` taking these arguments
 --> main.byn:3:31
  |
3 |     print(a.dtype, a.ravel(), a.tolist(), a.median())
  |                               ^^^^^^^^^^ not defined
  = note: write `[x for x in a]`

error: `Array[f64, 1]` has no method `median` taking these arguments
 --> main.byn:3:43
  |
3 |     print(a.dtype, a.ravel(), a.tolist(), a.median())
  |                                           ^^^^^^^^^^ not defined
  = note: it is in `stats`: `from stats import median, quantile`, then `median(a)`"
    );
}

/// The rank by `len(a.shape)`, the elements at the positions `nonzero` gives, and whole numbers
/// saved as text.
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
        r#"error: `len` of `tuple[i64, i64]` is not built yet
 --> main.byn:3:15
  |
3 |     print(len(m.shape))
  |               ^^^^^^^ not built yet
  = note: a tuple's length is part of its type, so write the number; an array's number of dimensions is `a.ndim`

error: an index must be an integer, found `tuple[Array[i64, 1], Array[i64, 1]]`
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
    print(df.nlargest(1, "a"), df["b"].str.extract("x"), DataFrame.merge(df, df))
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

error: a `DataFrame` has no method `nlargest` yet
 --> main.byn:4:11
  |
4 |     print(df.nlargest(1, "a"), df["b"].str.extract("x"), DataFrame.merge(df, df))
  |           ^^^^^^^^^^^^^^^^^^^ not defined yet
  = note: sort and take the first rows: `df.sort_values("a", ascending=False).head(3)`

error: `str.extract` of an array of text is not built yet
 --> main.byn:4:32
  |
4 |     print(df.nlargest(1, "a"), df["b"].str.extract("x"), DataFrame.merge(df, df))
  |                                ^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
  = note: there are `lower`, `upper`, `title`, `capitalize`, `strip`, `lstrip`, `rstrip`, `replace`, `contains`, `startswith`, `endswith`, `len`, `count`, `find`, `get` and `split(...).str.get(i)`; for any other work, go through the elements: `Array([name[:3] for name in names])`

error: `DataFrame` has no function `merge`
 --> main.byn:4:58
  |
4 |     print(df.nlargest(1, "a"), df["b"].str.extract("x"), DataFrame.merge(df, df))
  |                                                          ^^^^^^^^^^^^^^^^^^^^^^^ not defined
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
  = note: to set every row, assign to a slice of the column: `df["a"][:] = ...`"#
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
