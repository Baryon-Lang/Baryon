//! What the compiler says about `melt`, pivots and the first rows of each group (roadmap
//! 3.13.39). Each test checks a small program and compares the full rendered text of every
//! diagnostic.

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

/// `melt` puts columns of one type, or of numbers, in one column, and names the columns that do
/// not fit; the result has no name twice, and every argument is pandas's.
#[test]
fn melt_is_checked() {
    let program = r#"
def main() -> None:
    df = DataFrame({"d": ["x", "y"], "a": [1, 2], "b": [0.5, 1.5]})
    print(df.melt(id_vars="a"))
    print(df.melt(id_vars="d", var_name="d"))
    print(df.melt(id_vars="d", value_vars=[]))
    print(df.melt(id_vars="d", ignore_index=False))
    print(df.melt(id_vars="z"))
"#;
    assert_eq!(
        check_one(program),
        r#"error: `melt` puts columns of one type, or of numbers, in one column
 --> main.byn:3:11
  |
3 |     print(df.melt(id_vars="a"))
  |           ^^^^^^^^^^^^^^^^^^^^ columns of different types
  = note: `d` holds `str`, `b` holds `f64`: name the ones to put together with `value_vars=`, and the ones to keep beside them with `id_vars=`

error: the result would have two columns named `d`
 --> main.byn:4:41
  |
4 |     print(df.melt(id_vars="d", var_name="d"))
  |                                         ^^^ one name for two columns

error: `melt` needs at least one column to turn into rows
 --> main.byn:5:43
  |
5 |     print(df.melt(id_vars="d", value_vars=[]))
  |                                           ^^ no columns

error: `melt` takes `id_vars=`, `value_vars=`, `var_name=` and `value_name=`
 --> main.byn:6:11
  |
6 |     print(df.melt(id_vars="d", ignore_index=False))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `df.melt(id_vars=["date"], value_vars=["no2", "o3"], var_name="gas", value_name="level")`

error: `DataFrame[d: str, a: i64, b: f64]` has no column `z`
 --> main.byn:7:27
  |
7 |     print(df.melt(id_vars="z"))
  |                           ^^^ not a column
  = note: its columns are `d`, `a`, `b`"#
    );
}

/// A pivot's columns would come from the values, so the error writes out the grouping that
/// gives the same numbers, from the call's own arguments, or the loop over the groups when only
/// `columns=` is given.
#[test]
fn a_pivot_shows_the_grouping() {
    let program = r#"
def main() -> None:
    air = DataFrame({"place": ["x", "y"], "gas": ["no2", "o3"], "value": [0.5, 1.5]})
    print(air.pivot(index="place", columns="gas", values="value"))
    print(air.pivot(columns="gas", values="value"))
    print(air.pivot_table(values="value", index="place", columns="gas", aggfunc="max", margins=True))
    print(air.head().pivot_table("value", ["place"], ["gas"]))
    print(air.pivot_table(index="place"))
"#;
    assert_eq!(
        check_one(program),
        r#"error: a `DataFrame` has no `pivot`: its columns are part of its type
 --> main.byn:3:11
  |
3 |     print(air.pivot(index="place", columns="gas", values="value"))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the columns would come from the values
  = note: group by both, which gives the same numbers, one row for each pair: `air.groupby(["place", "gas"])["value"].first()`

error: a `DataFrame` has no `pivot`: its columns are part of its type
 --> main.byn:4:11
  |
4 |     print(air.pivot(columns="gas", values="value"))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the columns would come from the values
  = note: go through the groups, each a frame of its rows: `for key, group in air.groupby("gas"):`

error: a `DataFrame` has no `pivot_table`: its columns are part of its type
 --> main.byn:5:11
  |
5 |     print(air.pivot_table(values="value", index="place", columns="gas", aggfunc="max", margins=True))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the columns would come from the values
  = note: group by both, which gives the same numbers, one row for each pair: `air.groupby(["place", "gas"])["value"].max()`

error: a `DataFrame` has no `pivot_table`: its columns are part of its type
 --> main.byn:6:11
  |
6 |     print(air.head().pivot_table("value", ["place"], ["gas"]))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the columns would come from the values
  = note: group by both, which gives the same numbers, one row for each pair: `df.groupby(["place", "gas"])["value"].mean()`

error: a `DataFrame` has no `pivot_table`: its columns are part of its type
 --> main.byn:7:11
  |
7 |     print(air.pivot_table(index="place"))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the columns would come from the values
  = note: group by both keys, which gives the same numbers, one row for each pair: `air.groupby(["a", "b"])["c"].mean()`"#
    );
}

/// `head` of a grouping takes a number of rows and a key that is a column.
#[test]
fn the_rows_of_a_group_are_counted() {
    let program = r#"
def main() -> None:
    df = DataFrame({"d": ["x", "y"], "a": [1, 2]})
    print(df.groupby("d").head("x"))
    print(df.groupby("z").tail())
"#;
    assert_eq!(
        check_one(program),
        r#"error: `head` takes a number of rows, found `str`
 --> main.byn:3:32
  |
3 |     print(df.groupby("d").head("x"))
  |                                ^^^ not an integer

error: `DataFrame[d: str, a: i64]` has no column `z`
 --> main.byn:4:22
  |
4 |     print(df.groupby("z").tail())
  |                      ^^^ not a column
  = note: its columns are `d`, `a`"#
    );
}
