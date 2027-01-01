//! Numbers at the ticks written by a pattern or a formatter of `ticker`,
//! `ax.xaxis.set_major_formatter` (roadmap 3.15.86, decision 0046), built and run.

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

/// Each formatter writes what matplotlib 3.11.2's writes, character for character.
#[test]
fn formatters_write_the_texts_of_matplotlib() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/formatters.byn");
    let (ran, _directory) = run("plotting-formatters", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/plotting/matplotlib_formatters.txt")
    );
    Ok(())
}

/// Formatters of major and minor ticks, with rules, on a logarithmic axis, beside names, before and
/// after `set_xticks`, and on a second axis.
#[test]
fn formatters_are_drawn_as_the_reference_file() -> io::Result<()> {
    let stored = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting");
    let (ran, directory) = run(
        "plotting-forms",
        &fs::read_to_string(stored.join("forms.byn"))?,
    )?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("forms.svg"))?;
    let expected = fs::read_to_string(stored.join("forms.svg"))?;
    assert_eq!(drawn, expected, "forms.svg differs from the reference file");
    Ok(())
}

/// Axes that share x share the formatter, whichever of them has it, and keep their own along y.
#[test]
fn a_formatter_holds_for_axes_that_share() -> io::Result<()> {
    let program = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 10.0, 11)
    fig = plt.subplots(2, 1, sharex=True)
    fig.axes[0].plot(x, x)
    fig.axes[1].plot(2.0 * x, 3.0 * x)
    fig.axes[0].xaxis.set_major_formatter("{x:.0f} km")
    fig.axes[1].yaxis.set_major_formatter("{x:.0f} s")
    fig.savefig("shared.svg")
"#;
    let (ran, directory) = run("plotting-shared-forms", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let shared = fs::read_to_string(directory.join("shared.svg"))?;
    for label in ["0 km", "20 km", "10 s", "5.0"] {
        assert!(shared.contains(&format!(">{label}</text>")), "{label}");
    }
    assert!(!shared.contains(">5 s</text>"));
    Ok(())
}

/// A pattern that cannot write a number is refused with what is wrong with it.
#[test]
fn patterns_that_write_no_number_panic() -> io::Result<()> {
    let cases = [
        (
            "StrMethodFormatter(\"{} km\")",
            "the field {} of '{} km' has no name: write {x}",
        ),
        (
            "StrMethodFormatter(\"{y}\")",
            "'{y}' has {y}, but a tick has only {x} and {pos}",
        ),
        ("StrMethodFormatter(\"{x\")", "single '{' or '}' in '{x'"),
        (
            "FormatStrFormatter(\"km\")",
            "'km' needs one number, such as '%.1f'",
        ),
        (
            "FormatStrFormatter(\"%s\")",
            "%s of '%s' does not write a number",
        ),
        ("EngFormatter(places=-1)", "places is 0 or more"),
    ];
    for (k, (form, message)) in cases.iter().enumerate() {
        let program = format!(
            "import ticker\n\n\ndef main():\n    print(ticker.{form}.format_ticks([1.0]))\n"
        );
        let (ran, _directory) = run(&format!("plotting-forms-{k}"), &program)?;
        assert_eq!(ran.status.code(), Some(101), "{form}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
