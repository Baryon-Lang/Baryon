//! `std` and `var` of a frame's column through the checker: a call that does not name `ddof` is
//! an error (decision 0042, point 6, roadmap 3.13.42).
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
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

/// The struct whose fields the frames of these tests have.
const STAR: &str = "
import astrobaryon.units as u


class Star(Struct):
    name: str
    flux: f64
    bid: f64 | None
    width: Quantity[u.m]


";

/// A column that leaves `ddof` out is reported, and the note writes both calls for that column.
#[test]
fn a_column_needs_ddof() {
    let program = format!(
        "{STAR}{}",
        r#"def spread(df: DataFrame[Star]):
    print(df.flux.std())
    print(df["bid"].var())
"#
    );
    assert_eq!(
        check_one(&program),
        r#"error: `std` of a table's column needs `ddof=0` or `ddof=1`
  --> main.byn:12:11
   |
12 |     print(df.flux.std())
   |           ^^^^^^^^^^^^^ divided by n, or by n - 1?
   = note: pandas divides by n - 1: `df.flux.std(ddof=1)`; NumPy and AstroPy divide by n: `df.flux.std(ddof=0)`

error: `var` of a table's column needs `ddof=0` or `ddof=1`
  --> main.byn:13:11
   |
13 |     print(df["bid"].var())
   |           ^^^^^^^^^^^^^^^ divided by n, or by n - 1?
   = note: pandas divides by n - 1: `df["bid"].var(ddof=1)`; NumPy and AstroPy divide by n: `df["bid"].var(ddof=0)`"#
    );
}

/// Some of a column's elements, a copy of them, a column with a unit and its plain numbers are
/// the column still.
#[test]
fn a_columns_own_elements_need_ddof() {
    for column in [
        "df.flux[df.flux > 1.0]",
        "df.flux[1:]",
        "df[df.flux > 1.0].flux",
        "df.bid.dropna()",
        "df.bid.fillna(0.0)",
        "df.flux.copy()",
        "df.flux.astype(f32)",
        "df.width",
        "df.width.value",
    ] {
        let program =
            format!("{STAR}def spread(df: DataFrame[Star]):\n    print({column}.std())\n");
        let report = check_one(&program);
        assert_eq!(report.matches("error: ").count(), 1, "{column}: {report}");
        assert!(
            report.starts_with("error: `std` of a table's column needs `ddof=0` or `ddof=1`"),
            "{column}: {report}"
        );
    }
}

/// A call that names `ddof`, an array that is not a column, one computed from columns, and
/// pandas's own reductions of a frame and of groups are accepted.
#[test]
fn other_spreads_keep_their_default() {
    let program = format!(
        "{STAR}{}",
        r#"def spread(df: DataFrame[Star], a: Array[f64, 1]):
    print(df.flux.std(ddof=1), df.flux.var(ddof=0), df.bid.std(ddof=1), df.width.std(ddof=0))
    print(a.std(), a[1:].var(), a.copy().std())
    print((df.flux * 2.0).std())
    flux = df.flux.copy()
    print(flux.std())
    print(df[["flux"]].std(), df.groupby("name").flux.std())
"#
    );
    assert_eq!(check_one(&program), "");
}
