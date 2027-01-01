//! Lines at the numbers of lists and labels for a whole figure (roadmap 3.15.79, decision 0046),
//! built and run: the ranges and the room that `tight_layout` leaves are matplotlib 3.11.2's.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// The numbers of one line of output.
fn numbers(line: &str) -> Vec<f64> {
    line.split(' ')
        .filter_map(|word| word.parse().ok())
        .collect()
}

/// Every form of `hlines` and `vlines` gives matplotlib's ranges and stops at its ends (#4040), and
/// `supxlabel` and `supylabel` stand where matplotlib puts them and get room from `tight_layout`,
/// within the 0.002 of the figure that matplotlib's rounding of text to pixels makes.
#[test]
fn a_figure_has_labels_of_its_own() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/figure_labels.byn");
    let directory = package("plot-figure-labels", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let printed: Vec<&str> = printed.lines().collect();
    let reference = include_str!("../fixtures/plotting/matplotlib_figure_labels.txt");
    let reference: Vec<&str> = reference.lines().collect();
    assert_eq!(printed[..6], reference[..6]);
    let room = numbers(printed[6]);
    assert_eq!(room.len(), 4);
    for (here, there) in room.iter().zip(numbers(reference[6])) {
        assert!(
            (here - there).abs() < 0.002,
            "{} {}",
            printed[6],
            reference[6]
        );
    }
    let drawn = fs::read_to_string(directory.join("figure_labels.svg"))?;
    let expected = include_str!("../fixtures/plotting/figure_labels.svg");
    assert_eq!(
        drawn, expected,
        "figure_labels.svg differs from the reference file"
    );
    Ok(())
}
