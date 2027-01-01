//! Pies and violins (roadmap 3.15.80 and 3.15.81, decision 0046), built and run: their ranges are
//! matplotlib 3.11.2's, and their drawings the reference files that were laid beside matplotlib's.

use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as a package of its own, runs it there and gives its output and the folder.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    Ok((ran, directory))
}

/// Shares, labels, rings, edges, gaps and a whole circle; and violins on their side, in halves, of
/// one value and of values that are not finite: ranges and drawings are as matplotlib's.
#[test]
fn pies_and_violins_are_drawn_as_the_reference_files() -> io::Result<()> {
    let stored = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting");
    for name in ["pies", "violins"] {
        let program = fs::read_to_string(stored.join(format!("{name}.byn")))?;
        let (ran, directory) = run(&format!("plotting-{name}"), &program)?;
        assert!(ran.status.success(), "{}", stderr(&ran));
        let ranges = fs::read_to_string(stored.join(format!("matplotlib_{name}.txt")))?;
        assert_eq!(String::from_utf8_lossy(&ran.stdout), ranges, "{name}");
        let picture = format!("{name}.svg");
        let drawn = fs::read_to_string(directory.join(&picture))?;
        let expected = fs::read_to_string(stored.join(&picture))?;
        assert_eq!(drawn, expected, "{picture} differs from the reference file");
    }
    Ok(())
}

/// What matplotlib raises `ValueError` for panics with what is wrong.
#[test]
fn numbers_that_make_no_pie_or_violin_panic() -> io::Result<()> {
    let cases = [
        (
            "pie([1.0, -1.0])",
            "Wedge sizes 'x' must be non negative values",
        ),
        ("pie([0.0])", "All wedge sizes are zero"),
        (
            "pie([0.5, 0.6], normalize=False)",
            "Cannot plot an unnormalized pie with sum(x) > 1",
        ),
        (
            "pie([1.0], labels=[\"a\", \"b\"])",
            "'labels' must be of length 'x', 1, not 2",
        ),
        (
            "pie([1.0], radius=0.0)",
            "'radius' must be a positive number, not 0.0",
        ),
        ("pie([1.0], autopct=\"%q\")", "pie's autopct: "),
        (
            "violinplot(Array([1.0]), side=\"left\")",
            "'left' is not a side: use 'both', 'low' or 'high'",
        ),
        (
            "violinplot(Array([1.0]), [1.0, 2.0])",
            "violinplot needs as many positions as samples: 1",
        ),
    ];
    for (k, (call, message)) in cases.iter().enumerate() {
        let program =
            format!("import byplot as plt\n\n\ndef main():\n    ax = plt.axes()\n    ax.{call}\n");
        let (ran, _directory) = run(&format!("plotting-pies-{k}"), &program)?;
        assert_eq!(ran.status.code(), Some(101), "{call}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}

/// Each program of the page builds, runs and writes its picture.
#[test]
fn the_examples_of_the_page_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/plot-pies.md");
    let pictures = ["universe.svg", "speeds.svg"];
    let programs: Vec<&str> = page
        .split("```python\n")
        .skip(1)
        .filter_map(|rest| rest.split("```").next())
        .collect();
    assert_eq!(programs.len(), pictures.len());
    for (program, picture) in programs.iter().zip(pictures) {
        let (ran, directory) = run(&format!("plotting-page-{picture}"), program)?;
        assert_eq!(stderr(&ran), "", "{picture}");
        assert!(directory.join(picture).exists(), "{picture}");
    }
    Ok(())
}
