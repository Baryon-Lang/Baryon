//! The parts of a column of dates, `df.when.dt.month` (roadmap 3.13.68), built and run. Every number
//! and text is what pandas 3.1.2 gives for the same dates.

use super::time_columns::run;
use std::io;

/// Parts read from a column, an array, a call's result and a struct's field called `dt`, used to
/// choose rows, to group and to compute.
const USES: &str = r#"
from datetime import datetime, timedelta, timezone


class Visit(Struct):
    who: str
    when: datetime
    n: int


class Step(Struct):
    dt: float


class Run(Struct):
    dt: Step
    days: Array[datetime, 1]


def dates() -> Raises[Array[datetime, 1], ValueError]:
    return Array([datetime(2024, 2, 29, 5), datetime(2026, 12, 31, 23, 59, 59)])


def main() -> Raises[None, ValueError]:
    visits: DataFrame[Visit] = DataFrame([
        Visit("a", datetime(2026, 1, 2, 12, 30), 1), Visit("b", datetime(2025, 3, 31, 5, 6, 7), 2),
        Visit("c", datetime(2026, 1, 31), 3), Visit("a", datetime(2024, 12, 31, 23, 59, 59, 5), 4),
    ])
    print(visits.when.dt.month, visits["when"].dt.weekday, visits.when.dt.hour.max())
    print(visits[visits.when.dt.is_month_end & (visits.when.dt.year > 2024)])
    months = visits.assign(month=visits.when.dt.month, day=visits.when.dt.day_name())
    print(months)
    print(months.groupby("month").agg(n=("n", "sum"), last=("when", "max")))
    print(months.copy().assign(date=months.when.dt.normalize()).groupby("date").agg(n=("n", "sum")))
    print(dates().dt.day_name(), dates().dt.strftime("%d/%m/%Y"))
    print(dates().dt.year.sum(), len(dates().dt.quarter), dates()[1:].dt.dayofyear)
    gaps = months.when - datetime(2026, 1, 1)
    print(gaps.dt.days, gaps.dt.total_seconds())
    total = gaps.dt.days + visits_two(gaps.dt.seconds)
    total += gaps.dt.days
    print(total, [month for month in dates().dt.month])
    east = dates()
    for k in range(len(east)):
        east[k] = east[k].replace(tzinfo=timezone(timedelta(hours=9)))
    print(east.dt.hour, east.dt.normalize())
    run = Run(Step(0.5), dates())
    print(run.dt.dt, run.days.dt.day)
    print(visits_two(run.days.dt.month), f"{run.days.dt.month}")
    print(run.days[2:].dt.month, run.days[2:].dt.month_name())


def visits_two(x: Array[int, 1]) -> Array[int, 1]:
    return x * 2
"#;

#[test]
fn parts_of_dates_choose_and_group_rows() -> io::Result<()> {
    let (printed, _) = run("date_parts_uses", USES, &[], &[])?;
    assert_eq!(
        printed,
        r"[ 1  3  1 12] [4 0 5 1] 23
  who                when  n
0   b 2025-03-31 05:06:07  2
1   c 2026-01-31 00:00:00  3
  who                       when  n  month       day
0   a 2026-01-02 12:30:00.000000  1      1    Friday
1   b 2025-03-31 05:06:07.000000  2      3    Monday
2   c 2026-01-31 00:00:00.000000  3      1  Saturday
3   a 2024-12-31 23:59:59.000005  4     12   Tuesday
   month  n                       last
0      1  4 2026-01-31 00:00:00.000000
1      3  2 2025-03-31 05:06:07.000000
2     12  4 2024-12-31 23:59:59.000005
        date  n
0 2024-12-31  4
1 2025-03-31  2
2 2026-01-02  1
3 2026-01-31  3
['Thursday' 'Thursday'] ['29/02/2024' '31/12/2026']
4050 2 [365]
[   1 -276   30 -366] [   131400.       -23828033.         2592000.       -31536000.999995]
[ 90002  36182     60 172066] [2, 12]
[ 5 23] ['2024-02-29 00:00:00+09:00' '2026-12-31 00:00:00+09:00']
0.5 [29 31]
[ 4 24] [ 2 12]
[] []
"
    );
    Ok(())
}

/// Every name of `.dt`, on the days where months, quarters, years and leap years turn.
const NAMES: &str = r#"
from datetime import datetime


def main() -> Raises[None, ValueError]:
    days = DataFrame({"when": [
        datetime(2024, 2, 29, 23, 59, 59, 999999),
        datetime(1900, 2, 28),
        datetime(2000, 12, 31, 12),
        datetime(2026, 1, 1),
        datetime(2026, 10, 1, 0, 1),
        datetime(2023, 6, 30, 5, 6, 7, 8),
    ]})
    print(days.when.dt.year)
    print(days.when.dt.month)
    print(days.when.dt.day)
    print(days.when.dt.hour)
    print(days.when.dt.minute)
    print(days.when.dt.second)
    print(days.when.dt.microsecond)
    print(days.when.dt.weekday)
    print(days.when.dt.dayofweek)
    print(days.when.dt.day_of_week)
    print(days.when.dt.dayofyear)
    print(days.when.dt.day_of_year)
    print(days.when.dt.quarter)
    print(days.when.dt.days_in_month)
    print(days.when.dt.daysinmonth)
    print(days.when.dt.is_leap_year)
    print(days.when.dt.is_month_start)
    print(days.when.dt.is_month_end)
    print(days.when.dt.is_quarter_start)
    print(days.when.dt.is_quarter_end)
    print(days.when.dt.is_year_start)
    print(days.when.dt.is_year_end)
    print(days.when.dt.day_name())
    print(days.when.dt.month_name())
    print(days.when.dt.normalize())
    print(days.when.dt.strftime("%y-%j %a %b %H:%M:%S.%f"))
    gap = days.when - datetime(2020, 5, 17, 6)
    print(gap.dt.days)
    print(gap.dt.seconds)
    print(gap.dt.microseconds)
    print(gap.dt.total_seconds())
"#;

#[test]
fn every_part_is_the_one_of_pandas() -> io::Result<()> {
    let (printed, _) = run("date_parts_names", NAMES, &[], &[])?;
    assert_eq!(
        printed,
        r"[2024 1900 2000 2026 2026 2023]
[ 2  2 12  1 10  6]
[29 28 31  1  1 30]
[23  0 12  0  0  5]
[59  0  0  0  1  6]
[59  0  0  0  0  7]
[999999      0      0      0      0      8]
[3 2 6 3 3 4]
[3 2 6 3 3 4]
[3 2 6 3 3 4]
[ 60  59 366   1 274 181]
[ 60  59 366   1 274 181]
[1 1 4 1 4 2]
[29 28 31 31 31 30]
[29 28 31 31 31 30]
[ True False  True False False False]
[False False False  True  True False]
[ True  True  True False False  True]
[False False False  True  True False]
[False False  True False False  True]
[False False False  True False False]
[False False  True False False False]
['Thursday' 'Wednesday' 'Sunday' 'Thursday' 'Thursday' 'Friday']
['February' 'February' 'December' 'January' 'October' 'June']
['2024-02-29' '1900-02-28' '2000-12-31' '2026-01-01' '2026-10-01'
 '2023-06-30']
['24-060 Thu Feb 23:59:59.999999' '00-059 Wed Feb 00:00:00.000000'
 '00-366 Sun Dec 12:00:00.000000' '26-001 Thu Jan 00:00:00.000000'
 '26-274 Thu Oct 00:01:00.000000' '23-181 Fri Jun 05:06:07.000008']
[  1383 -43909  -7077   2054   2327   1138]
[64799 64800 21600 64800 64860 83167]
[999999      0      0      0      0      8]
[ 1.1955600e+08 -3.7936728e+09 -6.1143120e+08  1.7753040e+08
  2.0111766e+08  9.8406367e+07]
"
    );
    Ok(())
}

/// Parts kept in a variable, read twice, changed, passed on and put in a struct, a tuple and a
/// frame: each read is a new array, which uses up nothing of the frame.
const KEPT: &str = r#"
from datetime import datetime, timedelta


class Box(Struct):
    dt: Array[i64, 1]


class Holder(Struct):
    days: Array[datetime, 1]


def total(x: Array[i64, 1]) -> i64:
    return x.sum()


def months(x: Array[datetime, 1]) -> Array[i64, 1]:
    return x.dt.month


def main() -> Raises[None, ValueError]:
    start = datetime(2024, 1, 30)
    d = DataFrame({"when": Array([start + timedelta(days=20 * i) for i in range(6)])})
    m = d.when.dt.month
    n = d.when.dt.month
    m[0] = 9
    print(m, n, months(d.when))
    names = d.when.dt.day_name()
    box = Box(d.when.dt.day)
    print(names, box.dt, box.dt[0])
    print(total(d.when.dt.year), d.when.dt.month[2], d.when.dt.month[1:3])
    print(d.when[::2].dt.day, Array([start, start]).dt.year, d.when[d.when.dt.month > 3].dt.day)
    held = Holder(d.when.copy())
    print(held.days.dt.month.max(), [x for x in held.days.dt.month])
    for name in held.days.dt.month_name():
        print(name)
    by_text = d.copy().assign(month=d.when.dt.month, text=d.when.dt.strftime("%Y-%m"))
    print(by_text.groupby("text").agg(n=("when", "count"), last=("when", "max")))
    pair = (d.when.dt.month, d.when.dt.day_name())
    print(pair[0], pair[1])
    if d.when.dt.is_month_start.any():
        m = d.when.dt.day
    print(m)
    gaps = d.when - start
    whole = gaps.dt.days
    print(whole, gaps.dt.total_seconds().sum(), -gaps.dt.days)
"#;

#[test]
fn a_part_kept_in_a_variable_leaves_the_frame_whole() -> io::Result<()> {
    let (printed, _) = run("date_parts_kept", KEPT, &[], &[])?;
    assert_eq!(
        printed,
        r"[9 2 3 3 4 5] [1 2 3 3 4 5] [1 2 3 3 4 5]
['Tuesday' 'Monday' 'Sunday' 'Saturday' 'Friday' 'Thursday'] [30 19 10 30 19  9] 30
12144 3 [2 3]
[30 10 19] [2024 2024] [19  9]
5 [1, 2, 3, 3, 4, 5]
January
February
March
March
April
May
      text  n       last
0  2024-01  1 2024-01-30
1  2024-02  1 2024-02-19
2  2024-03  2 2024-03-30
3  2024-04  1 2024-04-19
4  2024-05  1 2024-05-09
[1 2 3 3 4 5] ['Tuesday' 'Monday' 'Sunday' 'Saturday' 'Friday' 'Thursday']
[9 2 3 3 4 5]
[  0  20  40  60  80 100] 25920000.0 [   0  -20  -40  -60  -80 -100]
"
    );
    Ok(())
}
