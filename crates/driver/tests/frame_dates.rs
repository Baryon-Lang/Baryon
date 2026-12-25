//! Checking frames with columns of dates and spans of time (roadmap 3.13.60), end to end: programs
//! go through the parser, the syntax check, the resolver and the checker, and the rendered
//! diagnostics are compared in full. What such programs print is tested in `build/date_columns.rs`.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline is dropped.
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

/// What a column of dates or of spans cannot do, and what to write in its place.
const FRAMES: &str = r#"
import fits
from datetime import datetime, timedelta


class Visit(Struct):
    who: str
    when: datetime
    gap: timedelta


class Gap(Struct):
    when: datetime | None


class Seen(Struct):
    who: str
    first: datetime


def changes(visits: InOut[DataFrame[Visit]], seen: DataFrame[Seen], gap: DataFrame[Gap]):
    visits.when = Array([1.0, 2.0])
    print(visits.describe())
    print(visits.groupby("who").agg(middle=("when", "mean"), total=("gap", "sum")))
    print(visits.when > "2026-01-01")
    print(visits.gap > 3.0)
    print(visits.when + visits.when)
    print(visits.when * 2)
    print(visits.gap * 2)
    print(visits.when.mean())
    print(visits.merge(seen, on="who", how="left"))


def files(visits: DataFrame[Visit]) -> Raises[None, OSError | ValueError]:
    visits.to_csv("a.csv")
    visits.to_parquet("a.parquet")
    fits.writeto("a.fits", visits)
    a: DataFrame[Visit] = DataFrame.read_csv("a.csv")
"#;

/// The diagnostics of [`FRAMES`].
const REFUSED: &str = r#"error: a column of a `DataFrame` cannot hold `datetime | None` yet
  --> main.byn:20:84
   |
20 | def changes(visits: InOut[DataFrame[Visit]], seen: DataFrame[Seen], gap: DataFrame[Gap]):
   |                                                                                    ^^^ the field `when` would be such a column
   = note: a column holds numbers, `bool` or `str` today, any of which may be `None`, or floats with a unit, `Quantity[u.pc]`, `datetime`s, `timedelta`s, `Time`s or `SkyCoord`s, which may not

error: list items must share one type, found `datetime` and `f64`
  --> main.byn:21:26
   |
21 |     visits.when = Array([1.0, 2.0])
   |                          ^^^ a different type

error: list items must share one type, found `datetime` and `f64`
  --> main.byn:21:31
   |
21 |     visits.when = Array([1.0, 2.0])
   |                               ^^^ a different type

error: `describe` cannot describe the column `when`, which holds `datetime`
  --> main.byn:22:11
   |
22 |     print(visits.describe())
   |           ^^^^^^^^^^^^^^^^^ a column of dates
   = note: make a column of numbers from the dates, `df.assign(day=Array([t.toordinal() for t in df.when]))`, and use that

error: `agg` cannot reduce `when`, a column of dates, with `mean`
  --> main.byn:23:45
   |
23 |     print(visits.groupby("who").agg(middle=("when", "mean"), total=("gap", "sum")))
   |                                             ^^^^^^ a column of dates
   = note: it has `count`, `size`, `first`, `last`, `min` and `max`; for the rest use a column of numbers, such as `df.assign(hours=df.gap / timedelta(hours=1))`

error: `agg` cannot reduce `gap`, a column of spans of time, with `sum`
  --> main.byn:23:69
   |
23 |     print(visits.groupby("who").agg(middle=("when", "mean"), total=("gap", "sum")))
   |                                                                     ^^^^^ a column of spans of time
   = note: it has `count`, `size`, `first`, `last`, `min` and `max`; for the rest use a column of numbers, such as `df.assign(hours=df.gap / timedelta(hours=1))`

error: `>` cannot compare `Array[datetime, 1]` and `str`
  --> main.byn:24:22
   |
24 |     print(visits.when > "2026-01-01")
   |                      ^^^^^^^^^^^^^^^ no such operation
   = note: a column of dates is compared with a `datetime` or another such column, `df.when >= datetime(2026, 1, 1)`, and a text is made one by `datetime.fromisoformat(text)`; `- start` gives spans, and `+ timedelta(days=1)` dates

error: `>` cannot compare `Array[timedelta, 1]` and `f64`
  --> main.byn:25:21
   |
25 |     print(visits.gap > 3.0)
   |                     ^^^^^^ no such operation
   = note: a column of spans is compared with a `timedelta` or another such column, `df.gap > timedelta(hours=1)`, added to one, and divided by one, which gives numbers

error: `+` cannot combine `Array[datetime, 1]` and `Array[datetime, 1]`
  --> main.byn:26:11
   |
26 |     print(visits.when + visits.when)
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^ no such operation
   = note: a column of dates is compared with a `datetime` or another such column, `df.when >= datetime(2026, 1, 1)`, and a text is made one by `datetime.fromisoformat(text)`; `- start` gives spans, and `+ timedelta(days=1)` dates

error: `*` cannot combine `Array[datetime, 1]` and `i64`
  --> main.byn:27:11
   |
27 |     print(visits.when * 2)
   |           ^^^^^^^^^^^^^^^ no such operation
   = note: a column of dates is compared with a `datetime` or another such column, `df.when >= datetime(2026, 1, 1)`, and a text is made one by `datetime.fromisoformat(text)`; `- start` gives spans, and `+ timedelta(days=1)` dates

error: `*` cannot combine `Array[timedelta, 1]` and `i64`
  --> main.byn:28:11
   |
28 |     print(visits.gap * 2)
   |           ^^^^^^^^^^^^^^ no such operation
   = note: a column of spans is compared with a `timedelta` or another such column, `df.gap > timedelta(hours=1)`, added to one, and divided by one, which gives numbers

error: `mean` of `Array[datetime, 1]` is not built
  --> main.byn:29:11
   |
29 |     print(visits.when.mean())
   |           ^^^^^^^^^^^^^^^^^^ not real numbers
   = note: `mean` takes an array of integers or floats

error: this join would leave gaps in the column `first`, which holds `datetime`
  --> main.byn:30:11
   |
30 |     print(visits.merge(seen, on="who", how="left"))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a column of dates cannot hold `None` yet
   = note: `how="inner"`, the default, keeps only the rows both frames have, so it leaves none

error: `to_csv` cannot write the column `gap` of type `timedelta` yet
  --> main.byn:34:5
   |
34 |     visits.to_csv("a.csv")
   |     ^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here holds no spans of time: make it one of numbers, `df.assign(hours=df.gap / timedelta(hours=1))`

error: `to_parquet` cannot write the column `when` of type `datetime` yet
  --> main.byn:35:5
   |
35 |     visits.to_parquet("a.parquet")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column of `datetime`s is written by `to_csv` and read by `read_csv` today; here make it text first, `df.assign(when=[str(t) for t in df.when])`

error: `fits.writeto` cannot write the column `when` of type `datetime` to a table
  --> main.byn:36:5
   |
36 |     fits.writeto("a.fits", visits)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column of `datetime`s is written by `to_csv` and read by `read_csv` today; here make it text first, `df.assign(when=[str(t) for t in df.when])`

error: `DataFrame.read_csv` cannot read the column `gap` of type `timedelta` yet
  --> main.byn:37:27
   |
37 |     a: DataFrame[Visit] = DataFrame.read_csv("a.csv")
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here holds no spans of time: make it one of numbers, `df.assign(hours=df.gap / timedelta(hours=1))`"#;

#[test]
fn what_a_column_of_dates_cannot_do_is_refused() {
    assert_eq!(check_one(FRAMES), REFUSED);
}
