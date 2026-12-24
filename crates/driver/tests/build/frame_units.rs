//! Frames whose columns have units, built and run (roadmap 4.2.6.3, decision 0100): what each
//! operation on a frame does to a column of quantities, and how such a frame prints.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns what it printed.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<String> {
    let program = program.strip_prefix('\n').unwrap_or(program);
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// Reads, filters, picks and changes the rows and the columns of a frame with a unit.
const ROWS: &str = r#"
from astrobaryon import units as u


class Star(Struct):
    name: str
    d: Quantity[u.pc]
    m: Quantity[u.mag]


def main():
    stars = DataFrame([
        Star("a", 3.0 * u.pc, 1.5 * u.mag),
        Star("b", 1.0 * u.kpc, 2.5 * u.mag),
        Star("c", 5.0 * u.pc, 0.5 * u.mag),
    ])
    print(stars)
    print(stars.d, stars.d.sum(), stars.d[1], stars[2].d)
    for star in stars.itertuples():
        print(star.name, star.d.to(u.kpc))
    print(stars[stars.d > 0.004 * u.kpc].name)
    print(stars[1:].d, stars.head(1).d)
    print(stars.sort_values("d", ascending=False).d)
    print(stars[["d"]])
    print(stars.copy().rename(columns={"d": "far"}).far)
    stars.d = Array([1.0, 2.0, 3.0]) * u.kpc
    print(stars.copy().assign(half=stars.d / 2.0, one=1.0 * u.km))
    made: DataFrame[Star] = DataFrame({
        "name": Array(["x"]),
        "d": Array([1.0]) * u.kpc,
        "m": Array([1.0]) * u.mag,
    })
    print(concat([stars, made]).d)
    print(DataFrame({"area": Array([4.0]) * u.pix, "label": Array([7])}))
"#;

/// What [`ROWS`] prints.
const ROWS_PRINTED: &str = "  name       d    m
            pc  mag
0    a     3.0  1.5
1    b  1000.0  2.5
2    c     5.0  0.5
[   3. 1000.    5.] pc 1008.0 pc 1000.0 pc 5.0 pc
a 0.003 kpc
b 1.0 kpc
c 0.005 kpc
['b' 'c']
[1000.    5.] pc [3.] pc
[1000.    5.    3.] pc
        d
       pc
0     3.0
1  1000.0
2     5.0
[   3. 1000.    5.] pc
  name       d    m    half  one
            pc  mag      pc   km
0    a  1000.0  1.5   500.0  1.0
1    b  2000.0  2.5  1000.0  1.0
2    c  3000.0  0.5  1500.0  1.0
[1000. 2000. 3000. 1000.] pc
   area  label
    pix       
0   4.0      7
";

/// Every operation that keeps a column keeps its unit; a quantity of the same kind is converted.
#[test]
fn rows_and_columns_keep_the_unit() -> io::Result<()> {
    assert_eq!(run("frame-units-rows", ROWS)?, ROWS_PRINTED);
    Ok(())
}

/// Groups and joins frames with a unit.
const GROUPS: &str = r#"
from astrobaryon import units as u


class Star(Struct):
    kind: i64
    d: Quantity[u.pc]


class Kind(Struct):
    kind: i64
    limit: Quantity[u.Jy]


def main():
    stars = DataFrame([Star(1, 3.0 * u.pc), Star(2, 9.0 * u.pc), Star(1, 5.0 * u.pc)])
    print(stars.groupby("kind").agg(
        total=("d", "sum"),
        mean=("d", "mean"),
        least=("d", "min"),
        most=("d", "max"),
        first=("d", "first"),
        last=("d", "last"),
        middle=("d", "median"),
    ))
    print(stars.groupby("kind").agg(
        spread=("d", "std"),
        variance=("d", "var"),
        count=("d", "count"),
        different=("d", "nunique"),
    ))
    print(stars.groupby("kind").mean())
    print(stars.groupby("d").agg(count=("kind", "count")))
    for kind, part in stars.groupby("kind"):
        print(kind, part.d)
    kinds = DataFrame([Kind(1, 2.0 * u.Jy)])
    print(stars.merge(kinds, on="kind"))
"#;

/// What [`GROUPS`] prints.
const GROUPS_PRINTED: &str = "   kind  total  mean  least  most  first  last  middle
            pc    pc     pc    pc     pc    pc      pc
0     1    8.0   4.0    3.0   5.0    3.0   5.0     4.0
1     2    9.0   9.0    9.0   9.0    9.0   9.0     9.0
   kind    spread  variance  count  different
               pc       pc2                  
0     1  1.414214       2.0      2          2
1     2       NaN       NaN      1          1
   kind    d
          pc
0     1  4.0
1     2  9.0
     d  count
    pc       
0  3.0      1
1  5.0      1
2  9.0      1
1 [3. 5.] pc
2 [9.] pc
   kind    d  limit
          pc     Jy
0     1  3.0    2.0
1     1  5.0    2.0
";

/// A group's sum, mean, extremes and spread have the column's unit, its variance the square, and
/// its counts none; an inner join keeps the units of both frames.
#[test]
fn groups_and_joins_keep_the_unit() -> io::Result<()> {
    assert_eq!(run("frame-units-groups", GROUPS)?, GROUPS_PRINTED);
    Ok(())
}

/// Joins and stacks frames whose columns differ, so that values with a unit are missing.
const GAPS: &str = r#"
from astrobaryon import units as u


class Optical(Struct):
    name: str
    magnitude: Quantity[u.mag]


class Xray(Struct):
    name: str
    log_x: f64
    flux: Quantity[u.Jy]


def main():
    optical = DataFrame([Optical("M31", 17.0 * u.mag), Optical("M82", 16.2 * u.mag)])
    xray = DataFrame([Xray("M82", 45.0, 2.0 * u.Jy), Xray("NGC3516", 42.1, 1.0 * u.Jy)])
    print(optical.merge(xray, on="name", how="left"))
    print(optical.merge(xray, on="name", how="right"))
    print(optical.merge(xray, on="name", how="outer"))
    print(concat([optical, xray, optical], join="outer"))
    print(concat([optical, xray], join="inner"))
    print(concat([optical, xray.rename(columns={"name": "source"})], axis=1))
    print(concat([optical, optical], axis=0, ignore_index=True))
"#;

/// What [`GAPS`] prints.
const GAPS_PRINTED: &str = "  name  magnitude  log_x  flux
              mag           Jy
0  M31       17.0   <NA>   NaN
1  M82       16.2   45.0   2.0
      name  magnitude  log_x  flux
                  mag           Jy
0      M82       16.2   45.0   2.0
1  NGC3516        NaN   42.1   1.0
      name  magnitude  log_x  flux
                  mag           Jy
0      M31       17.0   <NA>   NaN
1      M82       16.2   45.0   2.0
2  NGC3516        NaN   42.1   1.0
      name  magnitude  log_x  flux
                  mag           Jy
0      M31       17.0   <NA>   NaN
1      M82       16.2   <NA>   NaN
2      M82        NaN   45.0   2.0
3  NGC3516        NaN   42.1   1.0
4      M31       17.0   <NA>   NaN
5      M82       16.2   <NA>   NaN
      name
0      M31
1      M82
2      M82
3  NGC3516
  name  magnitude   source  log_x  flux
              mag                    Jy
0  M31       17.0      M82   45.0   2.0
1  M82       16.2  NGC3516   42.1   1.0
  name  magnitude
              mag
0  M31       17.0
1  M82       16.2
2  M31       17.0
3  M82       16.2
";

/// A value with a unit that a join or a stack leaves out is NaN, and one without is `None`.
#[test]
fn joins_and_stacks_leave_nan_for_a_missing_quantity() -> io::Result<()> {
    assert_eq!(run("frame-units-gaps", GAPS)?, GAPS_PRINTED);
    Ok(())
}
