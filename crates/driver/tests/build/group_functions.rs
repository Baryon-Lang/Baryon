//! `transform` with a function of the program (roadmap 3.13.69), built and run:
//! `df.groupby("shop")["sold"].transform(lambda s: s - s.mean())`, and `agg` of one chosen column
//! (roadmap 3.13.75).

use super::time_columns::run;
use super::{baryon_build, package, stderr};
use std::process::Command;

/// The program of `a_function_is_worked_out_for_each_group`.
const PROGRAM: &str = r#"from math import nan


class Sale(Struct):
    shop: str
    sold: i64
    price: f64
    left: i64 | None


def ranged(values: Array[f64, 1]) -> Array[f64, 1]:
    low, high = values.min(), values.max()
    return (values - low) / (high - low)


def spread(values: Array[i64, 1]) -> i64:
    return values.max() - values.min()


def told(values: Array[i64, 1]) -> bool:
    print("group of", values)
    return len(values) > 2


def main() -> None:
    df = DataFrame(
        [
            Sale("b", 3, 1.0, 4),
            Sale("a", 1, 2.5, None),
            Sale("b", 2, nan, 6),
            Sale("a", 5, 4.0, 1),
            Sale("b", 4, 2.0, None),
            Sale("a", 2, 3.0, 9),
        ]
    )
    print(df.groupby("shop")["sold"].transform(lambda s: s - s.mean()))
    print(df.groupby("shop")["sold"].transform(lambda s: s.rolling(2).mean()))
    print(df.groupby("shop")["sold"].transform(lambda s: s.rolling(2, min_periods=1).sum()))
    print(df.groupby("shop")["sold"].transform(lambda s: s.ewm(span=2).mean()))
    print(df.groupby("shop")["sold"].transform(lambda s: s.max() - s))
    print(df.groupby("shop")["sold"].transform(lambda s: s == s.max()))
    print(df.groupby("shop")["price"].transform(lambda s: s.fillna(s.median())))
    print(df.groupby("shop")["price"].transform(lambda s: s.shift(1).fillna(0.0)))
    print(df.groupby("shop")["left"].transform(lambda s: s.fillna(-1.0)))
    print(df.groupby("shop")["left"].transform(lambda s: s.quantile(0.5)))
    print(df.groupby("shop")["sold"].transform(lambda s: len(s)))
    print(df.groupby("shop")["sold"].transform(lambda s: (s - s.mean()) / s.astype(f64).std(ddof=1)))
    scale = 10
    print(df.groupby("shop")["sold"].transform(func=lambda s: s * scale))
    print(df.groupby("shop")["sold"].transform(spread))
    whole = df.copy().assign(price=df["price"].fillna(1.5))
    print(whole.groupby("shop").price.transform(ranged))
    print(df.groupby(["shop", "sold"])["price"].transform(lambda s: s * 2.0))
    print(df.groupby("left")["price"].transform(lambda s: s + 1.0))
    print(whole[whole.groupby("shop")["sold"].transform(lambda s: s == s.max())])
    none = df[0:0].copy()
    print(none.groupby("shop")["sold"].transform(lambda s: s * 2))
    print(df.groupby("shop")["sold"].transform(told))
"#;

/// What [`PROGRAM`] prints: pandas 3.1.2's numbers for the same functions.
const PRINTED: &str = "[ 0.         -1.66666667 -1.          2.33333333  1.         -0.66666667]
[nan nan 2.5 3.  3.  3.5]
[3. 1. 5. 6. 6. 7.]
[3.         1.         2.25       4.         3.46153846 2.61538462]
[1 4 2 0 0 3]
[False False False  True  True False]
[1.  2.5 1.5 4.  2.  3. ]
[0.  0.  1.  2.5 0.  4. ]
[ 4. -1.  6.  1. -1.  9.]
[5. 5. 5. 5. 5. 5.]
[3 3 3 3 3 3]
[ 0.         -0.80064077 -1.          1.12089708  1.         -0.32025631]
[30 10 20 50 40 20]
[2 4 2 4 2 4]
[0.         0.         0.5        1.         1.         0.33333333]
[ 2.  5. nan  8.  4.  6.]
[ 2. nan nan  5. nan  4.]
  shop  sold  price  left
0    a     5    4.0     1
1    b     4    2.0  <NA>
[]
group of [1 5 2]
group of [3 2 4]
[ True  True  True  True  True  True]
";

/// Lambdas and functions that give an array or one value, of whole numbers, floats and `bool`s;
/// windows and weights inside groups; a captured variable; a column with NaN and one with `None`;
/// two keys, a key that may be missing, and a frame without rows. The groups come in the order of
/// their keys.
#[test]
fn a_function_is_worked_out_for_each_group() {
    let (printed, _) = run("group_functions", PROGRAM, &[], &[]).unwrap();
    assert_eq!(printed, PRINTED);
}

/// The program of `an_array_of_another_length_panics`.
const SHORT: &str = r#"
def main() -> None:
    df = DataFrame({"k": Array(["a", "b", "a"]), "n": Array([1, 2, 3])})
    print(df.groupby("k")["n"].transform(lambda s: s[1:].copy()))
"#;

/// An array that is not as long as its group has no rows to go to, as pandas raises.
#[test]
fn an_array_of_another_length_panics() -> std::io::Result<()> {
    let directory = package("group_functions_short", &[("main.byn", SHORT)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    let error = stderr(&ran);
    let expected = "the function of `transform` gave 1 values for a group of 2 rows";
    assert!(!ran.status.success() && error.contains(expected), "{error}");
    Ok(())
}

/// The program of `agg_reduces_one_column_by_names_or_by_a_function`.
const REDUCED: &str = r#"from math import nan


def spread(values: Array[f64, 1]) -> f64:
    return values.max() - values.min()


def main() -> None:
    df = DataFrame(
        {
            "shop": Array(["north", "south", "north", "south", "north", "east"]),
            "kind": Array([1, 1, 2, 1, 1, 2]),
            "sold": Array([3, 1, 2, 5, 4, 7]),
            "price": Array([1.0, nan, 3.0, 4.0, 2.5, 8.0]),
            "name": Array(["a", "b", "c", "d", "e", "f"]),
        }
    )
    print(df.groupby("shop")["price"].agg("mean"))
    print(df.groupby("shop")["sold"].agg(["mean", "std", "max", "size", "nunique", "first"]))
    print(df.groupby("shop").sold.agg(["count"]))
    print(df.groupby("shop")["name"].agg(["min", "count"]))
    print(df.groupby("shop")["sold"].agg(lambda s: s.max() - s.min()))
    print(df.groupby(["shop", "kind"])["price"].agg(lambda s: s.dropna().size))
    print(df.groupby("kind")["price"].apply(spread))
    print(df.groupby("shop", sort=False)["sold"].agg(lambda s: f64(s[0]) / f64(s.sum())))
    print(df.groupby("shop", sort=False)["sold"].agg(["sum", "min"]))
    print(df.groupby("shop").price.agg(lambda s: (s > 2.0).any()))
    keys: Array[str | None, 1] = Array(["x", None, "x", "y", None, "y"])
    counts: Array[i64 | None, 1] = Array([1, 2, None, 4, 5, None])
    gaps = DataFrame({"k": keys, "v": counts, "w": Array([1, 2, 3, 4, 5, 6]).astype(i32)})
    print(gaps.groupby("k")["v"].agg(lambda s: s.dropna().sum()))
    print(gaps.groupby("k")["w"].agg(lambda s: s[-1]))
    print(gaps.groupby("k")["v"].agg(["sum", "max"]))
    print(len(df[df["sold"] > 99].groupby("shop")["price"].agg(lambda s: s.mean())))
    least = 2
    print(df.groupby("kind")["sold"].agg(lambda s: len(s) > least))
"#;

/// What [`REDUCED`] prints: pandas 3.1.2's numbers, with the floats that a function gives for a
/// column that may hold `None`.
const REDUCED_PRINTED: &str = "    shop     price
0   east  8.000000
1  north  2.166667
2  south  4.000000
    shop  mean       std  max  size  nunique  first
0   east   7.0       NaN    7     1        1      7
1  north   3.0  1.000000    4     3        3      3
2  south   3.0  2.828427    5     2        2      1
    shop  count
0   east      1
1  north      3
2  south      2
    shop min  count
0   east   f      1
1  north   a      3
2  south   b      2
    shop  sold
0   east     0
1  north     2
2  south     4
    shop  kind  price
0   east     2      1
1  north     1      2
2  north     2      1
3  south     1      1
   kind  price
0     1    NaN
1     2    5.0
    shop      sold
0  north  0.333333
1  south  0.166667
2   east  1.000000
    shop  sum  min
0  north    9    2
1  south    6    1
2   east    7    7
    shop  price
0   east   True
1  north   True
2  south   True
   k    v
0  x  1.0
1  y  4.0
   k  w
0  x  3
1  y  6
   k  sum  max
0  x    1    1
1  y    4    4
0
   kind   sold
0     1   True
1     2  False
";

/// `agg` with a name, a list of names, a lambda and a function; a `bool` for each group; a captured
/// variable; `sort=False`; columns with NaN and with `None`; one key, two, and one that may be
/// missing; and no rows.
#[test]
fn agg_reduces_one_column_by_names_or_by_a_function() {
    let (printed, _) = run("group_column_agg", REDUCED, &[], &[]).unwrap();
    assert_eq!(printed, REDUCED_PRINTED);
}

/// The program of `agg_by_name_takes_functions`.
const NAMED: &str = r#"from math import nan


def spread(values: Array[f64, 1]) -> f64:
    return values.max() - values.min()


def ranged(values: Array[i64, 1]) -> i64:
    return values.max() - values.min()


def many(values: Array[i64, 1]) -> bool:
    return len(values) > 2


def share(values: Array[i64, 1]) -> f64:
    return f64(values[0]) / f64(values.sum())


def latest(values: Array[i64, 1]) -> i64:
    return values[-1]


def main() -> None:
    df = DataFrame(
        {
            "shop": Array(["north", "south", "north", "south", "north", "east"]),
            "sold": Array([3, 1, 2, 5, 4, 7]),
            "price": Array([1.0, nan, 3.0, 4.0, 2.5, 8.0]),
            "name": Array(["a", "b", "c", "d", "e", "f"]),
        }
    )
    print(
        df.groupby("shop").agg(
            total=("sold", "sum"),
            range=("sold", ranged),
            spread=("price", spread),
            kinds=("name", "nunique"),
            many=("sold", many),
            first=("name", "first"),
            middle=("price", "median"),
        )
    )
    print(df.groupby("shop", sort=False).agg(rows=("sold", "size"), share=("sold", share)))
    print(df.groupby(["shop", "name"]).agg(last=("sold", latest))[:2])
"#;

/// What [`NAMED`] prints: pandas 3.1.2's frames.
const NAMED_PRINTED: &str = "    shop  total  range  spread  kinds   many first  middle
0   east      7      0     0.0      1  False     f     8.0
1  north      9      2     2.0      3   True     a     2.5
2  south      6      4     NaN      2  False     b     4.0
    shop  rows     share
0  north     3  0.333333
1  south     2  0.166667
2   east     1  1.000000
    shop name  last
0   east    f     7
1  north    a     3
";

/// `agg(spread=("price", spread))` (roadmap 3.13.77): functions beside reductions of numbers and
/// text, which then read sorted rows; a `bool`; `sort=False`; and two keys.
#[test]
fn agg_by_name_takes_functions() {
    let (printed, _) = run("group_named_functions", NAMED, &[], &[]).unwrap();
    assert_eq!(printed, NAMED_PRINTED);
}
