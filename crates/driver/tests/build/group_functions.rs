//! `transform` with a function of the program (roadmap 3.13.69), built and run:
//! `df.groupby("shop")["sold"].transform(lambda s: s - s.mean())`.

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
