//! `df.info()`, and the shape of columns of text and of columns with missing values (roadmap
//! 3.13.39), built and run.

use super::examples::prints;
use std::io;

/// `df.info()` leaves `None` and NaN out of each column's count, whatever the column holds, as
/// pandas 3.1.2 counts, and keeps the frame.
#[test]
fn info_counts_the_values_that_are_there() -> io::Result<()> {
    let program = "\
from math import nan

class Passenger(Struct):
    name: str
    age: f64 | None
    cabin: str | None
    fare: f64
    siblings: i32
    alive: bool | None

def main():
    passengers: DataFrame[Passenger] = DataFrame({
        \"name\": [\"Braund\", \"Cumings\", \"Heikkinen\"],
        \"age\": [22.0, nan, None],
        \"cabin\": [None, \"C85\", None],
        \"fare\": [7.25, nan, 7.925],
        \"siblings\": Array([1, 1, 0]).astype(i32),
        \"alive\": [False, True, None],
    })
    passengers.info()
    passengers[passengers[\"fare\"] > 100.0].info()
    passengers.groupby(\"alive\").agg(fares=(\"fare\", \"sum\")).info()
    print(passengers.shape)
";
    let expected = "\
DataFrame: 3 rows
Data columns (total 6 columns):
 #   Column    Non-Null Count  Dtype
---  ------    --------------  -----
 0   name      3 non-null      str
 1   age       1 non-null      f64 | None
 2   cabin     1 non-null      str | None
 3   fare      2 non-null      f64
 4   siblings  3 non-null      i32
 5   alive     2 non-null      bool | None
dtypes: bool | None(1), f64(1), f64 | None(1), i32(1), str(1), str | None(1)
DataFrame: 0 rows
Data columns (total 6 columns):
 #   Column    Non-Null Count  Dtype
---  ------    --------------  -----
 0   name      0 non-null      str
 1   age       0 non-null      f64 | None
 2   cabin     0 non-null      str | None
 3   fare      0 non-null      f64
 4   siblings  0 non-null      i32
 5   alive     0 non-null      bool | None
dtypes: bool | None(1), f64(1), f64 | None(1), i32(1), str(1), str | None(1)
DataFrame: 2 rows
Data columns (total 2 columns):
 #   Column  Non-Null Count  Dtype
---  ------  --------------  -----
 0   alive   2 non-null      bool | None
 1   fares   2 non-null      f64
dtypes: bool | None(1), f64(1)
(3, 6)
";
    prints("info_counts_the_values_that_are_there", program, expected)
}

/// The numbers and names of eleven columns line up.
#[test]
fn many_columns_line_up() -> io::Result<()> {
    let program = "\
def main():
    df = DataFrame({\"a\": [1, 2], \"b\": 1.0, \"c\": 1.0, \"d\": True, \"e\": 1.0, \"f\": 1.0, \"g\": \"x\",
        \"h\": 1.0, \"i\": 1.0, \"j\": 1.0, \"a_long_name\": 1.0})
    df.info()
";
    let expected = "\
DataFrame: 2 rows
Data columns (total 11 columns):
 #   Column       Non-Null Count  Dtype
---  ------       --------------  -----
 0   a            2 non-null      i64
 1   b            2 non-null      f64
 2   c            2 non-null      f64
 3   d            2 non-null      bool
 4   e            2 non-null      f64
 5   f            2 non-null      f64
 6   g            2 non-null      str
 7   h            2 non-null      f64
 8   i            2 non-null      f64
 9   j            2 non-null      f64
 10  a_long_name  2 non-null      f64
dtypes: bool(1), f64(8), i64(1), str(1)
";
    prints("many_columns_line_up", program, expected)
}

/// `shape`, `size` and `ndim` of a column of text and of one with missing values, from a
/// variable, a frame and a value just made.
#[test]
fn columns_of_any_kind_have_a_shape() -> io::Result<()> {
    let program = "\
class Row(Struct):
    a: f64 | None
    b: str
    c: str | None

def months(days: Array[str, 1]) -> Array[str, 1]:
    return Array([day[5:7] for day in days])

def main():
    df: DataFrame[Row] = DataFrame({\"a\": [1.0, None, 3.0], \"b\": [\"x\", \"y\", \"z\"],
        \"c\": [\"p\", None, None]})
    print(df[\"a\"].shape, df.b.shape, df[\"c\"].shape)
    print(df[\"a\"].size, df.b.size, df[\"c\"].size, df[\"a\"].ndim, df.b.ndim, df.c.ndim)
    print(df.a.shape[0], df.b.shape[0], df.c.shape[-1])
    words = Array([\"hello\", \"to\", \"a\"])
    print(words[words != \"to\"].size, words[1:].shape, df[\"a\"][df[\"a\"] > 1.0].size, words[:0].shape)
    print(months(Array([\"2019-05-07\", \"2019-06-21\"])).shape, Array([\"a\", None]).ndim)
    print(months(Array([\"2019-05-07\", \"2019-06-21\"])))
";
    let expected = "\
(3,) (3,) (3,)
3 3 3 1 1 1
3 3 3
2 (2,) 1 (0,)
(2,) 1
['05' '06']
";
    prints("columns_of_any_kind_have_a_shape", program, expected)
}
