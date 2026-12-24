//! Programs that change the shape of a frame, `df.melt(...)`, and that take the first and last
//! rows of each group (roadmap 3.13.39), built and run. The numbers are those pandas 3.1.2 gives.

use super::examples::prints;
use std::io;

/// `melt` puts columns end to end: the columns kept repeat, a column of text says which column
/// each value came from, and the values take one type, with `None` where a column has it.
/// pandas 3.1.2 prints the same tables, with `NaN` where these have `<NA>`.
#[test]
fn columns_become_rows() -> io::Result<()> {
    let program = "\
def main():
    print(\"wide to long\")
    df = DataFrame({
        \"city\": [\"Paris\", \"London\"],
        \"no2\": [20, 11],
        \"o3\": [0.5, 1.5],
        \"so2\": Array([None, 3.0]),
        \"wet\": [True, False],
        \"dry\": [False, False],
    })
    print(df.melt(id_vars=\"city\", value_vars=[\"no2\", \"o3\"]))
    print(df.melt([\"city\", \"so2\"], [\"o3\", \"so2\"], var_name=\"gas\", value_name=\"level\"))
    print(df.melt(\"city\", [\"wet\", \"dry\"]))
    print(df[[\"no2\", \"o3\"]].melt())
    print(df.melt(value_vars=\"city\"))
    print(df.head(0).melt(id_vars=\"city\", value_vars=[\"no2\", \"so2\"]))
    names = DataFrame({\"first\": [\"Ada\", \"Alan\"], \"last\": Array([\"Lovelace\", None])})
    print(names.melt(value_name=\"name\")[\"name\"])
";
    let expected = "\
wide to long
     city variable  value
0   Paris      no2   20.0
1  London      no2   11.0
2   Paris       o3    0.5
3  London       o3    1.5
     city   so2  gas  level
0   Paris  <NA>   o3    0.5
1  London   3.0   o3    1.5
2   Paris  <NA>  so2   <NA>
3  London   3.0  so2    3.0
     city variable  value
0   Paris      wet   True
1  London      wet  False
2   Paris      dry  False
3  London      dry  False
  variable  value
0      no2   20.0
1      no2   11.0
2       o3    0.5
3       o3    1.5
  variable   value
0     city   Paris
1     city  London
Empty DataFrame
Columns: [city, variable, value]
Index: []
['Ada' 'Alan' 'Lovelace' None]
";
    prints("columns_become_rows", program, expected)
}

/// `head(n)` and `tail(n)` of a grouping keep whole rows, in the order of the frame, and leave
/// out a row whose key is `None`. A negative count leaves out that many rows of each group
/// instead. pandas 3.1.2 chooses the same rows.
#[test]
fn the_first_and_last_rows_of_each_group() -> io::Result<()> {
    let program = "\
def main():
    print(\"rows of each group\")
    df = DataFrame({\"k\": Array([\"b\", \"a\", \"b\", None, \"b\", \"a\"]), \"n\": [1, 2, 3, 4, 5, 6]})
    print(df.groupby(\"k\").head(2))
    print(df.groupby([\"k\"], sort=False).tail(n=1))
    print(df.groupby(\"k\").head(-1))
    print(df.groupby(\"k\").tail(-1))
    print(len(df.groupby(\"k\").head()), len(df.groupby(\"k\").head(0)), len(df.groupby(\"k\").head(-9)))
    print(len(df.head(0).groupby(\"n\").tail()))
";
    let expected = "\
rows of each group
   k  n
0  b  1
1  a  2
2  b  3
3  a  6
   k  n
0  b  5
1  a  6
   k  n
0  b  1
1  a  2
2  b  3
   k  n
0  b  3
1  b  5
2  a  6
5 0 0
0
";
    prints("the_first_and_last_rows_of_each_group", program, expected)
}
