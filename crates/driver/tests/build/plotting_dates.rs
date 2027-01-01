//! Dates on an axis (roadmap 3.15.39 and 3.15.40, decision 0046), built and run: the ticks, their names and the
//! ranges are those of matplotlib 3.11.2.

use super::{Scratch, baryon_build, package, stderr};
use std::io;
use std::process::{Command, Output};

/// Builds and runs `program` as the package `name`; gives what it did and the folder it ran in.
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

/// The texts of the picture `svg` that are centred on their place, as the names of an x axis are.
fn names(svg: &str) -> Vec<&str> {
    svg.split("text-anchor=\"middle\"")
        .skip(1)
        .filter_map(|rest| rest.split_once('>')?.1.split('<').next())
        .collect()
}

/// For each of ten ranges, from centuries to a tenth of a microsecond of a day, the ticks have the
/// names matplotlib gives them.
#[test]
fn ticks_of_every_unit_are_matplotlibs() {
    let program = r#"import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ranges = [
        (-200000.0, 20000.0), (12000.0, 20500.0), (20454.0, 20700.0), (20454.0, 20490.0),
        (20454.0, 20459.5), (20454.1, 20454.6), (20454.1, 20454.11), (20454.1, 20454.1003),
        (20454.1, 20454.10001), (100.1, 100.1000002),
    ]
    for k in range(len(ranges)):
        ax = plt.axes()
        ax.xaxis_date()
        ax.set_xlim(ranges[k][0], ranges[k][1])
        ax.tick_params(labelleft=False)
        ax.savefig(f"range{k}.svg")
"#;
    let (ran, directory) = run("plotting-date-ticks", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let wanted = [
        "1500|1600|1700|1800|1900|2000",
        "2004|2008|2012|2016|2020|2024",
        "2026-01|2026-02|2026-03|2026-04|2026-05|2026-06|2026-07|2026-08|2026-09",
        "2026-01-01|2026-01-05|2026-01-09|2026-01-13|2026-01-17|2026-01-21|2026-01-25|2026-01-29|\
         2026-02-01|2026-02-05",
        "2026-01-01|2026-01-02|2026-01-03|2026-01-04|2026-01-05|2026-01-06",
        "01-01 04|01-01 06|01-01 08|01-01 10|01-01 12|01-01 14",
        "01 02:25|01 02:30|01 02:35",
        "02:24:00|02:24:05|02:24:10|02:24:15|02:24:20|02:24:25",
        "24:00.000000|24:00.200000|24:00.400000|24:00.600000|24:00.800000",
        "24:00.000000|24:00.005000|24:00.010000|24:00.015000",
    ];
    for (k, wanted) in wanted.iter().enumerate() {
        let svg = std::fs::read_to_string(directory.join(format!("range{k}.svg"))).unwrap();
        assert_eq!(names(&svg).join("|"), *wanted);
    }
}

/// A list of `date`, one of `datetime`, an array of moments and the days since 1970 draw the same
/// picture, with every method that takes dates.
#[test]
fn every_form_of_a_date_draws_the_same() {
    let program = r#"import byplot as plt
from datetime import date, datetime, timedelta


def main() -> Raises[None, OSError | ValueError]:
    days = [date(2026, 1, 1) + timedelta(days=9 * k) for k in range(5)]
    moments = [datetime(2026, 1, 1) + timedelta(days=9 * k) for k in range(5)]
    y = Array([1.0, 3.0, 2.0, 5.0, 4.0])
    numbers = 20454.0 + 9.0 * Array.arange(0.0, 5.0)
    drawn: list[str] = []
    for form in range(4):
        ax = plt.axes()
        if form == 0:
            ax.plot(days, y)
            ax.scatter(days, y)
            ax.fill_between(days, y, 0.5 * y)
            ax.axvline(date(2026, 1, 20))
            ax.axvspan(date(2026, 1, 2), date(2026, 1, 4))
            ax.set_xlim(date(2025, 12, 30), date(2026, 2, 20))
        elif form == 1:
            ax.plot(moments, [1, 3, 2, 5, 4])
            ax.scatter(moments, [1.0, 3.0, 2.0, 5.0, 4.0])
            ax.fill_between(moments, y, 0.5 * y)
            ax.axvline(datetime(2026, 1, 20))
            ax.axvspan(datetime(2026, 1, 2), datetime(2026, 1, 4))
            ax.set_xlim(datetime(2025, 12, 30), datetime(2026, 2, 20))
        elif form == 2:
            column = Array(moments)
            ax.plot(column, Array([1, 3, 2, 5, 4]))
            ax.scatter(column, y)
            ax.fill_between(column, y, 0.5 * y)
            ax.axvline(20473.0)
            ax.axvspan(20455.0, 20457.0)
            ax.set_xlim(20452.0, 20504.0)
        else:
            ax.plot(numbers, y)
            ax.xaxis_date()
            ax.scatter(numbers, y)
            ax.fill_between(numbers, y, 0.5 * y)
            ax.axvline(20473.0)
            ax.axvspan(20455.0, 20457.0)
            ax.set_xlim(20452.0, 20504.0)
        ax.savefig("form.svg")
        with open("form.svg") as file:
            drawn.append(file.read())
    print(drawn[0] == drawn[1], drawn[0] == drawn[2], drawn[0] == drawn[3])
    print(">2026-01-22</text>" in drawn[0])
"#;
    let (ran, _) = run("plotting-date-forms", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "True True True\nTrue\n"
    );
}

/// Bars, steps, errors, texts, notes and ticks at a list of `date`, at one of `datetime`, at an array
/// of moments and at the days since 1970 draw the same picture, its ticks named by their days.
#[test]
fn bars_notes_and_ticks_take_dates() {
    let program = r#"import byplot as plt
from datetime import date, datetime, timedelta


def main() -> Raises[None, OSError | ValueError]:
    days = [date(2026, 1, 5) + timedelta(days=k) for k in range(4)]
    moments = [datetime(2026, 1, 5) + timedelta(days=k) for k in range(4)]
    column = Array(moments)
    numbers = 20458.0 + Array.arange(0.0, 4.0)
    y = Array([3.0, 5.0, 2.0, 4.0])
    low = Array([1.0, 1.0, 2.0, 2.0])
    drawn: list[str] = []
    for form in range(4):
        ax = plt.axes()
        if form == 0:
            ax.bar(days, [3, 5, 2, 4], bottom=[1.0, 1.0, 2.0, 2.0], label="n")
            ax.step(days, y, where="mid")
            ax.errorbar(days, y, yerr=low, capsize=3)
            ax.errorbar(days, y, 0.5)
            ax.text(days[1], 2.5, "low")
            ax.annotate("top", xy=(days[2], 6.0), xytext=(days[0], 5.5))
            ax.annotate("end", (days[3], 1.0), xytext=(-9.0, 9.0), textcoords="offset points")
            ax.set_xticks([days[0], days[2]])
        elif form == 1:
            ax.bar(moments, [3.0, 5.0, 2.0, 4.0], bottom=[1.0, 1.0, 2.0, 2.0], label="n")
            ax.step(moments, y, where="mid")
            ax.errorbar(moments, y, yerr=low, capsize=3)
            ax.errorbar(moments, y, 0.5)
            ax.text(moments[1], 2.5, "low")
            ax.annotate("top", xy=(moments[2], 6.0), xytext=(moments[0], 5.5))
            ax.annotate("end", (moments[3], 1.0), xytext=(-9.0, 9.0), textcoords="offset points")
            ax.set_xticks([moments[0], moments[2]], ["2026-01-05", "2026-01-07"])
        else:
            if form == 2:
                ax.bar(column, y, bottom=low, label="n")
                ax.step(column, y, where="mid")
                ax.errorbar(column, y, low, capsize=3)
            else:
                ax.xaxis_date()
                ax.bar(numbers, y, bottom=low, label="n")
                ax.step(numbers, y, where="mid")
                ax.errorbar(numbers, y, low, capsize=3)
            ax.errorbar(numbers, y, 0.5)
            ax.text(20459.0, 2.5, "low")
            ax.annotate("top", xy=(20460.0, 6.0), xytext=(20458.0, 5.5))
            ax.annotate("end", (20461.0, 1.0), xytext=(-9.0, 9.0), textcoords="offset points")
            ax.set_xticks([20458.0, 20460.0])
        ax.savefig("form.svg")
        with open("form.svg") as file:
            drawn.append(file.read())
    print(drawn[0] == drawn[1], drawn[0] == drawn[2], drawn[0] == drawn[3])
    print(">2026-01-05</text>" in drawn[0], ">2026-01-07</text>" in drawn[0])
    hours = [datetime(2026, 1, 5, 6 * k) for k in range(4)]
    bars = plt.axes().bar(hours, y, width=0.1, yerr=low)
    print(len(bars.datavalues))
"#;
    let (ran, _) = run("plotting-date-bars", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "True True True\nTrue True\n4\n"
    );
}

/// One moment alone stands in the middle of four years; an aware moment is placed by UTC and its
/// axis shows its clock; and of two plots over each other only the lower one names its ticks, even
/// when the dates are drawn on the upper.
#[test]
fn dates_choose_ranges_and_clocks_as_matplotlib() {
    let program = r#"import byplot as plt
from datetime import date, datetime, timedelta, timezone


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot([date(2026, 5, 1)], [2.0], "o")
    ax.tick_params(labelleft=False)
    ax.savefig("one.svg")
    clock = timezone(timedelta(hours=2))
    ax = plt.axes()
    start = datetime(2026, 3, 1, 1, 0, 0, 0, clock)
    ax.plot([start, start + timedelta(hours=6)], [0.0, 1.0])
    print(ax.artists[0].x[0] * 24.0 - 20512.0 * 24.0)
    ax.tick_params(labelleft=False)
    ax.savefig("clock.svg")
    fig = plt.subplots(2, 1, sharex=True)
    fig.axes[0].plot([date(2020, 1, 1), date(2026, 1, 1)], [0.0, 1.0])
    for k in range(2):
        fig.axes[k].tick_params(labelleft=False)
        fig.axes[k].set_xlabel("when")
    fig.autofmt_xdate()
    print(fig.subplotpars.bottom)
    fig.savefig("two.svg")
"#;
    let (ran, directory) = run("plotting-date-ranges", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "23.0\n0.2\n");
    let read = |file: &str| std::fs::read_to_string(directory.join(file)).unwrap();
    assert_eq!(
        names(&read("one.svg")).join("|"),
        "2024-07|2025-01|2025-07|2026-01|2026-07|2027-01|2027-07|2028-01|2028-07"
    );
    assert_eq!(
        names(&read("clock.svg")).join("|"),
        "03-01 01|03-01 02|03-01 03|03-01 04|03-01 05|03-01 06|03-01 07"
    );
    let two = read("two.svg");
    assert_eq!(names(&two), ["when"]);
    assert_eq!(two.matches("rotate(-30").count(), 7, "{two}");
}

/// The programs of the page on dates build, run and write their picture.
#[test]
fn the_examples_of_the_page_run() {
    let page = include_str!("../../../../docs/reference/plot-dates.md");
    let programs: Vec<&str> = page
        .split("```python\n")
        .skip(1)
        .filter_map(|rest| rest.split("```").next())
        .collect();
    let pictures = ["price.svg", "galaxies.svg", "night.svg"];
    assert_eq!(programs.len(), pictures.len());
    for (program, picture) in programs.iter().zip(pictures) {
        let (ran, directory) = run(&format!("plotting-page-{picture}"), program).unwrap();
        assert_eq!(stderr(&ran), "", "{picture}");
        assert!(directory.join(picture).exists(), "{picture}");
    }
}
