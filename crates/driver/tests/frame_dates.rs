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

/// Every wrong use of `.dt` of a column (roadmap 3.13.68), and changes no column of dates allows.
const PARTS: &str = r#"
from datetime import datetime, timedelta


class Visit(Struct):
    who: str
    when: datetime


def parts(visits: DataFrame[Visit], gaps: Array[timedelta, 1]) -> Raises[None, ValueError]:
    accessor = visits.when.dt
    print(visits.when.month)
    print(visits.when.dt.month())
    print(visits.when.dt.day_name)
    print(visits.when.dt.date)
    print(visits.when.dt.isocalendar().week)
    print(visits.when.dt.floor("D"))
    print(visits.when.dt.strftime(5))
    print(visits.when.dt.minutes)
    print(gaps.dt.hours, gaps.dt.month)
    print(visits.who.dt.month)
    print(DataFrame.to_datetime(visits.who))
    print(visits.resample("M"))


def changes(visits: InOut[DataFrame[Visit]], day: datetime, gap: timedelta):
    print(day in visits.when)
    visits.when += gap
    visits.when.dt.month = Array([1])
    visits.when.dt.month[0] = 2


def main():
    pass
"#;

/// The diagnostics of [`PARTS`].
const NO_PARTS: &str = r#"error: `dt` is no value of its own
  --> main.byn:10:16
   |
10 |     accessor = visits.when.dt
   |                ^^^^^^^^^^^^^^ names no part
   = note: name the part after it, such as `df.when.dt.month`

error: `Array[datetime, 1]` has no attribute `month`
  --> main.byn:11:11
   |
11 |     print(visits.when.month)
   |           ^^^^^^^^^^^^^^^^^ not defined
   = note: a part of each element is read after `.dt`: `df.when.dt.month`

error: `dt` has no `month` in this form
  --> main.byn:12:11
   |
12 |     print(visits.when.dt.month())
   |           ^^^^^^^^^^^^^^^^^^^^^^ not a part
   = note: it is read without a call: `.dt.month`

error: `dt` has no `day_name` in this form
  --> main.byn:13:11
   |
13 |     print(visits.when.dt.day_name)
   |           ^^^^^^^^^^^^^^^^^^^^^^^ not a part
   = note: it is a method: `.dt.day_name(...)`

error: `dt` has no `date` in this form
  --> main.byn:14:11
   |
14 |     print(visits.when.dt.date)
   |           ^^^^^^^^^^^^^^^^^^^ not a part
   = note: `.dt.normalize()` gives each day at midnight, which prints as a date

error: `dt` has no `isocalendar` in this form
  --> main.byn:15:11
   |
15 |     print(visits.when.dt.isocalendar().week)
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not a part
   = note: take the ISO week of each: `Array([t.isocalendar()[1] for t in df.when])`

error: `dt` has no `floor` in this form
  --> main.byn:16:11
   |
16 |     print(visits.when.dt.floor("D"))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^ not a part
   = note: for months, use the text of each, `.dt.strftime("%Y-%m")`; for days, `.dt.normalize()`

error: `date_format` has type `str`, found `i64`
  --> main.byn:17:35
   |
17 |     print(visits.when.dt.strftime(5))
   |                                   ^ type `i64`

error: `dt` has no `minutes` in this form
  --> main.byn:18:11
   |
18 |     print(visits.when.dt.minutes)
   |           ^^^^^^^^^^^^^^^^^^^^^^ not a part
   = note: `.dt` has `year`, `month`, `day`, `hour`, `minute`, `second`, `weekday`, `dayofyear`, `quarter`, `day_name()`, `strftime(...)` and more; for anything else go through the dates, `[t.timestamp() for t in df.when]`

error: `dt` has no `hours` in this form
  --> main.byn:19:11
   |
19 |     print(gaps.dt.hours, gaps.dt.month)
   |           ^^^^^^^^^^^^^ not a part
   = note: a span has `days`, `seconds`, `microseconds` and `total_seconds()`; any other unit is a division, `df.gap / timedelta(hours=1)`

error: `dt` has no `month` in this form
  --> main.byn:19:26
   |
19 |     print(gaps.dt.hours, gaps.dt.month)
   |                          ^^^^^^^^^^^^^ not a part
   = note: a span has `days`, `seconds`, `microseconds` and `total_seconds()`; any other unit is a division, `df.gap / timedelta(hours=1)`

error: `dt` is not built for an array of `str` yet
  --> main.byn:20:11
   |
20 |     print(visits.who.dt.month)
   |           ^^^^^^^^^^^^^ an array of `str`
   = note: this is text: read the column as dates, with `when: datetime` in the frame's struct, or make it so, `Array([datetime.fromisoformat(day) for day in days])`

error: `DataFrame` has no function `to_datetime`
  --> main.byn:21:11
   |
21 |     print(DataFrame.to_datetime(visits.who))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not defined
   = note: a date is a `datetime` of the module `datetime`: `Array([datetime.fromisoformat(day) for day in days])`, or `when: datetime` in the struct that `read_csv` reads

error: a `DataFrame` has no method `resample` yet
  --> main.byn:22:11
   |
22 |     print(visits.resample("M"))
   |           ^^^^^^^^^^^^^^^^^^^^ not defined yet
   = note: group by a column that holds the day or the month, as in `df.assign(month=df.when.dt.month).groupby("month")["a"].max()`

error: `in` does not look through `Array[datetime, 1]` yet
  --> main.byn:26:14
   |
26 |     print(day in visits.when)
   |              ^^^^^^^^^^^^^^^ not built yet
   = note: compare each element: `(df.when == day).any()`

error: `+=` does not change `Array[datetime, 1]` in place yet
  --> main.byn:27:5
   |
27 |     visits.when += gap
   |     ^^^^^^^^^^^^^^^^^^ not built yet
   = note: write the target twice, as in `x = x + y`

error: a property cannot be assigned
  --> main.byn:28:5
   |
28 |     visits.when.dt.month = Array([1])
   |     ^^^^^^^^^^^^^^^^^^^^ computed on every read
   = note: each read gives a new array; build the dates anew and assign the whole column

error: `visits.when.dt.month` is a property, so a change to what it gives would be lost
  --> main.byn:29:5
   |
29 |     visits.when.dt.month[0] = 2
   |     ^^^^^^^^^^^^^^^^^^^^^^^ a new value on every read
   = note: name the value first, `value = visits.when.dt.month`, then change `value`"#;

#[test]
fn a_wrong_part_of_a_date_names_the_right_one() {
    assert_eq!(check_one(PARTS), NO_PARTS);
}

/// Calls after `.dt` with more arguments than the part takes, as pandas' `day_name(locale)`.
const COUNTS: &str = r#"
from datetime import datetime, timedelta


def main() -> Raises[None, ValueError]:
    days = Array([datetime(2026, 1, 2)])
    print(days.dt.day_name("fr"), days.dt.normalize(1, 2), days.dt.strftime())
    print((days - days).dt.total_seconds(1), days.dt.strftime("%Y", 3))
"#;

/// The diagnostics of [`COUNTS`].
const WRONG_COUNTS: &str = r#"error: `day_name` takes 0 arguments, found 1
 --> main.byn:6:11
  |
6 |     print(days.dt.day_name("fr"), days.dt.normalize(1, 2), days.dt.strftime())
  |           ^^^^^^^^^^^^^^^^^^^^^^ too many arguments

error: `normalize` takes 0 arguments, found 2
 --> main.byn:6:35
  |
6 |     print(days.dt.day_name("fr"), days.dt.normalize(1, 2), days.dt.strftime())
  |                                   ^^^^^^^^^^^^^^^^^^^^^^^ too many arguments

error: `strftime` is missing the argument `date_format`
 --> main.byn:6:60
  |
6 |     print(days.dt.day_name("fr"), days.dt.normalize(1, 2), days.dt.strftime())
  |                                                            ^^^^^^^^^^^^^^^^^^ missing arguments

error: `total_seconds` takes 0 arguments, found 1
 --> main.byn:7:11
  |
7 |     print((days - days).dt.total_seconds(1), days.dt.strftime("%Y", 3))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ too many arguments

error: `strftime` takes 1 argument, found 2
 --> main.byn:7:46
  |
7 |     print((days - days).dt.total_seconds(1), days.dt.strftime("%Y", 3))
  |                                              ^^^^^^^^^^^^^^^^^^^^^^^^^ too many arguments"#;

#[test]
fn a_wrong_number_of_arguments_after_dt_is_reported() {
    assert_eq!(check_one(COUNTS), WRONG_COUNTS);
}

/// Reductions that need numbers, which dates and spans are not (roadmap 3.13.78).
const NUMBERS: &str = r"
from datetime import datetime, timedelta


def main() -> Raises[None, ValueError]:
    days = Array([datetime(2026, 3, 1), datetime(2026, 1, 5)])
    gaps = days - days[0]
    print(days.sum(), days.prod(), days.dot(days))
    print(gaps.sum(), gaps.prod(), gaps.dot(gaps))
    print(days.reshape(2, 1).argmax(), days.reshape(1, 2).argmin(axis=0))
    print(days.sum(axis=0))
";

/// The diagnostics of [`NUMBERS`].
const NO_NUMBERS: &str = r"error: `Array[datetime, 1]` has no `sum`
 --> main.byn:7:11
  |
7 |     print(days.sum(), days.prod(), days.dot(days))
  |           ^^^^^^^^^^ not numbers
  = note: take numbers from it first, such as `gaps / timedelta(hours=1)` of spans; `max` and `min` give its last and its first element in order

error: `Array[datetime, 1]` has no `prod`
 --> main.byn:7:23
  |
7 |     print(days.sum(), days.prod(), days.dot(days))
  |                       ^^^^^^^^^^^ not numbers
  = note: take numbers from it first, such as `gaps / timedelta(hours=1)` of spans; `max` and `min` give its last and its first element in order

error: `Array[datetime, 1]` has no `dot`
 --> main.byn:7:36
  |
7 |     print(days.sum(), days.prod(), days.dot(days))
  |                                    ^^^^^^^^^^^^^^ not numbers
  = note: take numbers from it first, such as `gaps / timedelta(hours=1)` of spans; `max` and `min` give its last and its first element in order

error: `Array[timedelta, 1]` has no `sum`
 --> main.byn:8:11
  |
8 |     print(gaps.sum(), gaps.prod(), gaps.dot(gaps))
  |           ^^^^^^^^^^ not numbers
  = note: add the seconds: `timedelta(seconds=gaps.dt.total_seconds().sum())`

error: `Array[timedelta, 1]` has no `prod`
 --> main.byn:8:23
  |
8 |     print(gaps.sum(), gaps.prod(), gaps.dot(gaps))
  |                       ^^^^^^^^^^^ not numbers
  = note: take numbers from it first, such as `gaps / timedelta(hours=1)` of spans; `max` and `min` give its last and its first element in order

error: `Array[timedelta, 1]` has no `dot`
 --> main.byn:8:36
  |
8 |     print(gaps.sum(), gaps.prod(), gaps.dot(gaps))
  |                                    ^^^^^^^^^^^^^^ not numbers
  = note: take numbers from it first, such as `gaps / timedelta(hours=1)` of spans; `max` and `min` give its last and its first element in order

error: `Array[datetime, 2]` has no `argmax`
 --> main.byn:9:11
  |
9 |     print(days.reshape(2, 1).argmax(), days.reshape(1, 2).argmin(axis=0))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^ not numbers
  = note: choose one line first, as in `a[0]` or `a[:, 0]`

error: `Array[datetime, 2]` has no `argmin`
 --> main.byn:9:40
  |
9 |     print(days.reshape(2, 1).argmax(), days.reshape(1, 2).argmin(axis=0))
  |                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not numbers
  = note: choose one line first, as in `a[0]` or `a[:, 0]`

error: `Array[datetime, 1]` has no `sum`
  --> main.byn:10:11
   |
10 |     print(days.sum(axis=0))
   |           ^^^^^^^^^^^^^^^^ not numbers
   = note: take numbers from it first, such as `gaps / timedelta(hours=1)` of spans; `max` and `min` give its last and its first element in order";

#[test]
fn dates_have_no_sum() {
    assert_eq!(check_one(NUMBERS), NO_NUMBERS);
}
