//! Ticks placed by a rule, `ax.xaxis.set_major_locator` and the locators of `ticker` (roadmap
//! 3.15.85, decision 0046), built and run.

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

/// Each rule gives the ticks matplotlib 3.11.2's gives, to the last bit.
#[test]
fn locators_give_the_ticks_of_matplotlib() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/locators.byn");
    let (ran, _directory) = run("plotting-locators", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/plotting/matplotlib_locators.txt")
    );
    Ok(())
}

/// Rules for major and minor ticks, beside a grid, a logarithmic axis, one turned around, names
/// along x and a second axis, and after `set_xticks` and `minorticks_on`, or before them.
#[test]
fn ticks_by_rule_are_drawn_as_the_reference_file() -> io::Result<()> {
    let stored = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting");
    let (ran, directory) = run(
        "plotting-rules",
        &fs::read_to_string(stored.join("rules.byn"))?,
    )?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("rules.svg"))?;
    let expected = fs::read_to_string(stored.join("rules.svg"))?;
    assert_eq!(drawn, expected, "rules.svg differs from the reference file");
    Ok(())
}

/// Axes that share x share the rule, and on an axis of dates the ticks keep their days.
#[test]
fn a_rule_holds_for_axes_that_share_and_for_dates() -> io::Result<()> {
    let program = r#"
from datetime import date

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 10.0, 11)
    fig = plt.subplots(2, 1, sharex=True)
    fig.axes[0].plot(x, x)
    fig.axes[1].plot(2.0 * x, x)
    fig.axes[0].xaxis.set_major_locator(plt.MultipleLocator(4.0))
    fig.savefig("shared.svg")
    days = plt.axes()
    days.plot([date(2026, 1, 1), date(2026, 1, 20)], [1.0, 2.0])
    days.xaxis.set_major_locator(plt.MultipleLocator(7.0))
    days.savefig("days.svg")
"#;
    let (ran, directory) = run("plotting-shared-rules", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let shared = fs::read_to_string(directory.join("shared.svg"))?;
    for label in ["0", "4", "8", "12", "16", "20"] {
        assert!(shared.contains(&format!(">{label}</text>")), "{label}");
    }
    assert!(!shared.contains(">17.5</text>"));
    let days = fs::read_to_string(directory.join("days.svg"))?;
    for label in ["2026-01-01", "2026-01-08", "2026-01-15"] {
        assert!(days.contains(&format!(">{label}</text>")), "{label}");
    }
    Ok(())
}

/// A rule that places no ticks is refused where it is made, and one that asks for far too many
/// where it is used.
#[test]
fn rules_without_a_step_panic() -> io::Result<()> {
    let cases = [
        ("MultipleLocator(0.0)", "'step' must be positive"),
        (
            "MultipleLocator(1e-9)",
            "a tick every 1e-09 from 0.0 to 1.0 is too many",
        ),
        ("LinearLocator(-1)", "numticks (-1) is below 0"),
    ];
    for (k, (rule, message)) in cases.iter().enumerate() {
        let program = format!(
            "import ticker\n\n\ndef main():\n    \
             print(len(ticker.{rule}.tick_values(0.0, 1.0)))\n"
        );
        let (ran, _directory) = run(&format!("plotting-rules-{k}"), &program)?;
        assert_eq!(ran.status.code(), Some(101), "{rule}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
