//! The product and the quantile of each group, and the products so far inside each (roadmap
//! 3.13.61), built and run: `df.groupby("key").prod()`, `quantile(0.9)`, `cumprod()` and
//! `transform("prod")`, with missing values and keys. pandas 3.1.2 gives the same numbers for the
//! same lines.

use super::time_columns::run;
use super::{baryon_build, package, stderr};
use std::process::Command;

/// The program of `products_and_quantiles_of_groups_are_those_of_pandas`.
const PROGRAM: &str = r#"
from math import nan


def main() -> None:
    maybe: list[int | None] = [2, 3, None, None, 7, None, 11]
    holes: list[f64 | None] = [1.5, None, 2.5, 1.5, 2.5, 1.5, None]
    df = DataFrame(
        {
            "k": Array(["x", "y", "x", "y", "x", "z", "x"]),
            "j": Array(holes),
            "i": Array([1, 2, 3, 4, -5, 6, 7]),
            "f": Array([1.5, nan, 2.5, 0.1, nan, nan, 3.7]),
            "o": Array(maybe),
            "b": Array([True, False, True, True, True, False, True]),
        }
    )
    print(df.groupby("k").prod())
    print(df.groupby("k")[["i", "f", "o"]].quantile(0.3))
    print(df.groupby("k", sort=False)["f"].quantile())
    print(df.groupby(["j", "k"])[["i", "f", "o"]].quantile(q=0.75))
    print(df.groupby("j")[["i", "f", "o"]].prod())
    print(df.groupby("k").agg(p=("f", "prod"), q=("o", "prod"), m=("i", "mean")))
    print(
        df[["k", "i"]].assign(
            a=df.groupby("k")["f"].cumprod(),
            c=df.groupby("k")["i"].cumprod(),
            d=df.groupby("j")["i"].cumprod(),
            e=df.groupby("k")["o"].cumprod(),
            g=df.groupby("k")["i"].transform("prod"),
            h=df.groupby("j")["i"].transform("prod"),
        )
    )
    none = df[df["i"] > 9]
    print(len(none.groupby("k")["f"].quantile()), none.groupby("k")["f"].cumprod())
    # Long columns are reduced on every core.
    rows = 60000
    long = DataFrame({"k": Array.arange(rows) % 3, "v": Array.arange(rows).astype(f64)})
    print(long.groupby("k")["v"].quantile(0.9), long.groupby("k")["v"].prod()["v"][0])
"#;

/// What [`PROGRAM`] prints.
const PRINTED: &str = r"   k      j    i       f    o  b
0  x  9.375 -105  13.875  154  1
1  y  1.500    8   0.100    3  0
2  z  1.500    6   1.000    1  0
   k    i    f    o
0  x  0.4  2.1  5.0
1  y  2.6  0.1  3.0
2  z  6.0  NaN  NaN
   k    f
0  x  2.5
1  y  0.1
2  z  NaN
     j  k    i    f    o
0  1.5  x  1.0  1.5  2.0
1  1.5  y  4.0  0.1  NaN
2  1.5  z  6.0  NaN  NaN
3  2.5  x  1.0  2.5  7.0
     j   i     f  o
0  1.5  24  0.15  2
1  2.5 -15  2.50  7
   k       p    q    m
0  x  13.875  154  1.5
1  y   0.100    3  3.0
2  z   1.000    1  6.0
   k  i       a    c     d      e    g     h
0  x  1   1.500    1   1.0    2.0 -105  24.0
1  y  2     NaN    2   NaN    3.0    8   NaN
2  x  3   3.750    3   3.0    NaN -105 -15.0
3  y  4   0.100    8   4.0    NaN    8  24.0
4  x -5     NaN  -15 -15.0   14.0 -105 -15.0
5  z  6     NaN    6  24.0    NaN    6  24.0
6  x  7  13.875 -105   NaN  154.0 -105   NaN
0 []
   k        v
0  0  53997.3
1  1  53998.3
2  2  53999.3 0.0
";

/// Each on whole numbers, floats with NaN, a column that may hold `None`, keys that may be missing,
/// two keys, a frame with no rows and one long enough for every core.
#[test]
fn products_and_quantiles_of_groups_are_those_of_pandas() {
    let (printed, _) = run("frame_products", PROGRAM, &[], &[]).unwrap();
    assert_eq!(printed, PRINTED);
}

/// The program of `a_fraction_outside_0_to_1_stops_the_program`.
const OUTSIDE: &str = r#"
def main() -> None:
    df = DataFrame({"k": Array([1, 1]), "v": Array([1.0, 2.0])})
    print(df.groupby("k")["v"].quantile(1.5))
"#;

/// The fraction of a quantile is one from 0 to 1, and another panics with pandas's message.
#[test]
fn a_fraction_outside_0_to_1_stops_the_program() -> std::io::Result<()> {
    let directory = package("frame_products_outside", &[("main.byn", OUTSIDE)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    let error = stderr(&ran);
    let message = "Each 'q' must be between 0 and 1. Got '1.5' instead";
    assert!(!ran.status.success() && error.contains(message), "{error}");
    Ok(())
}
