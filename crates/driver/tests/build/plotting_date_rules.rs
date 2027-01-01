//! Ticks of an axis of dates by the locators and formatters of `byplot.dates` (roadmap 3.15.87,
//! decision 0046), built and run.

use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name`, runs it there and gives its output and the folder.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    Ok((ran, directory))
}

/// Every locator gives the ticks matplotlib 3.11.2's gives on ranges of twelve years to two
/// seconds, and `DateFormatter` and `ConciseDateFormatter` the same texts. `AutoDateLocator`'s are
/// compared inside the range: matplotlib's has one more on each side, which an axis never draws.
#[test]
fn rules_for_dates_give_the_ticks_of_matplotlib() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/date_rules.byn");
    let (ran, _directory) = run("plotting-date-rules", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/plotting/matplotlib_date_rules.txt")
    );
    Ok(())
}

/// Major and minor ticks by months, weekdays, days and hours, the two formatters with the part all
/// ticks share at the end of the axis, and an axis of numbers, as the reference file has them.
#[test]
fn ticks_by_date_are_drawn_as_the_reference_file() -> io::Result<()> {
    let stored = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting");
    let (ran, directory) = run(
        "plotting-date-axes",
        &fs::read_to_string(stored.join("date_axes.byn"))?,
    )?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("date_axes.svg"))?;
    let expected = fs::read_to_string(stored.join("date_axes.svg"))?;
    assert_eq!(
        drawn, expected,
        "date_axes.svg differs from the reference file"
    );
    Ok(())
}

/// On an axis whose clock is ahead of UTC a day begins at midnight of that clock, and axes that
/// share the axis share the rule; an axis up the side takes rules too.
#[test]
fn rules_count_on_the_clock_of_the_axis() -> io::Result<()> {
    let program = r#"
import byplot as plt
from byplot.dates import ConciseDateFormatter, AutoDateLocator, DateFormatter, DayLocator
from byplot.dates import HourLocator
from datetime import datetime, timedelta, timezone


def main() -> Raises[None, OSError | ValueError]:
    zone = timezone(timedelta(hours=9))
    start = datetime(2026, 3, 1, 12, tzinfo=zone)
    hours = [start + timedelta(hours=k) for k in range(60)]
    y = [f64(k) for k in range(60)]
    fig = plt.subplots(2, 1, sharex=True)
    fig.axes[0].plot(hours, y)
    fig.axes[1].plot(hours, y)
    fig.axes[0].xaxis.set_major_locator(DayLocator())
    fig.axes[0].xaxis.set_minor_locator(HourLocator(12))
    fig.axes[0].xaxis.set_major_formatter(DateFormatter("%d at %H:%M"))
    fig.axes[0].xaxis.set_minor_formatter(DateFormatter("noon %d"))
    fig.savefig("clock.svg")
    ax = plt.axes()
    ax.plot(y, hours)
    ax.yaxis.set_major_formatter(ConciseDateFormatter(AutoDateLocator()))
    ax.savefig("side.svg")
"#;
    let (ran, directory) = run("plotting-date-clock", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let clock = fs::read_to_string(directory.join("clock.svg"))?;
    for label in ["02 at 00:00", "03 at 00:00", "noon 01", "noon 03"] {
        assert!(clock.contains(&format!(">{label}</text>")), "{label}");
    }
    let side = fs::read_to_string(directory.join("side.svg"))?;
    for label in ["Mar-02", "12:00", "2026-Mar-03"] {
        assert!(side.contains(&format!(">{label}</text>")), "{label}");
    }
    Ok(())
}

/// A rule that means no date is refused where it is made, and one far too fine for the range where
/// it is used.
#[test]
fn rules_that_mean_no_date_panic() -> io::Result<()> {
    let cases = [
        ("MonthLocator(13)", "bymonth (13) is not from 1 to 12"),
        ("MonthLocator([1], 32)", "no month has a day 32"),
        (
            "DayLocator(interval=0)",
            "interval must be an integer greater than 0",
        ),
        (
            "SecondLocator()",
            "a rule that looks at 31536000 moments is too fine for the axis",
        ),
        ("AutoDateLocator(maxticks=1)", "maxticks is 2 or more"),
    ];
    for (k, (rule, message)) in cases.iter().enumerate() {
        let program = format!(
            "from byplot import dates\nfrom datetime import date\n\n\n\
             def main() -> Raises[None, ValueError]:\n    \
             rule = dates.{rule}\n    \
             print(len(rule.tick_values(date(2026, 1, 1), date(2027, 1, 1))))\n"
        );
        let (ran, _directory) = run(&format!("plotting-date-rules-{k}"), &program)?;
        assert_eq!(ran.status.code(), Some(101), "{rule}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
