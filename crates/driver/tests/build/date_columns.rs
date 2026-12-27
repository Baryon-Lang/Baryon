//! Frames with columns of `datetime` and `timedelta`, built and run (roadmap 3.13.60): printing,
//! choosing, sorting, arithmetic, grouping, joining, stacking and CSV files. Every table and every
//! file is what pandas 3.1.2 prints and writes for the same rows, but for `<NA>` in place of `NaN`
//! and the spans of an array, which `NumPy` has no text for.

use super::time_columns::run;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// The operations on rows, values and whole columns, and the text of dates and spans.
const ROWS: &str = r#"
from datetime import datetime, timedelta, timezone


class Visit(Struct):
    who: str
    when: datetime
    n: int


def main() -> Raises[None, OSError | ValueError]:
    noon, july = datetime(2026, 1, 2, 12), datetime(2026, 7, 1)
    march = datetime(2025, 3, 4, 5, 6, 7)
    visits: DataFrame[Visit] = DataFrame([
        Visit("a", noon, 1), Visit("b", march, 2), Visit("c", noon, 3), Visit("a", july, 4),
    ])
    print(visits.sort_values("when"))
    print(visits.sort_values("when", ascending=False).n, visits.when.argsort())
    print(visits[(visits.when >= noon) & (visits.when != july)])
    print(visits.when.min(), visits.when.max(), visits[1].when.month)
    print(visits.when == visits.when, noon > visits.when, visits.when <= noon)
    gaps = visits.when - visits.when.min()
    print(gaps, gaps.max())
    print(noon - visits.when, visits.when - gaps == march)
    print(gaps / timedelta(days=1), gaps > timedelta(days=304), gaps - gaps.max() + gaps)
    print((gaps + timedelta(hours=1))[1], (visits.when + timedelta(days=1))[3])
    spans = visits.assign(gap=visits.when - march, day=noon)
    print(spans)
    print(spans.sort_values("gap").groupby("day").agg(least=("gap", "min"), k=("gap", "count")))
    print(concat([spans, spans.head(1), spans.tail(1)]).when.nunique())
    print(spans.copy().drop(columns=["who"])[1:3])
    print(DataFrame({"when": [march, july], "gap": gaps[:2].copy()}))
    none = spans[spans.when > datetime(2030, 1, 1)]
    print(none, none.when, len(none.when - march), len(concat([none, none])))
    print(concat([none, spans.head(1)]))
    # Print names the finest step any row needs, and the distance from UTC once each row has it.
    east = timezone(timedelta(hours=5, minutes=30))
    print(DataFrame({"when": [noon, noon + timedelta(milliseconds=5)]}))
    print(DataFrame({"when": [noon, noon + timedelta(microseconds=5)]}))
    aware = DataFrame({"when": [noon.replace(tzinfo=east), july.replace(tzinfo=timezone.utc)]})
    print(aware)
    print(aware.when == aware.when, aware.when - aware.when[1], aware.when == noon)
    many = DataFrame({"when": Array([july + timedelta(hours=24 * i) for i in range(1001)])})
    print(many)
    print(many.when)
"#;

#[test]
fn a_column_of_dates_is_printed_chosen_sorted_and_subtracted() -> io::Result<()> {
    let (printed, _) = run("date_columns_rows", ROWS, &[], &[])?;
    assert_eq!(
        printed,
        r"  who                when  n
0   b 2025-03-04 05:06:07  2
1   a 2026-01-02 12:00:00  1
2   c 2026-01-02 12:00:00  3
3   a 2026-07-01 00:00:00  4
[4 1 3 2] [1 0 2 3]
  who                when  n
0   a 2026-01-02 12:00:00  1
1   c 2026-01-02 12:00:00  3
2025-03-04 05:06:07 2026-07-01 00:00:00 3
[ True  True  True  True] [False  True False False] [ True  True  True False]
['304 days 06:53:53' '0 days 00:00:00' '304 days 06:53:53'
 '483 days 18:53:53'] 483 days, 18:53:53
['0 days 00:00:00' '304 days 06:53:53' '0 days 00:00:00'
 '-180 days +12:00:00'] [ True  True  True  True]
[304.28741898   0.         304.28741898 483.78741898] [ True False  True  True] ['124 days 18:53:53' '-484 days +05:06:07' '124 days 18:53:53'
 '483 days 18:53:53']
1:00:00 2026-07-02 00:00:00
  who                when  n               gap                 day
0   a 2026-01-02 12:00:00  1 304 days 06:53:53 2026-01-02 12:00:00
1   b 2025-03-04 05:06:07  2   0 days 00:00:00 2026-01-02 12:00:00
2   c 2026-01-02 12:00:00  3 304 days 06:53:53 2026-01-02 12:00:00
3   a 2026-07-01 00:00:00  4 483 days 18:53:53 2026-01-02 12:00:00
                  day  least  k
0 2026-01-02 12:00:00 0 days  4
3
                 when  n               gap                 day
0 2025-03-04 05:06:07  2   0 days 00:00:00 2026-01-02 12:00:00
1 2026-01-02 12:00:00  3 304 days 06:53:53 2026-01-02 12:00:00
                 when               gap
0 2025-03-04 05:06:07 304 days 06:53:53
1 2026-07-01 00:00:00   0 days 00:00:00
Empty DataFrame
Columns: [who, when, n, gap, day]
Index: [] [] 0 0
  who                when  n               gap                 day
0   a 2026-01-02 12:00:00  1 304 days 06:53:53 2026-01-02 12:00:00
                     when
0 2026-01-02 12:00:00.000
1 2026-01-02 12:00:00.005
                        when
0 2026-01-02 12:00:00.000000
1 2026-01-02 12:00:00.000005
                       when
0 2026-01-02 12:00:00+05:30
1 2026-07-01 00:00:00+00:00
[ True  True] ['-180 days +06:30:00' '0 days 00:00:00'] [False False]
           when
0    2026-07-01
1    2026-07-02
2    2026-07-03
3    2026-07-04
4    2026-07-05
...         ...
996  2029-03-23
997  2029-03-24
998  2029-03-25
999  2029-03-26
1000 2029-03-27

[1001 rows x 1 columns]
['2026-07-01' '2026-07-02' '2026-07-03' ... '2029-03-25' '2029-03-26'
 '2029-03-27']
"
    );
    Ok(())
}

/// A date as the key of a grouping, a join and `drop_duplicates`.
const KEYS: &str = r#"
from datetime import datetime


def main() -> Raises[None, ValueError]:
    first, second, third = datetime(2026, 1, 2), datetime(2025, 3, 4, 5), datetime(2026, 7, 1)
    sales = DataFrame({
        "day": [first, second, first, third, second], "who": ["a", "b", "c", "a", "b"],
        "n": [1, 2, 3, 4, 5],
    })
    print(sales.groupby("day").agg(n=("n", "sum"), last=("who", "last")))
    print(sales.groupby("day", sort=False).agg(n=("n", "mean")))
    print(sales.groupby(["who", "day"]).agg(n=("n", "sum")))
    print(sales.groupby("who").agg(days=("day", "nunique"), last=("day", "max")))
    for day, group in sales.groupby("day"):
        print(day, len(group))
    print(sales.drop_duplicates(subset="day"), sales.drop_duplicates().n, sales.day.unique())
    print(sales.value_counts("day"))
    prices = DataFrame({"day": [third, first, datetime(2030, 1, 1)], "price": [1.0, 2.0, 3.0]})
    print(sales.merge(prices, on="day"))
    print(sales.merge(prices, on="day", how="left"))
    print(sales.merge(prices, on="day", how="right"))
    print(sales.merge(prices, on="day", how="outer"))
"#;

#[test]
fn dates_are_keys_of_groupings_and_joins() -> io::Result<()> {
    let (printed, _) = run("date_columns_keys", KEYS, &[], &[])?;
    assert_eq!(
        printed,
        r"                  day  n last
0 2025-03-04 05:00:00  7    b
1 2026-01-02 00:00:00  4    c
2 2026-07-01 00:00:00  4    a
                  day    n
0 2026-01-02 00:00:00  2.0
1 2025-03-04 05:00:00  3.5
2 2026-07-01 00:00:00  4.0
  who                 day  n
0   a 2026-01-02 00:00:00  1
1   a 2026-07-01 00:00:00  4
2   b 2025-03-04 05:00:00  7
3   c 2026-01-02 00:00:00  3
  who  days                last
0   a     2 2026-07-01 00:00:00
1   b     1 2025-03-04 05:00:00
2   c     1 2026-01-02 00:00:00
2025-03-04 05:00:00 2
2026-01-02 00:00:00 2
2026-07-01 00:00:00 1
                  day who  n
0 2026-01-02 00:00:00   a  1
1 2025-03-04 05:00:00   b  2
2 2026-07-01 00:00:00   a  4 [1 2 3 4 5] ['2026-01-02 00:00:00' '2025-03-04 05:00:00' '2026-07-01 00:00:00']
                  day  count
0 2026-01-02 00:00:00      2
1 2025-03-04 05:00:00      2
2 2026-07-01 00:00:00      1
         day who  n  price
0 2026-01-02   a  1    2.0
1 2026-01-02   c  3    2.0
2 2026-07-01   a  4    1.0
                  day who  n  price
0 2026-01-02 00:00:00   a  1    2.0
1 2025-03-04 05:00:00   b  2   <NA>
2 2026-01-02 00:00:00   c  3    2.0
3 2026-07-01 00:00:00   a  4    1.0
4 2025-03-04 05:00:00   b  5   <NA>
         day   who     n  price
0 2026-07-01     a     4    1.0
1 2026-01-02     a     1    2.0
2 2026-01-02     c     3    2.0
3 2030-01-01  <NA>  <NA>    3.0
                  day   who     n  price
0 2025-03-04 05:00:00     b     2   <NA>
1 2025-03-04 05:00:00     b     5   <NA>
2 2026-01-02 00:00:00     a     1    2.0
3 2026-01-02 00:00:00     c     3    2.0
4 2026-07-01 00:00:00     a     4    1.0
5 2030-01-01 00:00:00  <NA>  <NA>    3.0
"
    );
    Ok(())
}

/// CSV files with every form of a date the reader takes, and cells that hold none.
const FILES: &str = r#"
from datetime import datetime


class Reading(Struct):
    when: datetime
    level: f64


def main() -> Raises[None, OSError | ValueError]:
    with open("levels.csv", "w") as file:
        file.write("level,when\n1.5,2026-01-02\n2.5, 2024-02-29T23:59:59.25 \n")
        file.write("3.5,20260102T0304\n4.5,0001-01-01 00:00\n5.5,9999-12-31 23:59:59.999999\n")
    levels: DataFrame[Reading] = DataFrame.read_csv("levels.csv")
    print(levels)
    levels.to_csv("again.csv")
    print(open("again.csv").read(), end="")
    again: DataFrame[Reading] = DataFrame.read_csv("again.csv")
    print((again.when == levels.when).all())
    levels.head(1).to_csv("days.csv", columns=["when"])
    print(open("days.csv").read(), end="")
    with open("zones.csv", "w") as file:
        file.write("level,when\n1,2026-01-02 03:04:05+02:00\n2,2026-01-02 03:04:05Z\n")
    zones: DataFrame[Reading] = DataFrame.read_csv("zones.csv")
    print(zones, zones.when[1] - zones.when[0])
    zones.to_csv("again.csv")
    print(open("again.csv").read(), end="")
    for text in ["2026-02-30", "", "soon", "2026-01-02 25:00"]:
        with open("bad.csv", "w") as file:
            file.write(f"level,when\n1,2026-01-02\n2,{text}\n")
        try:
            bad: DataFrame[Reading] = DataFrame.read_csv("bad.csv")
            print(len(bad))
        except ValueError as error:
            print(error.message)
"#;

#[test]
fn dates_are_read_from_csv_files_and_written_to_them() -> io::Result<()> {
    let (printed, _) = run("date_columns_files", FILES, &[], &[])?;
    assert_eq!(
        printed,
        r"                        when  level
0 2026-01-02 00:00:00.000000    1.5
1 2024-02-29 23:59:59.250000    2.5
2 2026-01-02 03:04:00.000000    3.5
3 0001-01-01 00:00:00.000000    4.5
4 9999-12-31 23:59:59.999999    5.5
when,level
2026-01-02 00:00:00.000000,1.5
2024-02-29 23:59:59.250000,2.5
2026-01-02 03:04:00.000000,3.5
0001-01-01 00:00:00.000000,4.5
9999-12-31 23:59:59.999999,5.5
True
when
2026-01-02
                       when  level
0 2026-01-02 03:04:05+02:00    1.0
1 2026-01-02 03:04:05+00:00    2.0 2:00:00
when,level
2026-01-02 03:04:05+02:00,1.0
2026-01-02 03:04:05+00:00,2.0
column 'when', row 2: could not read '2026-02-30' as datetime
column 'when', row 2: the cell is empty, and the column's type has no None
column 'when', row 2: could not read 'soon' as datetime
column 'when', row 2: could not read '2026-01-02 25:00' as datetime
"
    );
    Ok(())
}

/// Mistakes of the program, which stop it: `ORDER` is the statement that does.
const STOPS: &str = r"
from datetime import datetime, timedelta, timezone


def main() -> Raises[None, ValueError]:
    noon = datetime(2026, 1, 2, 12)
    mixed = DataFrame({'when': [noon, noon.replace(tzinfo=timezone.utc)]})
    print(mixed.when == noon)
    ORDER
";

#[test]
fn a_date_with_a_zone_and_one_without_have_no_order() -> io::Result<()> {
    let cases = [
        (
            "print(mixed.when < noon)",
            "compare offset-naive and offset-aware datetimes",
        ),
        (
            "print(mixed.sort_values('when'))",
            "compare offset-naive and offset-aware datetimes",
        ),
        (
            "print(mixed.when.max())",
            "compare offset-naive and offset-aware datetimes",
        ),
        (
            "print(mixed.when - noon)",
            "compare or subtract offset-naive and offset-aware datetimes",
        ),
        (
            "print(mixed.when - mixed.when[:1])",
            "array lengths differ in dimension 0: 2 and 1",
        ),
        ("print(mixed[2:].when.min())", "of an empty array"),
    ];
    for (place, (statement, message)) in cases.iter().enumerate() {
        let program = STOPS.trim_start().replace("ORDER", statement);
        let directory = package(
            &format!("date_columns_stop_{place}"),
            &[("main.byn", &program)],
        )?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).current_dir(&directory).output()?;
        assert!(!ran.status.success(), "{statement} did not stop");
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            "[ True False]\n",
            "{statement}"
        );
        assert!(
            stderr(&ran).contains(message),
            "{statement}: {}",
            stderr(&ran)
        );
    }
    Ok(())
}

/// Spans of more than 285 years, whose microseconds an `f64` cannot count.
const LONG_SPANS: &str = r"
from datetime import timedelta


def main():
    print(timedelta(2812639, 33481, 777820) / timedelta(1703806, 85463, 967127))
    print(timedelta(2423148, 3801, 881168) / timedelta(2152962, 32643, 680499))
    print(timedelta(255004, 28407, 427977) / timedelta(1372234, 23865, 960857))
";

#[test]
fn long_spans_divide_to_pythons_last_digit() -> io::Result<()> {
    let (printed, _) = run("date_columns_long_spans", LONG_SPANS, &[], &[])?;
    assert_eq!(
        printed,
        "1.6507969537657954\n1.1254948386308588\n0.185831481699269\n"
    );
    Ok(())
}

/// Where the first and the last of several dates or spans stand; the first of equal ones.
const POSITIONS: &str = r#"
from datetime import datetime, timedelta


def main() -> Raises[None, ValueError]:
    days = Array([datetime(2026, 3, 1), datetime(2026, 1, 5, 8), datetime(2026, 3, 1), datetime(2026, 1, 5, 8)])
    print(days.argmax(), days.argmin(), days[1:].argmax(), days[days.argmin()])
    gaps = days - days.min()
    print(gaps.argmax(), gaps.argmin(), timedelta(seconds=gaps.dt.total_seconds().sum()))
    names = DataFrame({"who": ["a", "b", "c", "d"], "when": days.copy()})
    print(names.who[names.when.argmax()])
"#;

#[test]
fn the_first_and_last_date_have_a_position() -> io::Result<()> {
    let (printed, _) = run("date_columns_positions", POSITIONS, &[], &[])?;
    assert_eq!(
        printed,
        "0 1 1 2026-01-05 08:00:00\n\
         0 1 109 days, 8:00:00\n\
         a\n"
    );
    Ok(())
}
